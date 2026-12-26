use crate::error::{Error, Reason};
use crate::primitive::{Derived, Presentation, Width};
use crate::program::{ArgumentId, Message, Piece};
use crate::resolve::inference::postponed::Postponed;
use crate::resolve::inference::{Inference, Obligation};
use crate::resolve::unknowns::{Inferred, Unknown, Value};
use crate::syntax::{self, Expr, Kind, Placeholder, PlaceholderForm, Reference};

struct Matched<'s> {
    captured: Vec<(usize, &'s str)>,
    pieces: Vec<Piece>,
}

fn matched(source: &syntax::Message) -> Result<Matched<'_>, Error> {
    let error = |line, construct, name| {
        let reason = Reason::Meaning { construct, name };
        Error { line, reason }
    };
    let given = &source.arguments;
    let mut captured: Vec<(usize, &str)> = Vec::new();
    let mut referred = |line, reference| match reference {
        &Reference::At(index) => {
            let is_given = usize::from(index) < given.len();
            let missing = || error(line, "missing argument", index.to_string());
            let id = is_given.then_some(ArgumentId(index.into()));
            id.ok_or_else(missing)
        }
        Reference::Named(name) => {
            let names = given.iter().map(|argument| argument.name.as_deref());
            let names = names.chain(captured.iter().map(|(_, name)| Some(*name)));
            let names: Vec<Option<&str>> = names.collect();
            let known = names.iter().position(|known| *known == Some(name));
            let id = known.unwrap_or(given.len() + captured.len());
            captured.extend(known.is_none().then_some((line, name.as_str())));
            Ok(ArgumentId(id))
        }
    };
    let pieces = source.pieces.iter().map(|piece| {
        let Placeholder {
            line,
            argument,
            form,
        } = match piece {
            syntax::Piece::Text(text) => return Ok(Piece::Text(text.clone())),
            syntax::Piece::Placeholder(placeholder) => placeholder,
        };
        let id = referred(*line, argument)?;
        let (presentation, padding, precision) = match form {
            PlaceholderForm::Supported {
                presentation,
                padding,
                precision,
            } => (*presentation, padding, *precision),
            PlaceholderForm::Unsupported(option) => {
                return Err(error(*line, "format option", option.clone()));
            }
        };
        let padding = padding.as_ref();
        let padding = padding.map(|padding| padding.try_map(|width| referred(*line, width)));
        Ok(Piece::Argument {
            id,
            presentation,
            padding: padding.transpose()?,
            precision,
        })
    });
    let pieces = pieces.collect::<Result<Vec<_>, _>>()?;
    let used: Vec<ArgumentId> = pieces.iter().flat_map(Piece::arguments).collect();
    let unused = (0..given.len())
        .map(ArgumentId)
        .find(|id| !used.contains(id));
    match unused.map(|ArgumentId(index)| (index, &given[index])) {
        None => Ok(Matched { captured, pieces }),
        Some((index, unused)) => {
            let name = unused.name.clone().unwrap_or(index.to_string());
            Err(error(unused.value.line, "unused argument", name))
        }
    }
}

impl Inference<'_> {
    pub(super) fn message(
        &mut self,
        source: &syntax::Message,
    ) -> Result<Message<Inferred, Unknown>, Error> {
        let Matched { captured, pieces } = matched(source)?;
        let captured = captured.into_iter().map(|(line, name)| {
            let kind = Kind::Local(name.to_string());
            Expr { line, kind }
        });
        let captured: Vec<Expr> = captured.collect();
        let given = source.arguments.iter().map(|argument| &argument.value);
        let sources: Vec<&Expr> = given.chain(&captured).collect();
        let arguments = sources.iter().map(|argument| {
            let argument = self.unsettled(argument, None)?;
            Ok(self.behind(argument))
        });
        let arguments = arguments.collect::<Result<Vec<_>, _>>()?;
        for piece in &pieces {
            let Piece::Argument {
                id,
                presentation,
                padding,
                precision,
            } = piece
            else {
                continue;
            };
            let (line, ty) = (sources[id.0].line, arguments[id.0].ty);
            match presentation {
                Presentation::Display => {
                    self.asked(Postponed::Shown { line, ty })?;
                    if precision.is_some() {
                        self.asked(Postponed::Precise { line, ty })?;
                    }
                }
                Presentation::Debug { .. } => {
                    let derived = Derived::Debug;
                    self.obligations.push(Obligation { line, derived, ty });
                }
            }
            if let Some(Width::Argument(id)) = padding.as_ref().map(|padding| padding.width) {
                let (_, width) = self.unknowns.behind(arguments[id.0].ty);
                let [width, size] = [width, Value::USIZE].map(Inferred::Value);
                self.same(sources[id.0].line, width, size)?;
            }
        }
        Ok(Message { arguments, pieces })
    }
}
