/// A window size in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSize {
    /// Width in logical pixels.
    pub width: f64,
    /// Height in logical pixels.
    pub height: f64,
}

/// The smallest window the app allows.
pub const MIN_WINDOW_SIZE: WindowSize = WindowSize {
    width: 960.0,
    height: 640.0,
};

/// The window size used on first launch and for unsaved sessions.
pub const DEFAULT_WINDOW_SIZE: WindowSize = WindowSize {
    width: 1100.0,
    height: 720.0,
};

/// Pick the initial window size from a previously saved one.
///
/// `None` yields [`DEFAULT_WINDOW_SIZE`]; a saved size is kept but each
/// dimension is clamped up to at least [`MIN_WINDOW_SIZE`].
pub fn initial_window_size(saved: Option<WindowSize>) -> WindowSize {
    match saved {
        None => DEFAULT_WINDOW_SIZE,
        Some(s) => WindowSize {
            width: s.width.max(MIN_WINDOW_SIZE.width),
            height: s.height.max(MIN_WINDOW_SIZE.height),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_gives_default() {
        assert_eq!(initial_window_size(None), DEFAULT_WINDOW_SIZE);
        assert_eq!(
            DEFAULT_WINDOW_SIZE,
            WindowSize {
                width: 1100.0,
                height: 720.0
            }
        );
    }

    #[test]
    fn saved_larger_than_min_is_unchanged() {
        let s = WindowSize {
            width: 1300.0,
            height: 900.0,
        };
        assert_eq!(initial_window_size(Some(s)), s);
    }

    #[test]
    fn narrow_saved_width_clamped_up() {
        let got = initial_window_size(Some(WindowSize {
            width: 500.0,
            height: 2000.0,
        }));
        assert_eq!(
            got,
            WindowSize {
                width: 960.0,
                height: 2000.0
            }
        );
    }

    #[test]
    fn short_saved_height_clamped_up() {
        let got = initial_window_size(Some(WindowSize {
            width: 2000.0,
            height: 100.0,
        }));
        assert_eq!(
            got,
            WindowSize {
                width: 2000.0,
                height: 640.0
            }
        );
    }
}
