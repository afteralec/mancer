use crate::NEWLINE;

#[derive(Debug, Copy, Clone)]
pub enum Asset {
    Title,
    Logo,
    MainMenu,
    UsernamePrompt,
    PassphrasePrompt,
}

#[derive(Debug, Copy, Clone)]
pub struct Assets {
    title: &'static str,
    logo: &'static str,
}

impl Assets {
    #[must_use]
    pub const fn new(title: &'static str, logo: &'static str) -> Self {
        Self { title, logo }
    }

    #[must_use]
    pub fn get(&self, asset: Asset) -> String {
        match asset {
            Asset::Title => self.title.to_string(),
            Asset::Logo => self.logo.to_string(),
            Asset::MainMenu => self.main_menu(),
            Asset::UsernamePrompt => "Please enter your username:".to_string(),
            Asset::PassphrasePrompt => "Please enter your passphrase:".to_string(),
        }
    }

    fn main_menu(&self) -> String {
        let title = self.title;
        let logo = self.logo;
        format!("{title}{NEWLINE}{logo}{NEWLINE}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_assets_new() {
        let custom_title = "Custom Title";
        let custom_logo = "Custom Logo";

        let assets = Assets::new(custom_title, custom_logo);

        assert_eq!(assets.title, custom_title);
        assert_eq!(assets.logo, custom_logo);
    }

    #[test]
    fn test_main_menu_formatting() {
        let custom_title = "Test Title";
        let custom_logo = "Test Logo";
        let assets = Assets::new(custom_title, custom_logo);

        let menu = assets.main_menu();
        let expected = format!("{custom_title}{NEWLINE}{custom_logo}{NEWLINE}");

        assert_eq!(menu, expected);
    }

    #[test]
    fn test_assets_debug() {
        let assets = Assets::new("Debug Title", "Debug Logo");
        let debug_str = format!("{assets:?}");

        assert!(debug_str.contains("Assets"));
        assert!(debug_str.contains("Debug Title"));
        assert!(debug_str.contains("Debug Logo"));
    }

    #[test]
    fn test_assets_clone() {
        let original = Assets::new("Original Title", "Original Logo");
        let cloned = original;

        assert_eq!(original.title, cloned.title);
        assert_eq!(original.logo, cloned.logo);
    }

    #[test]
    fn test_assets_copy() {
        let original = Assets::new("Copy Title", "Copy Logo");
        let copied = original;

        assert_eq!(original.title, "Copy Title");
        assert_eq!(copied.title, "Copy Title");
        assert_eq!(original.logo, "Copy Logo");
        assert_eq!(copied.logo, "Copy Logo");
    }

    #[test]
    fn test_empty_assets() {
        let assets = Assets::new("", "");
        let menu = assets.main_menu();

        let expected = format!("{NEWLINE}{NEWLINE}");
        assert_eq!(menu, expected);
    }

    #[test]
    fn test_assets_with_special_characters() {
        let title_with_newlines = "Title\nwith\nnewlines";
        let logo_with_tabs = "Logo\twith\ttabs";

        let assets = Assets::new(title_with_newlines, logo_with_tabs);
        let menu = assets.main_menu();

        assert!(menu.contains(title_with_newlines));
        assert!(menu.contains(logo_with_tabs));
    }

    #[test]
    fn test_const_new_function() {
        const ASSETS: Assets = Assets::new("Const Title", "Const Logo");

        assert_eq!(ASSETS.title, "Const Title");
        assert_eq!(ASSETS.logo, "Const Logo");
    }

    #[test]
    fn test_line_ending_constants() {
        assert_eq!(crate::NEWLINE, "\r\n");
    }
}
