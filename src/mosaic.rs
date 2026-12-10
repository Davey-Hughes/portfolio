use crate::types::{MosaicCell, MosaicLayout};
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

/// Represents a rectangle in the mosaic layout
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rectangle {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn area(&self) -> f64 {
        self.width * self.height
    }

    pub fn aspect_ratio(&self) -> f64 {
        self.width / self.height
    }

    /// Returns true if this rectangle is too small or too thin
    fn is_too_small(&self, min_dimension: f64, min_aspect: f64, max_aspect: f64) -> bool {
        self.width < min_dimension
            || self.height < min_dimension
            || self.aspect_ratio() < min_aspect
            || self.aspect_ratio() > max_aspect
    }
}

/// Represents a line segment that divides the space
#[derive(Debug, Clone)]
struct DivisionLine {
    // For horizontal lines (cuts top/bottom edges)
    // For vertical lines (cuts left/right edges)
    start_x: f64,
    start_y: f64,
    end_x: f64,
    end_y: f64,
    is_horizontal: bool,
}

/// Orientation bias for mosaic generation
#[derive(Debug, Clone, Default)]
pub struct OrientationBias {
    pub num_portrait: usize,  // Number of portrait images
    pub num_landscape: usize, // Number of landscape images
    pub num_square: usize,    // Number of square-ish images
}

/// Convert a count to `f64` without a lossy `as` cast.
///
/// `usize as f64` silently rounds above 2^53, which is why clippy flags it. Going
/// through `u32` avoids that: `f64::from(u32)` is exact for every input, and the
/// saturation ceiling is ~4.3 billion — orders of magnitude beyond any gallery.
pub fn count_as_f64(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

/// Tracks how many rectangles of each orientation have been created
#[derive(Debug, Clone)]
struct OrientationTracker {
    target_portrait: usize,
    target_landscape: usize,
    target_square: usize,
    current_portrait: usize,
    current_landscape: usize,
    current_square: usize,
}

impl OrientationTracker {
    fn new(bias: &OrientationBias) -> Self {
        Self {
            target_portrait: bias.num_portrait,
            target_landscape: bias.num_landscape,
            target_square: bias.num_square,
            current_portrait: 0,
            current_landscape: 0,
            current_square: 0,
        }
    }

    fn update_from_rectangles(&mut self, rectangles: &[&Rectangle]) {
        for rect in rectangles {
            let orientation = categorize_orientation(rect.aspect_ratio());
            match orientation {
                "portrait" => self.current_portrait += 1,
                "landscape" => self.current_landscape += 1,
                "square" => self.current_square += 1,
                _ => {}
            }
        }
    }

    /// Returns a preference for which orientation to create next
    /// Returns None if no strong preference, or `Some((prefer_horizontal`, strength))
    /// where strength is 0.0-1.0
    fn get_split_preference(&self) -> Option<(bool, f64)> {
        let portrait_deficit = self.target_portrait.saturating_sub(self.current_portrait);
        let landscape_deficit = self.target_landscape.saturating_sub(self.current_landscape);
        let square_deficit = self.target_square.saturating_sub(self.current_square);

        let total_deficit = portrait_deficit + landscape_deficit + square_deficit;
        if total_deficit == 0 {
            return None;
        }

        // If we need more portrait images, prefer vertical splits
        // If we need more landscape images, prefer horizontal splits
        // Squares have no preference

        if portrait_deficit > landscape_deficit && portrait_deficit > square_deficit {
            // Prefer vertical splits to create tall rectangles
            let strength = count_as_f64(portrait_deficit) / count_as_f64(total_deficit);
            Some((false, strength * 0.7)) // false = prefer vertical split
        } else if landscape_deficit > portrait_deficit && landscape_deficit > square_deficit {
            // Prefer horizontal splits to create wide rectangles
            let strength = count_as_f64(landscape_deficit) / count_as_f64(total_deficit);
            Some((true, strength * 0.7)) // true = prefer horizontal split
        } else {
            None
        }
    }
}

/// Configuration for the mosaic layout generator
#[derive(Debug, Clone)]
pub struct MosaicConfig {
    pub container_width: f64,
    pub container_height: f64,
    pub min_cell_dimension: f64, // Minimum width or height for a cell
    pub min_aspect_ratio: f64,   // e.g., 0.4 (very portrait)
    pub max_aspect_ratio: f64,   // e.g., 2.5 (very landscape)
    pub orientation_bias: Option<OrientationBias>, // Bias toward creating certain orientations
}

impl Default for MosaicConfig {
    fn default() -> Self {
        Self {
            container_width: 1200.0,
            container_height: 800.0,
            min_cell_dimension: 150.0,
            min_aspect_ratio: 0.4,
            max_aspect_ratio: 2.5,
            orientation_bias: None,
        }
    }
}

/// Generate a mosaic layout for a given number of images
pub fn generate_mosaic_layout(num_images: usize, config: &MosaicConfig) -> Vec<Rectangle> {
    if num_images == 0 {
        return Vec::new();
    }

    if num_images == 1 {
        return vec![Rectangle::new(
            0.0,
            0.0,
            config.container_width,
            config.container_height,
        )];
    }

    let mut rng = rand::rng();

    // Start with the full container
    let mut rectangles = vec![Rectangle::new(
        0.0,
        0.0,
        config.container_width,
        config.container_height,
    )];

    // Keep track of division lines
    let mut lines: Vec<DivisionLine> = Vec::new();

    // Track orientation counts if bias is provided
    let mut orientation_tracker = config
        .orientation_bias
        .as_ref()
        .map(OrientationTracker::new);

    // We need n-1 splits to get n rectangles
    let num_splits = num_images - 1;

    for _ in 0..num_splits {
        // First, break down any rectangle that violates the aspect-ratio bounds
        // (such as a tall multi-screen canvas on its initial splits) before
        // running normal weighted mosaic splits.
        if let Some(extreme_idx) = rectangles
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.aspect_ratio() < config.min_aspect_ratio
                    || r.aspect_ratio() > config.max_aspect_ratio
            })
            .max_by(|(_, a), (_, b)| a.area().total_cmp(&b.area()))
            .map(|(i, _)| i)
        {
            let rect_to_split = rectangles[extreme_idx].clone();
            if let Some((rect1, rect2, new_line)) =
                try_split_extreme_rectangle(&rect_to_split, &lines, config, &mut rng)
            {
                rectangles.remove(extreme_idx);
                // Don't count structural breakdown bands in `orientation_tracker`:
                // they are intermediate partitions of an oversized canvas, not
                // final cells, and counting them would drain portrait/landscape
                // deficit before normal splitting starts.
                rectangles.push(rect1);
                rectangles.push(rect2);
                lines.push(new_line);
                continue;
            }
        }

        // Calculate weights for each rectangle based on area (bias toward larger)
        let total_area: f64 = rectangles.iter().map(Rectangle::area).sum();
        let weights: Vec<f64> = rectangles.iter().map(|r| r.area() / total_area).collect();

        // Select a rectangle to split based on weighted random selection
        let rect_index = weighted_random_select(&weights, &mut rng);
        let rect_to_split = rectangles[rect_index].clone();

        // Try to split this rectangle
        if let Some((rect1, rect2, new_line)) = try_split_rectangle_with_bias(
            &rect_to_split,
            &lines,
            config,
            &mut rng,
            orientation_tracker.as_ref(),
        ) {
            // Remove the old rectangle and add the two new ones
            rectangles.remove(rect_index);

            // Update orientation tracker
            if let Some(ref mut tracker) = orientation_tracker {
                tracker.update_from_rectangles(&[&rect1, &rect2]);
            }

            rectangles.push(rect1);
            rectangles.push(rect2);
            lines.push(new_line);
        } else {
            // If we can't split the selected rectangle, try others
            // This is a fallback in case we get stuck
            let mut found_split = false;
            for (i, rect) in rectangles.iter().enumerate() {
                if i == rect_index {
                    continue;
                }
                if let Some((rect1, rect2, new_line)) = try_split_rectangle_with_bias(
                    rect,
                    &lines,
                    config,
                    &mut rng,
                    orientation_tracker.as_ref(),
                ) {
                    rectangles.remove(i);

                    // Update orientation tracker
                    if let Some(ref mut tracker) = orientation_tracker {
                        tracker.update_from_rectangles(&[&rect1, &rect2]);
                    }

                    rectangles.push(rect1);
                    rectangles.push(rect2);
                    lines.push(new_line);
                    found_split = true;
                    break;
                }
            }

            // If we still can't split anything, break early
            if !found_split {
                break;
            }
        }
    }

    rectangles
}

/// Pick a split coordinate along an oversized axis `[origin, origin + span]`.
/// When a single cut can bring both halves within `max_valid`, pick inside that
/// valid band; otherwise jitter near the middle so pieces shrink organically.
fn pick_extreme_split_pos(
    origin: f64,
    span: f64,
    min_child: f64,
    max_valid: f64,
    rng: &mut impl Rng,
) -> Option<f64> {
    let min_pos = origin + min_child;
    let max_pos = origin + span - min_child;
    if min_pos >= max_pos {
        return None;
    }

    let (lo, hi) = if span <= 2.0 * max_valid {
        (
            (origin + span - max_valid).max(min_pos),
            (origin + max_valid).min(max_pos),
        )
    } else {
        (
            (origin + span * 0.35).max(min_pos),
            (origin + span * 0.65).min(max_pos),
        )
    };

    Some(if lo < hi {
        rng.random_range(lo..hi)
    } else {
        f64::midpoint(lo, hi).clamp(min_pos, max_pos)
    })
}

/// Split a rectangle that already violates `min_aspect_ratio` or
/// `max_aspect_ratio` along its long axis so its children move toward (or into)
/// the valid aspect range. Unlike normal splits, intermediate children are
/// allowed to remain out-of-range along the same axis when a single cut cannot
/// resolve the aspect ratio (e.g., a 1200x6400 canvas with `min_aspect_ratio = 0.4`
/// needs at least two horizontal cuts so every band is <= 3000px tall).
fn try_split_extreme_rectangle(
    rect: &Rectangle,
    existing_lines: &[DivisionLine],
    config: &MosaicConfig,
    rng: &mut impl Rng,
) -> Option<(Rectangle, Rectangle, DivisionLine)> {
    if rect.aspect_ratio() < config.min_aspect_ratio {
        // Too tall: must split horizontally.
        let min_child_h = config
            .min_cell_dimension
            .max(rect.width / config.max_aspect_ratio);
        let max_valid_h = rect.width / config.min_aspect_ratio;
        let split_y = pick_extreme_split_pos(rect.y, rect.height, min_child_h, max_valid_h, rng)?;
        let (start_x, end_x) = find_line_extent_horizontal(rect, split_y, existing_lines);
        let rect1 = Rectangle::new(rect.x, rect.y, rect.width, split_y - rect.y);
        let rect2 = Rectangle::new(rect.x, split_y, rect.width, rect.y + rect.height - split_y);
        let line = DivisionLine {
            start_x,
            start_y: split_y,
            end_x,
            end_y: split_y,
            is_horizontal: true,
        };
        return Some((rect1, rect2, line));
    }

    if rect.aspect_ratio() > config.max_aspect_ratio {
        // Too wide: must split vertically.
        let min_child_w = config
            .min_cell_dimension
            .max(rect.height * config.min_aspect_ratio);
        let max_valid_w = rect.height * config.max_aspect_ratio;
        let split_x = pick_extreme_split_pos(rect.x, rect.width, min_child_w, max_valid_w, rng)?;
        let (start_y, end_y) = find_line_extent_vertical(rect, split_x, existing_lines);
        let rect1 = Rectangle::new(rect.x, rect.y, split_x - rect.x, rect.height);
        let rect2 = Rectangle::new(split_x, rect.y, rect.x + rect.width - split_x, rect.height);
        let line = DivisionLine {
            start_x: split_x,
            start_y,
            end_x: split_x,
            end_y,
            is_horizontal: false,
        };
        return Some((rect1, rect2, line));
    }

    None
}

/// Try to split a rectangle into two rectangles with orientation bias
fn try_split_rectangle_with_bias(
    rect: &Rectangle,
    existing_lines: &[DivisionLine],
    config: &MosaicConfig,
    rng: &mut impl Rng,
    tracker: Option<&OrientationTracker>,
) -> Option<(Rectangle, Rectangle, DivisionLine)> {
    // Add a general bias toward vertical splits (which create portrait/tall rectangles)
    // Vertical splits create tall rectangles, which are less common but needed for portraits
    let random_val: f64 = rng.random();
    let general_vertical_bias = 0.65; // 65% chance to prefer vertical split

    // Determine base preference - favor vertical splits overall
    let dimension_preference = if random_val < general_vertical_bias {
        false // vertical split (creates tall rectangles)
    } else {
        rect.width > rect.height // horizontal split for very wide rectangles
    };

    // Check if we have orientation bias from tracker
    let prefer_horizontal = if let Some(tracker) = tracker {
        if let Some((bias_preference, strength)) = tracker.get_split_preference() {
            // Use random value to apply bias probabilistically
            let random_val_2: f64 = rng.random();
            if random_val_2 < strength {
                bias_preference
            } else {
                dimension_preference
            }
        } else {
            dimension_preference
        }
    } else {
        dimension_preference
    };

    // Try preferred direction first, then try the other direction
    for try_horizontal in [prefer_horizontal, !prefer_horizontal] {
        if try_horizontal {
            // Try horizontal split (cutting top or bottom edge)
            if let Some(split) = try_horizontal_split(rect, existing_lines, config, rng) {
                return Some(split);
            }
        } else {
            // Try vertical split (cutting left or right edge)
            if let Some(split) = try_vertical_split(rect, existing_lines, config, rng) {
                return Some(split);
            }
        }
    }

    None
}

/// A split is usable only if neither resulting rectangle violates the minimum
/// size or aspect-ratio constraints.
fn split_is_valid(rect1: &Rectangle, rect2: &Rectangle, config: &MosaicConfig) -> bool {
    !rect1.is_too_small(
        config.min_cell_dimension,
        config.min_aspect_ratio,
        config.max_aspect_ratio,
    ) && !rect2.is_too_small(
        config.min_cell_dimension,
        config.min_aspect_ratio,
        config.max_aspect_ratio,
    )
}

/// Try to split a rectangle horizontally
fn try_horizontal_split(
    rect: &Rectangle,
    existing_lines: &[DivisionLine],
    config: &MosaicConfig,
    rng: &mut impl Rng,
) -> Option<(Rectangle, Rectangle, DivisionLine)> {
    // Choose a random position along the height
    // Ensure we don't create rectangles that are too small
    // Add extra margin to avoid very small cuts near edges
    let margin = config.min_cell_dimension * 1.5;
    let min_y = rect.y + margin;
    let max_y = rect.y + rect.height - margin;

    // Try multiple random positions to find a valid split
    // Bias AWAY from center to create more extreme aspect ratios
    if min_y < max_y {
        for _ in 0..10 {
            // Pick position biased toward edges (creates one tall, one short rectangle)
            let random_val = rng.random::<f64>();
            let split_y = if random_val < 0.5 {
                // Bias toward top edge (creates tall bottom rectangle)
                let bias = random_val * 2.0; // 0.0 to 1.0
                let bias_squared = bias * bias; // Stronger bias toward edge
                min_y + (max_y - min_y) * bias_squared * 0.4 // Split in top 40% of range
            } else {
                // Bias toward bottom edge (creates tall top rectangle)
                let bias = (random_val - 0.5) * 2.0; // 0.0 to 1.0
                let bias_squared = bias * bias;
                max_y - (max_y - min_y) * bias_squared * 0.4 // Split in bottom 40% of range
            };

            // Find where this horizontal line would intersect with existing vertical lines
            let (start_x, end_x) = find_line_extent_horizontal(rect, split_y, existing_lines);

            // Create the two new rectangles
            let rect1 = Rectangle::new(rect.x, rect.y, rect.width, split_y - rect.y);
            let rect2 = Rectangle::new(rect.x, split_y, rect.width, rect.y + rect.height - split_y);

            // Check if the new rectangles would be valid
            if split_is_valid(&rect1, &rect2, config) {
                let line = DivisionLine {
                    start_x,
                    start_y: split_y,
                    end_x,
                    end_y: split_y,
                    is_horizontal: true,
                };

                return Some((rect1, rect2, line));
            }
        }
    }

    // Deterministic fallback. Uses the true `min_cell_dimension` bound so
    // moderately sized rectangles can still be split when dense galleries run
    // low on large cells, and scans evenly spaced positions nearest the center.
    let strict_min_y = rect.y + config.min_cell_dimension;
    let strict_max_y = rect.y + rect.height - config.min_cell_dimension;
    if strict_min_y < strict_max_y
        && let Some(split_y) = scan_for_valid_split(strict_min_y, strict_max_y, |split_y| {
            let rect1 = Rectangle::new(rect.x, rect.y, rect.width, split_y - rect.y);
            let rect2 = Rectangle::new(rect.x, split_y, rect.width, rect.y + rect.height - split_y);
            split_is_valid(&rect1, &rect2, config)
        })
    {
        let (start_x, end_x) = find_line_extent_horizontal(rect, split_y, existing_lines);
        let rect1 = Rectangle::new(rect.x, rect.y, rect.width, split_y - rect.y);
        let rect2 = Rectangle::new(rect.x, split_y, rect.width, rect.y + rect.height - split_y);
        let line = DivisionLine {
            start_x,
            start_y: split_y,
            end_x,
            end_y: split_y,
            is_horizontal: true,
        };
        return Some((rect1, rect2, line));
    }

    None
}

/// Scan evenly spaced positions in `(min, max)` and return the valid one
/// nearest the center (or `None` if no scanned position is valid). Used as a
/// deterministic fallback when biased random sampling fails to find a split.
fn scan_for_valid_split(min: f64, max: f64, is_valid: impl Fn(f64) -> bool) -> Option<f64> {
    const FALLBACK_STEPS: u32 = 64;
    let center = f64::midpoint(min, max);
    let mut best: Option<f64> = None;
    for i in 1..FALLBACK_STEPS {
        let pos = min + (max - min) * f64::from(i) / f64::from(FALLBACK_STEPS);
        if is_valid(pos) && best.is_none_or(|b| (pos - center).abs() < (b - center).abs()) {
            best = Some(pos);
        }
    }
    best
}

/// Try to split a rectangle vertically
fn try_vertical_split(
    rect: &Rectangle,
    existing_lines: &[DivisionLine],
    config: &MosaicConfig,
    rng: &mut impl Rng,
) -> Option<(Rectangle, Rectangle, DivisionLine)> {
    // Choose a random position along the width
    // Add extra margin to avoid very small cuts near edges
    let margin = config.min_cell_dimension * 1.5;
    let min_x = rect.x + margin;
    let max_x = rect.x + rect.width - margin;

    // Try multiple random positions to find a valid split
    // Bias AWAY from center to create more extreme aspect ratios
    if min_x < max_x {
        for _ in 0..10 {
            // Pick position biased toward edges (creates one wide, one narrow rectangle)
            let random_val = rng.random::<f64>();
            let split_x = if random_val < 0.5 {
                // Bias toward left edge (creates wide right rectangle)
                let bias = random_val * 2.0; // 0.0 to 1.0
                let bias_squared = bias * bias; // Stronger bias toward edge
                min_x + (max_x - min_x) * bias_squared * 0.4 // Split in left 40% of range
            } else {
                // Bias toward right edge (creates wide left rectangle)
                let bias = (random_val - 0.5) * 2.0; // 0.0 to 1.0
                let bias_squared = bias * bias;
                max_x - (max_x - min_x) * bias_squared * 0.4 // Split in right 40% of range
            };

            // Find where this vertical line would intersect with existing horizontal lines
            let (start_y, end_y) = find_line_extent_vertical(rect, split_x, existing_lines);

            // Create the two new rectangles
            let rect1 = Rectangle::new(rect.x, rect.y, split_x - rect.x, rect.height);
            let rect2 = Rectangle::new(split_x, rect.y, rect.x + rect.width - split_x, rect.height);

            // Check if the new rectangles would be valid
            if split_is_valid(&rect1, &rect2, config) {
                let line = DivisionLine {
                    start_x: split_x,
                    start_y,
                    end_x: split_x,
                    end_y,
                    is_horizontal: false,
                };

                return Some((rect1, rect2, line));
            }
        }
    }

    // Deterministic fallback — see `try_horizontal_split` for the rationale.
    let strict_min_x = rect.x + config.min_cell_dimension;
    let strict_max_x = rect.x + rect.width - config.min_cell_dimension;
    if strict_min_x < strict_max_x
        && let Some(split_x) = scan_for_valid_split(strict_min_x, strict_max_x, |split_x| {
            let rect1 = Rectangle::new(rect.x, rect.y, split_x - rect.x, rect.height);
            let rect2 = Rectangle::new(split_x, rect.y, rect.x + rect.width - split_x, rect.height);
            split_is_valid(&rect1, &rect2, config)
        })
    {
        let (start_y, end_y) = find_line_extent_vertical(rect, split_x, existing_lines);
        let rect1 = Rectangle::new(rect.x, rect.y, split_x - rect.x, rect.height);
        let rect2 = Rectangle::new(split_x, rect.y, rect.x + rect.width - split_x, rect.height);
        let line = DivisionLine {
            start_x: split_x,
            start_y,
            end_x: split_x,
            end_y,
            is_horizontal: false,
        };
        return Some((rect1, rect2, line));
    }

    None
}

/// Find where a horizontal line would end based on existing vertical lines
fn find_line_extent_horizontal(
    rect: &Rectangle,
    y: f64,
    existing_lines: &[DivisionLine],
) -> (f64, f64) {
    let mut start_x = rect.x;
    let mut end_x = rect.x + rect.width;

    // Check if any vertical lines intersect with this horizontal line
    for line in existing_lines {
        if !line.is_horizontal {
            // This is a vertical line
            let line_x = line.start_x;
            let line_y_min = line.start_y.min(line.end_y);
            let line_y_max = line.start_y.max(line.end_y);

            // Check if this vertical line crosses our horizontal line
            if line_x >= rect.x
                && line_x <= rect.x + rect.width
                && y >= line_y_min
                && y <= line_y_max
            {
                // This line intersects, stop here
                if line_x < rect.x + rect.width / 2.0 {
                    start_x = start_x.max(line_x);
                } else {
                    end_x = end_x.min(line_x);
                }
            }
        }
    }

    (start_x, end_x)
}

/// Find where a vertical line would end based on existing horizontal lines
fn find_line_extent_vertical(
    rect: &Rectangle,
    x: f64,
    existing_lines: &[DivisionLine],
) -> (f64, f64) {
    let mut start_y = rect.y;
    let mut end_y = rect.y + rect.height;

    // Check if any horizontal lines intersect with this vertical line
    for line in existing_lines {
        if line.is_horizontal {
            // This is a horizontal line
            let line_y = line.start_y;
            let line_x_min = line.start_x.min(line.end_x);
            let line_x_max = line.start_x.max(line.end_x);

            // Check if this horizontal line crosses our vertical line
            if line_y >= rect.y
                && line_y <= rect.y + rect.height
                && x >= line_x_min
                && x <= line_x_max
            {
                // This line intersects, stop here
                if line_y < rect.y + rect.height / 2.0 {
                    start_y = start_y.max(line_y);
                } else {
                    end_y = end_y.min(line_y);
                }
            }
        }
    }

    (start_y, end_y)
}

/// Weighted random selection based on provided weights
fn weighted_random_select(weights: &[f64], rng: &mut impl Rng) -> usize {
    let total: f64 = weights.iter().sum();
    let mut random = rng.random_range(0.0..total);

    for (i, &weight) in weights.iter().enumerate() {
        random -= weight;
        if random <= 0.0 {
            return i;
        }
    }

    // Fallback to last index (shouldn't happen due to floating point precision)
    weights.len() - 1
}

/// Categorize aspect ratio into orientation
fn categorize_orientation(aspect_ratio: f64) -> &'static str {
    if aspect_ratio > 1.2 {
        "landscape"
    } else if aspect_ratio < 0.83 {
        "portrait"
    } else {
        "square"
    }
}

/// Calculate how far an aspect ratio is from being square (1.0)
/// Higher values mean more extreme (less square)
fn aspect_extremeness(aspect: f64) -> f64 {
    (aspect.ln()).abs() // log scale distance from 1.0
}

/// Assign images to mosaic rectangles based on aspect ratio matching
pub fn assign_images_to_layout(
    rectangles: &[Rectangle],
    image_aspects: &[(usize, f64)], // (original_index, aspect_ratio)
) -> Vec<(Rectangle, usize)> {
    // Create a copy of rectangles and images so we can match them
    let mut available_rects: Vec<(usize, Rectangle)> =
        rectangles.iter().cloned().enumerate().collect();

    // Sort images by extremeness (least square first)
    // This prioritizes portrait and landscape images over square ones
    let mut available_images: Vec<(usize, f64)> = image_aspects.to_vec();
    available_images.sort_by(|a, b| {
        let extremeness_a = aspect_extremeness(a.1);
        let extremeness_b = aspect_extremeness(b.1);
        extremeness_b
            .partial_cmp(&extremeness_a)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut assignments: Vec<(Rectangle, usize)> = Vec::new();

    // Process images in order of extremeness (least square first)
    // For each image, find the best matching rectangle
    for (original_img_idx, img_aspect) in available_images {
        let img_orientation = categorize_orientation(img_aspect);

        // Find the best rectangle for this specific image
        let mut best_rect_match: Option<(usize, f64)> = None; // (rect_idx, score)

        for (rect_idx, (_rect_id, rect)) in available_rects.iter().enumerate() {
            let rect_aspect = rect.aspect_ratio();
            let rect_orientation = categorize_orientation(rect_aspect);

            // Calculate similarity score
            let score =
                calculate_match_score(img_aspect, img_orientation, rect_aspect, rect_orientation);

            if let Some((_, best_score)) = best_rect_match {
                if score > best_score {
                    best_rect_match = Some((rect_idx, score));
                }
            } else {
                best_rect_match = Some((rect_idx, score));
            }
        }

        // Assign this image to its best rectangle
        if let Some((rect_idx, _score)) = best_rect_match {
            let (_rect_id, rect) = available_rects.remove(rect_idx);
            assignments.push((rect, original_img_idx));
        }
    }

    assignments
}

/// Calculate how well an image matches a rectangle
fn calculate_match_score(
    img_aspect: f64,
    img_orientation: &str,
    rect_aspect: f64,
    rect_orientation: &str,
) -> f64 {
    // Start with aspect ratio similarity
    let aspect_diff = (rect_aspect - img_aspect).abs();
    let mut score = 1.0 / (1.0 + aspect_diff);

    // Apply orientation matching bonuses/penalties
    if rect_orientation == img_orientation {
        // Perfect orientation match - strong bonus
        score *= 20.0;
    } else if rect_orientation == "square" || img_orientation == "square" {
        // One is square - moderate penalty
        // Squares are flexible but not ideal
        score *= 2.0;
    } else {
        // Portrait/landscape mismatch - very heavy penalty
        // This should almost never happen unless there's no choice
        score *= 0.01;
    }

    // Additional bonus for very close aspect ratio matches
    if aspect_diff < 0.1 {
        score *= 1.5; // Extra bonus for near-perfect aspect match
    }

    score
}

/// Normalize `value` against the bounding-box `extent` and snap it to a CSS Grid line.
///
/// Grid lines are 1-based, hence the `+ 1`. For any rectangle inside the bounding box
/// the quotient is in `[0, 1]`, so the scaled result lands in `[0, grid_precision]`.
///
/// The `as` cast is unavoidable — std has no checked float-to-integer conversion, and
/// the alternatives (`to_int_unchecked`, or searching the integer range) are worse than
/// the thing they replace. What the NaN guard buys is that the cast's safety follows
/// from the two lines above it rather than from language trivia: `f64::clamp`
/// *propagates* NaN, so without the guard a zero `extent` would reach the cast as NaN
/// and land on line 1 only because float-to-int `as` happens to saturate. Guarded, the
/// clamp is a real bound, and the cast is exact on a value already proven finite,
/// non-negative, integral, and `<= grid_precision`.
fn grid_line(value: f64, extent: f64, grid_precision: u32) -> u32 {
    let precision = f64::from(grid_precision);
    let scaled = (value / extent) * precision;
    if scaled.is_nan() {
        return 1;
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "guarded non-NaN, then clamped to [0, grid_precision] and rounded to an \
                  integer — the cast is exact, not merely saturating"
    )]
    let line = scaled.round().clamp(0.0, precision) as u32;
    line + 1
}

/// Scale the vertical CSS Grid track count for tall canvases so row snapping
/// stays fine (~24px/track at 1200px width, `grid_precision = 100`) without
/// exceeding a safe CSS Grid track budget or letting track gaps crowd out tracks.
fn scaled_grid_rows(max_x: f64, max_y: f64, grid_precision: u32) -> u32 {
    const MAX_GRID_ROWS: u32 = 1000;
    if max_x <= 0.0 || max_y <= 0.0 || !max_x.is_finite() || !max_y.is_finite() {
        return grid_precision;
    }

    let cap = grid_precision.max(MAX_GRID_ROWS);
    let target = (0.5 * (max_y / max_x) * f64::from(grid_precision)).round();
    if !target.is_finite() {
        return cap;
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "guarded finite, clamped to [grid_precision, cap] and rounded to an integer"
    )]
    let rows = target.clamp(f64::from(grid_precision), f64::from(cap)) as u32;
    rows
}

/// Convert mosaic rectangles to CSS Grid coordinates
pub fn rectangles_to_grid_layout(
    rectangles: &[Rectangle],
    grid_precision: u32,
    container_height: f64,
) -> MosaicLayout {
    // Find the bounding box. `total_cmp` rather than `partial_cmp().unwrap()`: a NaN
    // edge would otherwise panic here, and `grid_line` already absorbs a NaN extent.
    let max_x = rectangles
        .iter()
        .map(|r| r.x + r.width)
        .max_by(f64::total_cmp)
        .unwrap_or(1.0);
    let max_y = rectangles
        .iter()
        .map(|r| r.y + r.height)
        .max_by(f64::total_cmp)
        .unwrap_or(1.0);

    let grid_cols = grid_precision;
    let grid_rows = scaled_grid_rows(max_x, max_y, grid_precision);

    // Convert each rectangle to grid coordinates
    let cells: Vec<MosaicCell> = rectangles
        .iter()
        .map(|rect| {
            let col_start = grid_line(rect.x, max_x, grid_cols);
            let col_end = grid_line(rect.x + rect.width, max_x, grid_cols);
            let row_start = grid_line(rect.y, max_y, grid_rows);
            let row_end = grid_line(rect.y + rect.height, max_y, grid_rows);

            MosaicCell {
                row_start,
                row_end,
                col_start,
                col_end,
            }
        })
        .collect();

    MosaicLayout {
        cells,
        grid_rows,
        grid_cols,
        container_height,
    }
}

/// Generate a complete mosaic layout with image assignments
pub fn generate_mosaic_with_images(
    num_images: usize,
    image_aspects: &[(usize, f64)],
    config: &MosaicConfig,
    grid_precision: u32,
) -> (MosaicLayout, Vec<usize>) {
    // Store the container height from config
    let container_height = config.container_height;

    // Generate the mosaic rectangles
    let rectangles = generate_mosaic_layout(num_images, config);

    // Assign images to rectangles, convert the matched rectangles to grid
    // coordinates, then sort matched `(cell, img_idx)` pairs in visual grid
    // reading order (top to bottom, left to right) so DOM order and
    // above-the-fold eager loading match the rendered grid.
    let assignments = assign_images_to_layout(&rectangles, image_aspects);
    let (assigned_rectangles, image_order): (Vec<Rectangle>, Vec<usize>) =
        assignments.into_iter().unzip();

    let mut layout =
        rectangles_to_grid_layout(&assigned_rectangles, grid_precision, container_height);

    let mut paired: Vec<(MosaicCell, usize)> = layout.cells.into_iter().zip(image_order).collect();
    paired.sort_by_key(|(cell, _)| (cell.row_start, cell.col_start));
    let (cells, image_order): (Vec<MosaicCell>, Vec<usize>) = paired.into_iter().unzip();
    layout.cells = cells;

    (layout, image_order)
}

/// Calculate orientation bias from image aspect ratios
pub fn calculate_orientation_bias(image_aspects: &[(usize, f64)]) -> OrientationBias {
    let mut num_portrait = 0;
    let mut num_landscape = 0;
    let mut num_square = 0;

    for (_, aspect) in image_aspects {
        let orientation = categorize_orientation(*aspect);
        match orientation {
            "portrait" => num_portrait += 1,
            "landscape" => num_landscape += 1,
            "square" => num_square += 1,
            _ => {}
        }
    }

    OrientationBias {
        num_portrait,
        num_landscape,
        num_square,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle_creation() {
        let rect = Rectangle::new(0.0, 0.0, 100.0, 200.0);
        assert_eq!(rect.width, 100.0);
        assert_eq!(rect.height, 200.0);
        assert_eq!(rect.area(), 20000.0);
        assert_eq!(rect.aspect_ratio(), 0.5);
    }

    #[test]
    fn test_generate_single_image() {
        let config = MosaicConfig::default();
        let layout = generate_mosaic_layout(1, &config);
        assert_eq!(layout.len(), 1);
        assert_eq!(layout[0].width, config.container_width);
        assert_eq!(layout[0].height, config.container_height);
    }

    #[test]
    fn test_generate_multiple_images() {
        let config = MosaicConfig {
            container_width: 1200.0,
            container_height: 800.0,
            min_cell_dimension: 80.0, // Smaller minimum to allow more splits
            min_aspect_ratio: 0.5,
            max_aspect_ratio: 2.5,
            orientation_bias: None,
        };
        let layout = generate_mosaic_layout(5, &config);

        // Should have at least 2 rectangles and attempt to get close to 5
        // The algorithm may not always achieve exactly 5 due to constraints
        assert!(layout.len() >= 2, "Should generate at least 2 rectangles");
        assert!(layout.len() <= 5, "Should not exceed requested count");

        // All rectangles should have positive dimensions
        for rect in &layout {
            assert!(rect.width > 0.0);
            assert!(rect.height > 0.0);
        }
    }

    #[test]
    fn generate_fills_extreme_tall_container() {
        // Regression: galleries with many photos produce a very tall canvas
        // (e.g. 1200x4600). Vertical splits are geometrically impossible there
        // and only near-central horizontal cuts are valid, but the sampler
        // biases toward the edges — so the first split failed ~38% of the time
        // and the layout collapsed to a single cell, dropping every other
        // photo. The deterministic fallback split must now place every image.
        let config = MosaicConfig {
            container_width: 1200.0,
            container_height: 4600.0,
            min_cell_dimension: 180.0,
            min_aspect_ratio: 0.4,
            max_aspect_ratio: 3.0,
            orientation_bias: None,
        };
        for _ in 0..300 {
            let layout = generate_mosaic_layout(23, &config);
            assert_eq!(layout.len(), 23, "every photo must get its own cell");
        }
    }

    #[test]
    fn generate_fills_large_tall_galleries() {
        for &num_images in &[32usize, 50, 100] {
            let container_height = 600.0 * (count_as_f64(num_images) / 3.0);
            let config = MosaicConfig {
                container_width: 1200.0,
                container_height,
                min_cell_dimension: 180.0,
                min_aspect_ratio: 0.4,
                max_aspect_ratio: 3.0,
                orientation_bias: None,
            };

            for _ in 0..20 {
                let layout = generate_mosaic_layout(num_images, &config);
                assert_eq!(
                    layout.len(),
                    num_images,
                    "expected {num_images} cells for 1200x{container_height} canvas"
                );

                let expected_area = config.container_width * config.container_height;
                let total_area: f64 = layout.iter().map(Rectangle::area).sum();
                assert!(
                    (total_area - expected_area).abs() < 1e-3,
                    "layout area {total_area} must equal canvas area {expected_area} (no gaps or overlaps)"
                );

                for rect in &layout {
                    assert!(
                        rect.width >= config.min_cell_dimension - 1e-6,
                        "cell width {} below minimum {}",
                        rect.width,
                        config.min_cell_dimension
                    );
                    assert!(
                        rect.height >= config.min_cell_dimension - 1e-6,
                        "cell height {} below minimum {}",
                        rect.height,
                        config.min_cell_dimension
                    );
                    assert!(
                        rect.aspect_ratio() >= config.min_aspect_ratio - 1e-6,
                        "cell aspect {} below minimum {}",
                        rect.aspect_ratio(),
                        config.min_aspect_ratio
                    );
                    assert!(
                        rect.aspect_ratio() <= config.max_aspect_ratio + 1e-6,
                        "cell aspect {} above maximum {}",
                        rect.aspect_ratio(),
                        config.max_aspect_ratio
                    );
                }
            }
        }
    }

    #[test]
    fn rectangles_to_grid_layout_scales_rows_for_tall_canvas() {
        let container_width = 1200.0;
        let container_height = 6400.0;
        let rectangles = vec![
            Rectangle::new(0.0, 0.0, 1200.0, 200.0),
            Rectangle::new(0.0, 200.0, 1200.0, 6200.0),
        ];

        let layout = rectangles_to_grid_layout(&rectangles, 100, container_height);

        assert_eq!(layout.grid_cols, 100);
        assert!(
            layout.grid_rows > layout.grid_cols,
            "tall canvas ({container_width}x{container_height}) should scale grid_rows above {}, got {}",
            layout.grid_cols,
            layout.grid_rows
        );
        assert!(
            layout.grid_rows <= 1000,
            "grid_rows {} should stay within CSS Grid safe track cap",
            layout.grid_rows
        );
        for cell in &layout.cells {
            assert!(cell.row_start < cell.row_end);
            assert!(cell.col_start < cell.col_end);
            assert!(cell.row_end <= layout.grid_rows + 1);
            assert!(cell.col_end <= layout.grid_cols + 1);
        }
    }

    #[test]
    fn scaled_grid_rows_handles_edge_cases() {
        assert_eq!(scaled_grid_rows(1200.0, 1200.0, 100), 100, "square canvas");
        assert_eq!(scaled_grid_rows(1200.0, 600.0, 100), 100, "wide canvas");
        assert_eq!(
            scaled_grid_rows(1200.0, 6400.0, 100),
            267,
            "32-photo tall canvas"
        );
        assert_eq!(
            scaled_grid_rows(1200.0, 40000.0, 100),
            1000,
            "capped at safe track limit"
        );
        assert_eq!(scaled_grid_rows(0.0, 6400.0, 100), 100, "zero width");
        assert_eq!(scaled_grid_rows(f64::NAN, 6400.0, 100), 100, "NaN width");
    }

    #[test]
    fn generate_fills_wide_canvas() {
        let config = MosaicConfig {
            container_width: 6400.0,
            container_height: 1200.0,
            min_cell_dimension: 180.0,
            min_aspect_ratio: 0.4,
            max_aspect_ratio: 2.5,
            orientation_bias: None,
        };
        for _ in 0..20 {
            let layout = generate_mosaic_layout(16, &config);
            assert_eq!(layout.len(), 16);
            for rect in &layout {
                assert!(rect.aspect_ratio() >= config.min_aspect_ratio - 1e-6);
                assert!(rect.aspect_ratio() <= config.max_aspect_ratio + 1e-6);
            }
        }
    }

    #[test]
    fn generate_mosaic_with_images_pairs_each_photo_with_its_matched_cell() {
        // 6 extreme portraits and 6 landscapes: extremeness ordering puts all 6
        // portraits ahead of the landscapes (|ln(0.45)| > |ln(1.8)|). If
        // `generate_mosaic_with_images` pairs `layout.cells` in unaligned
        // rectangle order against `image_order`, portraits and landscapes get
        // scrambled into mismatched cells.
        let mut aspects = Vec::new();
        for i in 0..6 {
            aspects.push((i, 0.45)); // portrait
        }
        for i in 6..12 {
            aspects.push((i, 1.8)); // landscape
        }

        let config = MosaicConfig {
            container_width: 1200.0,
            container_height: 2400.0,
            min_cell_dimension: 180.0,
            min_aspect_ratio: 0.4,
            max_aspect_ratio: 3.0,
            orientation_bias: Some(calculate_orientation_bias(&aspects)),
        };

        for _ in 0..20 {
            let (layout, image_order) = generate_mosaic_with_images(12, &aspects, &config, 100);
            assert_eq!(layout.cells.len(), 12);
            assert_eq!(image_order.len(), 12);

            let mut sorted_order = image_order.clone();
            sorted_order.sort_unstable();
            assert_eq!(sorted_order, (0..12).collect::<Vec<_>>());

            // Cells must be emitted in visual reading order (top-to-bottom, left-to-right).
            for pair in layout.cells.windows(2) {
                assert!(
                    (pair[0].row_start, pair[0].col_start)
                        <= (pair[1].row_start, pair[1].col_start),
                    "cells out of reading order: {:?} before {:?}",
                    pair[0],
                    pair[1]
                );
            }

            let cell_aspect = |cell: &MosaicCell| {
                let w =
                    f64::from(cell.col_end - cell.col_start) / f64::from(layout.grid_cols) * 1200.0;
                let h = f64::from(cell.row_end - cell.row_start) / f64::from(layout.grid_rows)
                    * layout.container_height;
                w / h
            };

            // Snap-safe no-inversion invariant: thresholds (< 0.70, > 1.45) sit
            // well beyond the ~6% grid-snapping margin around 0.83 and 1.2, so
            // a snapped cell past either threshold had that orientation pre-snap.
            // A portrait can only overflow into a clearly landscape cell once no
            // clearly portrait cell is left holding a landscape (and vice versa).
            let portrait_in_landscape = layout
                .cells
                .iter()
                .zip(image_order.iter())
                .any(|(c, &idx)| cell_aspect(c) > 1.45 && idx < 6);
            let landscape_in_portrait = layout
                .cells
                .iter()
                .zip(image_order.iter())
                .any(|(c, &idx)| cell_aspect(c) < 0.70 && idx >= 6);

            assert!(
                !(portrait_in_landscape && landscape_in_portrait),
                "orientation inversion: a portrait landed in a >1.45 cell while a landscape landed in a <0.70 cell"
            );
        }
    }

    #[test]
    fn generate_mosaic_with_images_preserves_grid_invariants_for_large_galleries() {
        for &n in &[32usize, 50, 100] {
            let aspects: Vec<(usize, f64)> = (0..n)
                .map(|i| {
                    let ratio = match i % 8 {
                        0 => 0.65,
                        1 => 0.8,
                        _ => 1.5,
                    };
                    (i, ratio)
                })
                .collect();
            let container_height = 600.0 * (count_as_f64(n) / 3.0);
            let config = MosaicConfig {
                container_width: 1200.0,
                container_height,
                min_cell_dimension: 180.0,
                min_aspect_ratio: 0.4,
                max_aspect_ratio: 3.0,
                orientation_bias: Some(calculate_orientation_bias(&aspects)),
            };

            let (layout, image_order) = generate_mosaic_with_images(n, &aspects, &config, 100);
            assert_eq!(layout.cells.len(), n);

            let mut sorted_order = image_order.clone();
            sorted_order.sort_unstable();
            assert_eq!(sorted_order, (0..n).collect::<Vec<_>>());

            // Safe CSS Grid track/gap headroom even at 12px gaps.
            assert!(
                f64::from(layout.grid_rows - 1) * 12.0 < container_height,
                "grid_rows {} with 12px gaps would overflow {container_height}px",
                layout.grid_rows
            );

            // Reading order, non-degenerate spans, in-bounds lines, exact full coverage,
            // and pairwise non-overlap.
            let mut covered_area: u64 = 0;
            for (i, cell) in layout.cells.iter().enumerate() {
                assert!(cell.row_start >= 1 && cell.row_start < cell.row_end);
                assert!(cell.row_end <= layout.grid_rows + 1);
                assert!(cell.col_start >= 1 && cell.col_start < cell.col_end);
                assert!(cell.col_end <= layout.grid_cols + 1);
                if i > 0 {
                    let prev = &layout.cells[i - 1];
                    assert!((prev.row_start, prev.col_start) <= (cell.row_start, cell.col_start));
                }
                covered_area += u64::from(cell.row_end - cell.row_start)
                    * u64::from(cell.col_end - cell.col_start);

                for other in &layout.cells[i + 1..] {
                    let overlaps = cell.row_start < other.row_end
                        && other.row_start < cell.row_end
                        && cell.col_start < other.col_end
                        && other.col_start < cell.col_end;
                    assert!(!overlaps, "cells overlap: {cell:?} and {other:?}");
                }
            }

            let expected_grid_area = u64::from(layout.grid_rows) * u64::from(layout.grid_cols);
            assert_eq!(
                covered_area, expected_grid_area,
                "grid cells must tile the full {}x{} grid without gaps",
                layout.grid_cols, layout.grid_rows
            );
        }
    }

    #[test]
    fn test_weighted_random_select() {
        let mut rng = rand::rng();
        let weights = vec![0.1, 0.2, 0.7];

        // Run multiple times to ensure it doesn't panic
        for _ in 0..100 {
            let idx = weighted_random_select(&weights, &mut rng);
            assert!(idx < weights.len());
        }
    }

    #[test]
    fn test_assign_images_to_layout() {
        let config = MosaicConfig::default();
        let layout = generate_mosaic_layout(3, &config);

        // Create some test images with different aspect ratios
        let images = vec![
            (0, 1.5),  // Landscape
            (1, 0.75), // Portrait
            (2, 1.0),  // Square
        ];

        let assignments = assign_images_to_layout(&layout, &images);

        // Should have exactly 3 assignments
        assert_eq!(assignments.len(), 3);

        // Each image should be assigned
        let mut assigned_images: Vec<usize> = assignments.iter().map(|(_, idx)| *idx).collect();
        assigned_images.sort_unstable();
        assert_eq!(assigned_images, vec![0, 1, 2]);
    }

    #[test]
    fn test_aspect_extremeness() {
        // Square should have lowest extremeness (close to 0)
        assert!(aspect_extremeness(1.0) < 0.01);

        // More extreme aspect ratios should have higher values
        let square_extremeness = aspect_extremeness(1.0);
        let slightly_wide = aspect_extremeness(1.3);
        let wide = aspect_extremeness(2.0);
        let very_wide = aspect_extremeness(3.0);
        let tall = aspect_extremeness(0.5);
        let very_tall = aspect_extremeness(0.33);

        assert!(slightly_wide > square_extremeness);
        assert!(wide > slightly_wide);
        assert!(very_wide > wide);
        assert!(tall > square_extremeness);
        assert!(very_tall > tall);

        // Portrait and landscape with same distance from 1.0 should have similar extremeness
        assert!((aspect_extremeness(2.0) - aspect_extremeness(0.5)).abs() < 0.01);
    }

    #[test]
    fn test_image_assignment_prioritizes_extreme_aspects() {
        let config = MosaicConfig::default();
        let layout = generate_mosaic_layout(4, &config);

        // Create images: one very extreme, one somewhat extreme, two nearly square
        let images = vec![
            (0, 0.4),  // Very tall portrait (most extreme)
            (1, 1.05), // Nearly square
            (2, 1.8),  // Landscape (somewhat extreme)
            (3, 0.95), // Nearly square
        ];

        let assignments = assign_images_to_layout(&layout, &images);

        // All images should be assigned
        assert_eq!(assignments.len(), 4);

        // Verify all images are present
        let mut assigned_images: Vec<usize> = assignments.iter().map(|(_, idx)| *idx).collect();
        assigned_images.sort_unstable();
        assert_eq!(assigned_images, vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_orientation_matching_prevents_mismatches() {
        // Create rectangles with clear orientations
        let rectangles = vec![
            Rectangle::new(0.0, 0.0, 100.0, 200.0), // Portrait (0.5)
            Rectangle::new(0.0, 0.0, 200.0, 100.0), // Landscape (2.0)
            Rectangle::new(0.0, 0.0, 150.0, 150.0), // Square (1.0)
        ];

        // Create images with matching orientations
        let images = vec![
            (0, 0.6), // Portrait
            (1, 1.8), // Landscape
            (2, 1.0), // Square
        ];

        let assignments = assign_images_to_layout(&rectangles, &images);

        // Verify all images are assigned
        assert_eq!(assignments.len(), 3);

        // Check that orientations match
        for (rect, img_idx) in &assignments {
            let rect_orientation = categorize_orientation(rect.aspect_ratio());
            let img_aspect = images.iter().find(|(idx, _)| idx == img_idx).unwrap().1;
            let img_orientation = categorize_orientation(img_aspect);

            // Orientations should match or one should be square (which is flexible)
            assert!(
                rect_orientation == img_orientation
                    || rect_orientation == "square"
                    || img_orientation == "square",
                "Mismatch: rect orientation {} (aspect {}) assigned to image orientation {} (aspect {})",
                rect_orientation,
                rect.aspect_ratio(),
                img_orientation,
                img_aspect
            );
        }
    }

    #[test]
    fn test_match_score_favors_orientation_match() {
        // Portrait image
        let portrait_img = 0.7;
        let portrait_img_orient = categorize_orientation(portrait_img);

        // Portrait rectangle (good match)
        let portrait_rect = 0.75;
        let portrait_rect_orient = categorize_orientation(portrait_rect);

        // Landscape rectangle (bad match)
        let landscape_rect = 1.8;
        let landscape_rect_orient = categorize_orientation(landscape_rect);

        let portrait_score = calculate_match_score(
            portrait_img,
            portrait_img_orient,
            portrait_rect,
            portrait_rect_orient,
        );

        let landscape_score = calculate_match_score(
            portrait_img,
            portrait_img_orient,
            landscape_rect,
            landscape_rect_orient,
        );

        // Portrait rectangle should score much higher for portrait image
        assert!(
            portrait_score > landscape_score * 10.0,
            "Portrait match score {portrait_score} should be much higher than landscape mismatch score {landscape_score}"
        );
    }

    #[test]
    fn grid_line_maps_the_normal_range() {
        assert_eq!(grid_line(0.0, 100.0, 100), 1, "start of the axis");
        assert_eq!(grid_line(100.0, 100.0, 100), 101, "end of the axis");
        assert_eq!(grid_line(50.0, 100.0, 100), 51, "midpoint rounds cleanly");
    }

    /// A degenerate layout must still yield a valid 1-based grid line. NaN is handled
    /// by an explicit guard rather than by the clamp, because `f64::clamp` propagates
    /// NaN — this case is what stops that guard being deleted as redundant.
    #[test]
    fn grid_line_survives_degenerate_extents() {
        assert_eq!(grid_line(0.0, 0.0, 100), 1, "0/0 is NaN, guarded to line 1");
        assert_eq!(
            grid_line(5.0, 0.0, 100),
            101,
            "x/0 is +inf, clamped to the end"
        );
        assert_eq!(grid_line(-5.0, 100.0, 100), 1, "negatives floor at line 1");
    }
}
