use super::*;

#[allow(clippy::large_enum_variant)]
#[derive(
  EnumDiscriminants, PartialEq, Eq, PartialOrd, Ord, Debug, Clone, IntoStaticStr,
)]
#[strum(serialize_all = "kebab-case")]
#[strum_discriminants(name(AttributeDiscriminant))]
#[strum_discriminants(derive(EnumString, Ord, PartialOrd))]
#[strum_discriminants(strum(serialize_all = "kebab-case"))]
pub(crate) enum Attribute<'src> {
  Android,
  Arg {
    help: Option<StringLiteral<'src>>,
    long: Option<StringLiteral<'src>>,
    long_key: Option<Token<'src>>,
    name: StringLiteral<'src>,
    pattern: Option<Pattern<'src>>,
    short: Option<StringLiteral<'src>>,
    value: Option<StringLiteral<'src>>,
  },
  Confirm {
    default: Option<bool>,
    prompt: Option<Expression<'src>>,
  },
  Default,
  Doc(Option<StringLiteral<'src>>),
  Dragonfly,
  Env(StringLiteral<'src>, StringLiteral<'src>),
  ExitMessage,
  Extension(StringLiteral<'src>),
  Freebsd,
  Group(StringLiteral<'src>),
  Linux,
  Macos,
  Metadata(Vec<StringLiteral<'src>>),
  Netbsd,
  NoCd,
  NoExitMessage,
  NoQuiet,
  Openbsd,
  Parallel,
  PositionalArguments,
  Private,
  Script(Option<Interpreter<StringLiteral<'src>>>),
  Unix,
  Windows,
  WorkingDirectory(StringLiteral<'src>),
}

impl AttributeDiscriminant {
  pub(crate) fn accepts_keyword_arguments(self) -> bool {
    matches!(self, Self::Arg | Self::Confirm)
  }

  pub(crate) fn accepts_bare_keywords(self) -> bool {
    matches!(self, Self::Arg)
  }

  fn argument_range(self) -> RangeInclusive<usize> {
    match self {
      Self::Android
      | Self::Default
      | Self::Dragonfly
      | Self::ExitMessage
      | Self::Freebsd
      | Self::Linux
      | Self::Macos
      | Self::Netbsd
      | Self::NoCd
      | Self::NoExitMessage
      | Self::NoQuiet
      | Self::Openbsd
      | Self::Parallel
      | Self::PositionalArguments
      | Self::Private
      | Self::Unix
      | Self::Windows => 0..=0,
      Self::Confirm | Self::Doc => 0..=1,
      Self::Script => 0..=usize::MAX,
      Self::Arg | Self::Extension | Self::Group | Self::WorkingDirectory => 1..=1,
      Self::Env => 2..=2,
      Self::Metadata => 1..=usize::MAX,
    }
  }
}

impl<'src> Attribute<'src> {
  fn check_option_name(
    parameter: &StringLiteral<'src>,
    literal: &StringLiteral<'src>,
  ) -> CompileResult<'src> {
    if literal.cooked.contains('=') {
      return Err(
        literal
          .token
          .error(CompileErrorKind::OptionNameContainsEqualSign {
            parameter: parameter.cooked.clone(),
          }),
      );
    }

    if literal.cooked.is_empty() {
      return Err(literal.token.error(CompileErrorKind::OptionNameEmpty {
        parameter: parameter.cooked.clone(),
      }));
    }

    Ok(())
  }

  pub(crate) fn new(
    name: Name<'src>,
    discriminant: AttributeDiscriminant,
    arguments: Vec<(Token<'src>, Expression<'src>)>,
    mut keyword_arguments: BTreeMap<&'src str, (Name<'src>, Option<StringLiteral<'src>>)>,
  ) -> CompileResult<'src, Self> {
    let found = arguments.len();
    let range = discriminant.argument_range();
    if !range.contains(&found) {
      return Err(
        name.error(CompileErrorKind::AttributeArgumentCountMismatch {
          attribute: name,
          found,
          min: *range.start(),
          max: *range.end(),
        }),
      );
    }

    if matches!(discriminant, AttributeDiscriminant::Confirm) {
      let prompt = arguments.into_iter().next().map(|(_, expr)| expr);

      let default = keyword_arguments
        .remove("default")
        .map(|(key, literal)| {
          let literal = literal.ok_or_else(|| {
            key.error(CompileErrorKind::AttributeKeyMissingValue { key })
          })?;
          match literal.cooked.as_ref() {
            "yes" => Ok(true),
            "no" => Ok(false),
            _ => Err(
              literal
                .token
                .error(CompileErrorKind::ConfirmAttributeInvalidDefault {
                  value: literal.cooked.to_string(),
                }),
            ),
          }
        })
        .transpose()?;

      if let Some((_name, (keyword, _literal))) = keyword_arguments.into_iter().next() {
        return Err(keyword.error(CompileErrorKind::UnknownAttributeKeyword {
          attribute: name.lexeme(),
          keyword: keyword.lexeme(),
        }));
      }

      return Ok(Self::Confirm { default, prompt });
    }

    let arguments = arguments
      .into_iter()
      .map(|(token, argument)| {
        let Expression::StringLiteral { string_literal } = argument else {
          return Err(token.error(CompileErrorKind::AttributeArgumentExpression {
            attribute: name.lexeme(),
          }));
        };
        Ok(string_literal)
      })
      .collect::<CompileResult<Vec<StringLiteral>>>()?;

    let attribute = match discriminant {
      AttributeDiscriminant::Arg => {
        let arg = arguments.into_iter().next().unwrap();

        let (long, long_key) = keyword_arguments
          .remove("long")
          .map(|(name, literal)| {
            if let Some(literal) = literal {
              Self::check_option_name(&arg, &literal)?;
              Ok((Some(literal), None))
            } else {
              Ok((Some(arg.clone()), Some(*name)))
            }
          })
          .transpose()?
          .unwrap_or((None, None));

        let short = Self::remove_required(&mut keyword_arguments, "short")?
          .map(|(_key, literal)| {
            Self::check_option_name(&arg, &literal)?;

            if literal.cooked.chars().count() != 1 {
              return Err(literal.token.error(
                CompileErrorKind::ShortOptionWithMultipleCharacters {
                  parameter: arg.cooked.clone(),
                },
              ));
            }

            Ok(literal)
          })
          .transpose()?;

        let pattern = Self::remove_required(&mut keyword_arguments, "pattern")?
          .map(|(_key, literal)| Pattern::new(&literal))
          .transpose()?;

        let value = Self::remove_required(&mut keyword_arguments, "value")?
          .map(|(key, literal)| {
            if long.is_none() && short.is_none() {
              return Err(key.error(CompileErrorKind::ArgAttributeValueRequiresOption));
            }
            Ok(literal)
          })
          .transpose()?;

        let help =
          Self::remove_required(&mut keyword_arguments, "help")?.map(|(_key, literal)| literal);

        Self::Arg {
          help,
          long,
          long_key,
          name: arg,
          pattern,
          short,
          value,
        }
      }
      AttributeDiscriminant::Android => Self::Android,
      AttributeDiscriminant::Confirm => unreachable!(),
      AttributeDiscriminant::Default => Self::Default,
      AttributeDiscriminant::Doc => Self::Doc(arguments.into_iter().next()),
      AttributeDiscriminant::Dragonfly => Self::Dragonfly,
      AttributeDiscriminant::Env => {
        let [key, value]: [StringLiteral; 2] = arguments.try_into().unwrap();
        Self::Env(key, value)
      }
      AttributeDiscriminant::ExitMessage => Self::ExitMessage,
      AttributeDiscriminant::Extension => Self::Extension(arguments.into_iter().next().unwrap()),
      AttributeDiscriminant::Freebsd => Self::Freebsd,
      AttributeDiscriminant::Group => Self::Group(arguments.into_iter().next().unwrap()),
      AttributeDiscriminant::Linux => Self::Linux,
      AttributeDiscriminant::Macos => Self::Macos,
      AttributeDiscriminant::Metadata => Self::Metadata(arguments),
      AttributeDiscriminant::Netbsd => Self::Netbsd,
      AttributeDiscriminant::NoCd => Self::NoCd,
      AttributeDiscriminant::NoExitMessage => Self::NoExitMessage,
      AttributeDiscriminant::NoQuiet => Self::NoQuiet,
      AttributeDiscriminant::Openbsd => Self::Openbsd,
      AttributeDiscriminant::Parallel => Self::Parallel,
      AttributeDiscriminant::PositionalArguments => Self::PositionalArguments,
      AttributeDiscriminant::Private => Self::Private,
      AttributeDiscriminant::Script => Self::Script({
        let mut arguments = arguments.into_iter();
        arguments.next().map(|command| Interpreter {
          command,
          arguments: arguments.collect(),
        })
      }),
      AttributeDiscriminant::Unix => Self::Unix,
      AttributeDiscriminant::Windows => Self::Windows,
      AttributeDiscriminant::WorkingDirectory => {
        Self::WorkingDirectory(arguments.into_iter().next().unwrap())
      }
    };

    if let Some((_name, (keyword_name, _literal))) = keyword_arguments.into_iter().next() {
      return Err(
        keyword_name.error(CompileErrorKind::UnknownAttributeKeyword {
          attribute: name.lexeme(),
          keyword: keyword_name.lexeme(),
        }),
      );
    }

    Ok(attribute)
  }

  fn remove_required(
    keyword_arguments: &mut BTreeMap<&'src str, (Name<'src>, Option<StringLiteral<'src>>)>,
    key: &'src str,
  ) -> CompileResult<'src, Option<(Name<'src>, StringLiteral<'src>)>> {
    let Some((key, literal)) = keyword_arguments.remove(key) else {
      return Ok(None);
    };

    let literal =
      literal.ok_or_else(|| key.error(CompileErrorKind::AttributeKeyMissingValue { key }))?;

    Ok(Some((key, literal)))
  }

  pub(crate) fn discriminant(&self) -> AttributeDiscriminant {
    self.into()
  }

  pub(crate) fn name(&self) -> &'static str {
    self.into()
  }

  pub(crate) fn repeatable(&self) -> bool {
    matches!(
      self,
      Attribute::Arg { .. } | Attribute::Env(_, _) | Attribute::Group(_) | Attribute::Metadata(_),
    )
  }
}

impl Display for Attribute<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.name())?;

    match self {
      Self::Arg {
        help,
        long,
        long_key: _,
        name,
        pattern,
        short,
        value,
      } => {
        write!(f, "({name}")?;

        if let Some(long) = long {
          write!(f, ", long={long}")?;
        }

        if let Some(short) = short {
          write!(f, ", short={short}")?;
        }

        if let Some(pattern) = pattern {
          write!(f, ", pattern={}", pattern.token.lexeme())?;
        }

        if let Some(value) = value {
          write!(f, ", value={value}")?;
        }

        if let Some(help) = help {
          write!(f, ", help={help}")?;
        }

        write!(f, ")")?;
      }
      Self::Android
      | Self::Confirm {
        default: None,
        prompt: None,
      }
      | Self::Default
      | Self::Doc(None)
      | Self::Dragonfly
      | Self::ExitMessage
      | Self::Freebsd
      | Self::Linux
      | Self::Macos
      | Self::Netbsd
      | Self::NoCd
      | Self::NoExitMessage
      | Self::NoQuiet
      | Self::Openbsd
      | Self::Parallel
      | Self::PositionalArguments
      | Self::Private
      | Self::Script(None)
      | Self::Unix
      | Self::Windows => {}
      Self::Confirm { default, prompt } => {
        let has_prompt = prompt.is_some();
        let has_default = default.is_some();
        if has_prompt || has_default {
          write!(f, "(")?;
          if let Some(prompt) = prompt {
            write!(f, "{prompt}")?;
            if has_default {
              write!(f, ", ")?;
            }
          }
          if let Some(default) = default {
            write!(
              f,
              "default=\"{}\"",
              if *default { "yes" } else { "no" }
            )?;
          }
          write!(f, ")")?;
        }
      }
      Self::Env(key, value) => write!(f, "({key}, {value})")?,
      Self::Doc(Some(argument))
      | Self::Extension(argument)
      | Self::Group(argument)
      | Self::WorkingDirectory(argument) => write!(f, "({argument})")?,
      Self::Metadata(arguments) => {
        write!(f, "(")?;
        for (i, argument) in arguments.iter().enumerate() {
          if i > 0 {
            write!(f, ", ")?;
          }
          write!(f, "{argument}")?;
        }
        write!(f, ")")?;
      }
      Self::Script(Some(shell)) => write!(f, "({shell})")?,
    }

    Ok(())
  }
}

impl Serialize for Attribute<'_> {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    use serde::ser::SerializeMap;

    match self {
      Self::Arg {
        help,
        long,
        long_key: _,
        name,
        pattern,
        short,
        value,
      } => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry(
          "arg",
          &serde_json::json!({
            "help": help.as_ref().map(|s| &s.cooked),
            "long": long.as_ref().map(|s| &s.cooked),
            "name": &name.cooked,
            "pattern": pattern.as_ref().map(|p| p.original()),
            "short": short.as_ref().map(|s| &s.cooked),
            "value": value.as_ref().map(|s| &s.cooked),
          }),
        )?;
        map.end()
      }
      Self::Confirm { default, prompt } => {
        let mut map = serializer.serialize_map(Some(1))?;
        match default {
          None => {
            map.serialize_entry("confirm", prompt)?;
          }
          Some(default) => {
            let prompt_val = prompt
              .as_ref()
              .map(|p| serde_json::to_value(p).unwrap());
            map.serialize_entry(
              "confirm",
              &serde_json::json!({
                "default": default,
                "prompt": prompt_val,
              }),
            )?;
          }
        }
        map.end()
      }
      Self::Doc(prompt) => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("doc", &prompt.as_ref().map(|p| &p.cooked))?;
        map.end()
      }
      Self::Env(key, value) => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("env", &serde_json::json!([&key.cooked, &value.cooked]))?;
        map.end()
      }
      Self::Extension(ext) => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("extension", &ext.cooked)?;
        map.end()
      }
      Self::Group(group) => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("group", &group.cooked)?;
        map.end()
      }
      Self::Metadata(args) => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry(
          "metadata",
          &args.iter().map(|a| &a.cooked).collect::<Vec<_>>(),
        )?;
        map.end()
      }
      Self::Script(interpreter) => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("script", interpreter)?;
        map.end()
      }
      Self::WorkingDirectory(dir) => {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("working-directory", &dir.cooked)?;
        map.end()
      }
      _ => serializer.serialize_str(self.name()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn name() {
    assert_eq!(Attribute::NoExitMessage.name(), "no-exit-message");
  }
}
