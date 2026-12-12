mod manufacturer_id;
pub use manufacturer_id::ManufacturerId;
pub mod event;
pub use event::Event;

use atom_parser::{FourCC, Varint, make_atom};

make_atom! {
    #[derive(Debug)]
    struct MidiFile {
        header: MidiHeader,
        #[trailing_array]
        chunks: Chunk,
    }

    #[derive(Debug)]
    struct MidiHeader {
        #[expected(FourCC::new(*b"MThd"))]
        chunk_type: FourCC,
        #[payload_length]
        size: u32,
        #[padded]
        header: Header,
    }

    #[derive(Debug)]
    #[enum_repr(u16)]
    enum MidiFormat {
        SingleTrack = 0,
        MultiTrack = 1,
        IndependentTracks = 2,
    }

    #[derive(Debug)]
    struct TimeDivision(u16);

    #[derive(Debug)]
    struct Header {
        format: MidiFormat,
        track_count: u16,
        time_division: TimeDivision,
    }

    #[derive(Debug)]
    struct Chunk {
        #[tag]
        chunk_type: FourCC,
        #[payload_length]
        size: u32,
        #[tagged]
        chunk: enum ChunkKind {
            Track,
        }
    }

    #[derive(Debug)]
    #[tag(FourCC, FourCC::new(*b"MTrk"))]
    struct Track {
        // Trailing<Event>, but the contents of Event
        // are context dependent
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    #[tag(u8, 0xf0)]
    struct SystemExclusive {
        #[payload_length]
        len: Varint<u32>,
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    #[tag(u8, 0xf7)]
    struct EndOfSystemExclusive {
        #[payload_length]
        len: Varint<u32>,
        #[payload]
        bytes: Vec<u8>,
    }

    #[derive(Debug)]
    #[tag(u8, 0xff)]
    struct MetaEvent {
        #[tag]
        ty: u8,
        #[payload_length]
        len: Varint<u32>,
        #[tagged]
        event: enum MetaEventKind {
            SequenceNumber,
            #[override_tag(0x1)]
            StringData as Text,
            #[override_tag(0x2)]
            StringData as CopyrightNotice,
            #[override_tag(0x3)]
            StringData as SequenceOrTrackName,
            #[override_tag(0x4)]
            StringData as InstrumentName,
            #[override_tag(0x5)]
            StringData as Lyric,
            #[override_tag(0x6)]
            StringData as Marker,
            #[override_tag(0x7)]
            StringData as CuePoint,
            MidiChannelPrefix,
            EndOfTrack,
            SetTempo,
            SmpteOffset,
            TimeSignature,
            KeySignature,
            SequencerSpecificEvent,
        }
    }

    #[derive(Debug)]
    #[tag(u8, 0x0)]
    struct SequenceNumber {
        num: u16,
    }

    #[derive(Debug)]
    struct StringData {
        #[payload]
        text: String,
    }

    #[derive(Debug)]
    #[tag(u8, 0x20)]
    struct MidiChannelPrefix {
        prefix: u8,
    }

    #[derive(Debug)]
    #[tag(u8, 0x2f)]
    struct EndOfTrack { }

    #[derive(Debug)]
    #[tag(u8, 0x51)]
    struct SetTempo {
        ms_per_quarter_note: [u8; 3],
    }

    #[derive(Debug)]
    #[tag(u8, 0x54)]
    struct SmpteOffset {
        hr: u8,
        min: u8,
        sec: u8,
        frames: u8,
        fractional_frames: u8,
    }

    #[derive(Debug)]
    #[tag(u8, 0x54)]
    struct TimeSignature {
        time_sig_num: u8,
        time_sig_den: u8,
        midi_clocks_per_metronome: u8,
        number_of_32nd_notes_in_qnote: u8,
    }

    #[derive(Debug)]
    #[enum_repr(i8)]
    enum Signature {
        SevenFlats = -7,
        OneFlat = -1,
        KeyOfC = 0,
        OneSharp = 1,
        SevenSharps = 7,
    }

    #[derive(Debug)]
    #[tag(u8, 0x59)]
    struct KeySignature {
        signature: Signature,
        minor_key: bool,
    }

    #[derive(Debug)]
    #[tag(u8, 0x7f)]
    struct SequencerSpecificEvent {
        manufacturer_id: ManufacturerId,
        #[payload]
        data: Vec<u8>,
    }
}

make_atom! {
    #[derive(Clone, Copy)]
    #[bitfield_repr(u8)]
    struct RunCtx {
        #[bits(4)]
        channel: u8,
        #[enum_bits(3)]
        status: enum Message {
            NoteOff = 0x0,
            NoteOn = 0x1,
            PolyphonicAftertouch = 0x2,
            ControlChange = 0x3,
            ProgramChange = 0x4,
            ChannelAftertouch = 0x5,
            PitchBend = 0x6,
            System = 0x7,
        },
        #[flag]
        msb: bool,
    }
}

#[cfg(all(test, any(feature = "async_parsing", feature = "sync_parsing")))]
const TEST_FILE: &str = "../Benny_Oschmann-Defiance.mid";

#[cfg(feature = "sync_parsing")]
#[test]
fn midi() {
    #[cfg(feature = "std")]
    let mut r = atom_parser::FileReader::<_, 1024>::from_path(TEST_FILE).unwrap();
    #[cfg(not(feature = "std"))]
    let mut r = {
        let bytes = std::fs::read(TEST_FILE).unwrap();
        atom_parser::InMemoryReader::from_buf(bytes)
    };

    let opts = atom_parser::ParseOptions {
        endianess: atom_parser::Endianess::Big,
        ..Default::default()
    };
    use atom_parser::{Parse, Readable};
    let midi = MidiFile::parse(&mut r, &opts).unwrap();
    println!("midi: {midi:?}");
    let mut chunk_iter = midi.chunks(&mut r, &opts).unwrap();
    while let Some(chunk) = chunk_iter.next() {
        let mut r = chunk_iter.reader();
        let chunk = chunk.unwrap();
        if let crate::chunk::ChunkKind::Track(track) = chunk.chunk {
            let mut run = None;
            let mut r = atom_parser::BacktrackReader::from_extent(&mut r, track.bytes.extent());
            while r.remaining_size() > 0 {
                let ev = Event::parse_with_run(&mut r, &opts, &mut run).unwrap();
                println!("{ev:?}");
            }
        }
    }
    panic!()
}

#[cfg(feature = "async_parsing")]
#[tokio::test]
async fn midi_async() {
    #[cfg(feature = "std")]
    let mut r = {
        let file = tokio::fs::File::open(TEST_FILE).await.unwrap();
        let size = file.metadata().await.unwrap().len();
        let file = std::sync::Arc::new(file.into_std().await);
        atom_parser::reader::AsyncFileReader::<_, 1024>::new(file, size)
    };
    #[cfg(not(feature = "std"))]
    let mut r = {
        let bytes = std::fs::read(TEST_FILE).unwrap();
        atom_parser::InMemoryReader::from_buf(bytes)
    };

    let opts = atom_parser::ParseOptions {
        endianess: atom_parser::Endianess::Big,
        ..Default::default()
    };
    use atom_parser::{AsyncParse, Readable};
    use tokio_stream::StreamExt;

    let midi = MidiFile::parse_async(&mut r, &opts).await.unwrap();
    println!("midi: {midi:?}");
    let mut chunk_iter = midi.chunks_async(&mut r, &opts).unwrap();
    while let Some(chunk) = chunk_iter.next().await {
        let mut r = chunk_iter.reader();
        let chunk = chunk.unwrap();
        if let crate::chunk::ChunkKind::Track(track) = chunk.chunk {
            let mut run = None;
            let mut r = atom_parser::BacktrackReader::from_extent(&mut r, track.bytes.extent());
            while r.remaining_size() > 0 {
                let ev = Event::parse_with_run_async(&mut r, &opts, &mut run)
                    .await
                    .unwrap();
                println!("{ev:?}");
            }
        }
    }
    panic!()
}
