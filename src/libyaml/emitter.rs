use crate::libyaml::error::Error as LibyamlError;
use libyaml_safer::{
    Emitter as SaferEmitter, Encoding, Event as SaferEvent, MappingStyle,
    ScalarStyle as SaferScalarStyle, SequenceStyle,
};
use std::io;

#[derive(Debug)]
pub(crate) enum Error {
    Libyaml(LibyamlError),
}

pub(crate) struct Emitter<'a> {
    safer_emitter: SaferEmitter<'a>,
    // The writer is stored inside safer_emitter, so we need to track it separately
    // for into_inner(). We use a pointer to avoid the borrow checker issue.
    writer_ptr: *mut (dyn io::Write + 'a),
}

#[derive(Debug)]
pub(crate) enum Event<'a> {
    StreamStart,
    StreamEnd,
    DocumentStart,
    DocumentEnd,
    Scalar(Scalar<'a>),
    SequenceStart(Sequence),
    SequenceEnd,
    MappingStart(Mapping),
    MappingEnd,
}

#[derive(Debug)]
pub(crate) struct Scalar<'a> {
    pub tag: Option<String>,
    pub value: &'a str,
    pub style: ScalarStyle,
}

#[derive(Debug)]
pub(crate) enum ScalarStyle {
    Any,
    Plain,
    SingleQuoted,
    Literal,
}

#[derive(Debug)]
pub(crate) struct Sequence {
    pub tag: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Mapping {
    pub tag: Option<String>,
}

impl<'a> Emitter<'a> {
    pub fn new(write: Box<dyn io::Write + 'a>) -> Emitter<'a> {
        let mut safer_emitter = SaferEmitter::new();
        safer_emitter.set_unicode(true);
        safer_emitter.set_width(-1);

        // Store pointer to writer before passing reference to emitter
        let writer_ptr: *mut (dyn io::Write + 'a) = Box::into_raw(write);
        unsafe {
            safer_emitter.set_output(&mut *writer_ptr);
        }

        Emitter {
            safer_emitter,
            writer_ptr,
        }
    }

    pub fn emit(&mut self, event: Event) -> Result<(), Error> {
        let safer_event = convert_event(event)?;
        self.safer_emitter
            .emit(safer_event)
            .map_err(|err| Error::Libyaml(LibyamlError::from_safer_error(err)))
    }

    pub fn flush(&mut self) -> Result<(), Error> {
        self.safer_emitter
            .flush()
            .map_err(|err| Error::Libyaml(LibyamlError::from_safer_error(err)))
    }

    pub fn into_inner(self) -> Box<dyn io::Write + 'a> {
        // Reconstruct the Box from the raw pointer
        // This is safe because we created it with Box::into_raw in new()
        unsafe { Box::from_raw(self.writer_ptr) }
    }
}

fn convert_event(event: Event) -> Result<SaferEvent, Error> {
    match event {
        Event::StreamStart => Ok(SaferEvent::stream_start(Encoding::Utf8)),
        Event::StreamEnd => Ok(SaferEvent::stream_end()),
        Event::DocumentStart => Ok(SaferEvent::document_start(None, &[], true)),
        Event::DocumentEnd => Ok(SaferEvent::document_end(true)),
        Event::Scalar(scalar) => {
            let style = match scalar.style {
                ScalarStyle::Any => SaferScalarStyle::Any,
                ScalarStyle::Plain => SaferScalarStyle::Plain,
                ScalarStyle::SingleQuoted => SaferScalarStyle::SingleQuoted,
                ScalarStyle::Literal => SaferScalarStyle::Literal,
            };
            Ok(SaferEvent::scalar(
                None,
                scalar.tag.as_deref(),
                scalar.value,
                scalar.tag.is_none(),
                scalar.tag.is_none(),
                style,
            ))
        }
        Event::SequenceStart(sequence) => Ok(SaferEvent::sequence_start(
            None,
            sequence.tag.as_deref(),
            sequence.tag.is_none(),
            SequenceStyle::Any,
        )),
        Event::SequenceEnd => Ok(SaferEvent::sequence_end()),
        Event::MappingStart(mapping) => Ok(SaferEvent::mapping_start(
            None,
            mapping.tag.as_deref(),
            mapping.tag.is_none(),
            MappingStyle::Any,
        )),
        Event::MappingEnd => Ok(SaferEvent::mapping_end()),
    }
}
