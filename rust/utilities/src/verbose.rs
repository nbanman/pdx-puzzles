#[macro_export]
macro_rules! debug_println {
    ($enabled:expr, $($arg:tt)*) => {
        if $enabled {
            println!($($arg)*);
            std::io::Write::flush(&mut std::io::stdout()).unwrap();
        }
    };
}

#[macro_export]
macro_rules! debug_print {
    ($enabled:expr, $($arg:tt)*) => {
        if $enabled {
            print!($($arg)*);
            std::io::Write::flush(&mut std::io::stdout()).unwrap();
        }
    };
}
