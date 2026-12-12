use crate::{EndOfSystemExclusive, MetaEvent, SystemExclusive};

#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use crate::RunCtx;
#[cfg(feature = "async_parsing")]
use atom_parser::AsyncReader;
#[cfg(feature = "sync_parsing")]
use atom_parser::Reader;
#[cfg(any(feature = "async_parsing", feature = "sync_parsing"))]
use atom_parser::{Options, ParseError};

use atom_parser::{Offset, Parsed, Varint};

#[derive(Debug)]
pub struct Event<O = usize> {
    pub delta_vtime: <Varint<u32> as Parsed>::Output<O>,
    pub kind: EventKind<O>,
}

#[derive(Debug)]
pub enum EventKind<O = usize> {
    Midi { channel: u8, ev: MidiEvent },
    SystemExclusive(SystemExclusive<O>),
    SystemExclusiveEnd(EndOfSystemExclusive<O>),
    Meta(MetaEvent<O>),
}

#[derive(Debug)]
pub enum MidiEvent {
    NoteOff {
        note_num: u8,
        velocity: u8,
    },
    NoteOn {
        note_num: u8,
        velocity: u8,
    },
    PolyphonicAftertouch {
        note_num: u8,
        pressure: u8,
    },
    ControlChange {
        controller_num: u8,
        controller_val: u8,
    },
    ProgramChange {
        program_num: u8,
    },
    ChannelAftertouch {
        pressure: u8,
    },
    PitchBend {
        bend: u16,
    },
}

impl<O: Offset> Event<O> {
    #[cfg(feature = "sync_parsing")]
    pub fn parse_with_run<R: Reader<O>, P: Options>(
        reader: &mut R,
        opts: P,
        run: &mut Option<RunCtx>,
    ) -> Result<Self, ParseError> {
        let delta_vtime = <Varint<u32>>::parse(reader, &opts)?;

        use atom_parser::Parse;
        let first_byte = u8::parse(reader, &opts)?;
        let identifier = RunCtx::try_from_bits(first_byte, &opts)?;

        if !identifier.msb() {
            if run
                .map(|r| matches!(r.status(), crate::run_ctx::Message::System))
                .unwrap_or(true)
            {
                panic!("status not set")
            }

            let ctx = run.unwrap();
            let status = ctx.status();

            Ok(Event {
                delta_vtime,
                kind: EventKind::Midi {
                    channel: ctx.channel(),
                    ev: MidiEvent::parse_from_status(reader, &opts, &status, Some(first_byte))?,
                },
            })
        } else {
            *run = Some(identifier);
            use crate::run_ctx::Message;
            let ev = match identifier.status() {
                Message::System => {
                    let kind = match identifier.channel() {
                        0x0 => EventKind::SystemExclusive(SystemExclusive::parse(reader, &opts)?),
                        0x7 => EventKind::SystemExclusiveEnd(EndOfSystemExclusive::parse(
                            reader, &opts,
                        )?),
                        0xf => EventKind::Meta(MetaEvent::parse(reader, &opts)?),
                        0x1..=0x6 | 0x8..=0xe => panic!("unknown system event"),
                        _ => unreachable!(),
                    };
                    return Ok(Event { delta_vtime, kind });
                }
                s => MidiEvent::parse_from_status(reader, opts, &s, None)?,
            };

            Ok(Event {
                delta_vtime,
                kind: EventKind::Midi {
                    ev,
                    channel: identifier.channel(),
                },
            })
        }
    }

    #[cfg(feature = "async_parsing")]
    pub async fn parse_with_run_async<R: AsyncReader<O> + Unpin, P: Options + Unpin>(
        reader: &mut R,
        opts: P,
        run: &mut Option<RunCtx>,
    ) -> Result<Self, ParseError>
    where
        O: Unpin,
    {
        let delta_vtime = <Varint<u32>>::parse_async(reader, &opts).await?;

        use atom_parser::AsyncParse;
        let first_byte = u8::parse_async(reader, &opts).await?;
        let identifier = RunCtx::try_from_bits(first_byte, &opts)?;

        if !identifier.msb() {
            if run
                .map(|r| matches!(r.status(), crate::run_ctx::Message::System))
                .unwrap_or(true)
            {
                panic!("status not set")
            }

            let ctx = run.unwrap();
            let status = ctx.status();

            Ok(Event {
                delta_vtime,
                kind: EventKind::Midi {
                    channel: ctx.channel(),
                    ev: MidiEvent::parse_from_status_async(
                        reader,
                        &opts,
                        &status,
                        Some(first_byte),
                    )
                    .await?,
                },
            })
        } else {
            *run = Some(identifier);
            use crate::run_ctx::Message;
            let ev = match identifier.status() {
                Message::System => {
                    let kind = match identifier.channel() {
                        0x0 => EventKind::SystemExclusive(
                            SystemExclusive::parse_async(reader, &opts).await?,
                        ),
                        0x7 => EventKind::SystemExclusiveEnd(
                            EndOfSystemExclusive::parse_async(reader, &opts).await?,
                        ),
                        0xf => EventKind::Meta(MetaEvent::parse_async(reader, &opts).await?),
                        0x1..=0x6 | 0x8..=0xe => panic!("unknown system event"),
                        _ => unreachable!(),
                    };
                    return Ok(Event { delta_vtime, kind });
                }
                s => MidiEvent::parse_from_status_async(reader, opts, &s, None).await?,
            };

            Ok(Event {
                delta_vtime,
                kind: EventKind::Midi {
                    ev,
                    channel: identifier.channel(),
                },
            })
        }
    }
}

#[cfg(feature = "sync_parsing")]
fn parse_single<O: Offset, R: Reader<O>, P: Options>(
    reader: &mut R,
    opts: P,
    existing: Option<u8>,
) -> Result<u8, ParseError> {
    use atom_parser::Parse;
    if let Some(b) = existing {
        Ok(b)
    } else {
        u8::parse(reader, opts)
    }
}

#[cfg(feature = "sync_parsing")]
fn parse_double<O: Offset, R: Reader<O>, P: Options>(
    reader: &mut R,
    opts: P,
    existing: Option<u8>,
) -> Result<(u8, u8), ParseError> {
    use atom_parser::Parse;
    if let Some(b) = existing {
        let other = u8::parse(reader, &opts)?;
        Ok((b, other))
    } else {
        let [lsb, msb] = <[u8; 2]>::parse(reader, &opts)?;
        Ok((lsb, msb))
    }
}

#[cfg(feature = "async_parsing")]
async fn parse_single_async<O: Offset + Unpin, R: AsyncReader<O> + Unpin, P: Options + Unpin>(
    reader: &mut R,
    opts: P,
    existing: Option<u8>,
) -> Result<u8, ParseError> {
    use atom_parser::AsyncParse;
    if let Some(b) = existing {
        Ok(b)
    } else {
        u8::parse_async(reader, opts).await
    }
}

#[cfg(feature = "async_parsing")]
async fn parse_double_async<O: Offset + Unpin, R: AsyncReader<O> + Unpin, P: Options + Unpin>(
    reader: &mut R,
    opts: P,
    existing: Option<u8>,
) -> Result<(u8, u8), ParseError> {
    use atom_parser::AsyncParse;
    if let Some(b) = existing {
        let other = u8::parse_async(reader, &opts).await?;
        Ok((b, other))
    } else {
        let [lsb, msb] = <[u8; 2]>::parse_async(reader, &opts).await?;
        Ok((lsb, msb))
    }
}

impl MidiEvent {
    #[cfg(feature = "sync_parsing")]
    pub fn parse_from_status<O: Offset, R: Reader<O>, P: Options>(
        reader: &mut R,
        opts: P,
        status: &crate::run_ctx::Message,
        existing: Option<u8>,
    ) -> Result<Self, ParseError> {
        use crate::run_ctx::Message;
        Ok(match status {
            Message::NoteOff => {
                let (note_num, velocity) = parse_double(reader, &opts, existing)?;
                MidiEvent::NoteOff { note_num, velocity }
            }
            Message::NoteOn => {
                let (note_num, velocity) = parse_double(reader, &opts, existing)?;
                MidiEvent::NoteOn { note_num, velocity }
            }
            Message::PolyphonicAftertouch => {
                let (note_num, pressure) = parse_double(reader, &opts, existing)?;
                MidiEvent::PolyphonicAftertouch { note_num, pressure }
            }
            Message::ControlChange => {
                let (controller_num, controller_val) = parse_double(reader, &opts, existing)?;
                MidiEvent::ControlChange {
                    controller_num,
                    controller_val,
                }
            }
            Message::ProgramChange => {
                let program_num = parse_single(reader, opts, existing)?;
                MidiEvent::ProgramChange { program_num }
            }
            Message::ChannelAftertouch => {
                let pressure = parse_single(reader, opts, existing)?;
                MidiEvent::ChannelAftertouch { pressure }
            }
            Message::PitchBend => {
                let (lsb, msb) = parse_double(reader, &opts, existing)?;
                let bend = (lsb as u16) | ((msb as u16) << 7);
                MidiEvent::PitchBend { bend }
            }
            Message::System => unreachable!(),
        })
    }

    #[cfg(feature = "async_parsing")]
    pub async fn parse_from_status_async<
        O: Offset + Unpin,
        R: AsyncReader<O> + Unpin,
        P: Options + Unpin,
    >(
        reader: &mut R,
        opts: P,
        status: &crate::run_ctx::Message,
        existing: Option<u8>,
    ) -> Result<Self, ParseError> {
        use crate::run_ctx::Message;
        Ok(match status {
            Message::NoteOff => {
                let (note_num, velocity) = parse_double_async(reader, &opts, existing).await?;
                MidiEvent::NoteOff { note_num, velocity }
            }
            Message::NoteOn => {
                let (note_num, velocity) = parse_double_async(reader, &opts, existing).await?;
                MidiEvent::NoteOn { note_num, velocity }
            }
            Message::PolyphonicAftertouch => {
                let (note_num, pressure) = parse_double_async(reader, &opts, existing).await?;
                MidiEvent::PolyphonicAftertouch { note_num, pressure }
            }
            Message::ControlChange => {
                let (controller_num, controller_val) =
                    parse_double_async(reader, &opts, existing).await?;
                MidiEvent::ControlChange {
                    controller_num,
                    controller_val,
                }
            }
            Message::ProgramChange => {
                let program_num = parse_single_async(reader, opts, existing).await?;
                MidiEvent::ProgramChange { program_num }
            }
            Message::ChannelAftertouch => {
                let pressure = parse_single_async(reader, opts, existing).await?;
                MidiEvent::ChannelAftertouch { pressure }
            }
            Message::PitchBend => {
                let (lsb, msb) = parse_double_async(reader, &opts, existing).await?;
                let bend = (lsb as u16) | ((msb as u16) << 7);
                MidiEvent::PitchBend { bend }
            }
            Message::System => unreachable!(),
        })
    }
}
