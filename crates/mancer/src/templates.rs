use derive_more::{Display, From};
use std::path::Path;

#[doc(inline)]
pub use minijinja::context;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Display, From)]
pub enum Error {
    #[from]
    Io(std::io::Error),
    #[from]
    Render(minijinja::Error),
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Render(e) => Some(e),
        }
    }
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct Id(&'static str);

impl Id {
    #[must_use]
    const fn new(id: &'static str) -> Self {
        Self(id)
    }

    #[must_use]
    const fn as_str(&self) -> &'static str {
        self.0
    }
}

impl From<&'static str> for Id {
    fn from(id: &'static str) -> Self {
        Self(id)
    }
}

impl PartialEq<&str> for Id {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Template {
    id: Id,
    source: &'static str,
}

impl Template {
    #[must_use]
    pub(crate) const fn new(id: &'static str, source: &'static str) -> Self {
        Self {
            id: Id::new(id),
            source,
        }
    }
}

pub struct Templates {
    env: minijinja::Environment<'static>,
}

impl Templates {
    /// Builds an environment and registers every template in `templates` under its id.
    ///
    /// # Errors
    ///
    /// Returns an error when the syntax configuration is invalid or a template fails to parse.
    pub(crate) fn new(templates: &[Template]) -> Result<Self> {
        let mut env = minijinja::Environment::new();
        env.set_auto_escape_callback(|_| minijinja::AutoEscape::None);
        env.set_syntax(
            minijinja::syntax::SyntaxConfig::builder()
                .trim_blocks(true)
                .lstrip_blocks(true)
                .keep_trailing_newline(true)
                .build()?,
        );
        for template in templates {
            env.add_template(template.id.as_str(), template.source)?;
        }
        Ok(Self { env })
    }

    /// Renders the template registered under `id` with `context`.
    ///
    /// # Errors
    ///
    /// Returns an error when `id` is not registered or rendering fails.
    pub fn render(&self, id: &str, context: impl Into<minijinja::Value>) -> Result<String> {
        Ok(self.env.get_template(id)?.render(context)?)
    }

    /// Renders each `(relative path, template id)` pair under `root`, calling `wrote` after each file.
    ///
    /// # Errors
    ///
    /// Returns an error when a directory cannot be created, a template cannot be rendered, or a file cannot be written.
    pub fn write(
        &self,
        root: &Path,
        files: &[(&str, &str)],
        context: &minijinja::Value,
        wrote: &mut dyn FnMut(),
    ) -> Result<()> {
        for (relative, id) in files {
            let path = root.join(relative);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, self.render(id, context.clone())?)?;
            wrote();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{context, Template, Templates};

    #[test]
    fn render_reads_the_context() -> Result<(), Box<dyn std::error::Error>> {
        let templates = Templates::new(&[Template::new("greeting", "Hello {{ name }}!")])?;
        let rendered = templates.render("greeting", context! { name => "Nyx" })?;
        if rendered != "Hello Nyx!" {
            return Err(format!("rendered {rendered:?}").into());
        }
        Ok(())
    }
}
