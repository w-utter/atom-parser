use crate::Group;
use crate::values::*;

#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::explicit_len::TagLength;
#[cfg(any(feature = "sync_parsing", feature = "async_parsing"))]
use crate::{GroupAndElement, TransferSyntaxCtx, WithTransferSyntax};

#[derive(Debug)]
pub enum DictionaryValue<T: atom_parser::Parsed, O> {
    Expected(T::Output<O>),
    // FIXME: for whatever reason, not boxing this bricks the compiler
    // maybe its an issue with computing the layout if its combined with
    // DicomEntry seems to scale compilation time exponentially with the amount of
    // entries specified, but preferrably this box would be removed.
    Unexpected(Box<UnknownDicomEntry<O>>),
}

impl<T: atom_parser::Parsed, O: core::fmt::Debug> DictionaryValue<T, O> {
    pub fn unwrap(self) -> T::Output<O> {
        match self {
            Self::Expected(e) => e,
            Self::Unexpected(u) => {
                panic!("data layout was not as expected: {:?}", &*u)
            }
        }
    }
}

impl<T: atom_parser::Parsed, O> DictionaryValue<T, O> {
    pub fn unexpected_explicit(val: UnknownExplicitValue<O>) -> Self {
        Self::Unexpected(Box::new(UnknownDicomEntry::Explicit(val)))
    }

    pub fn unexpected_implicit(val: UnknownImplicitValue<O>) -> Self {
        Self::Unexpected(Box::new(UnknownDicomEntry::Implicit(val)))
    }
}

macro_rules! meta_tags {
    (
        $(
            [$tag:pat, $name:ident => $underlying:ty]
        ),*
        $(,)?
    ) => {
        #[derive(Debug)]
        pub enum DicomMetaInfo<O> {
            $(
                $name(DictionaryValue<$underlying, O>),
            )*
        }

        #[cfg(feature = "sync_parsing")]
        impl <O: atom_parser::Offset> DicomEntry<O> {
            pub fn parse<R: atom_parser::Reader<O>, P: atom_parser::Options>(reader: &mut R, opts: &P, ctx: &mut TransferSyntaxCtx) -> Result<Self, atom_parser::ParseError> {
                use atom_parser::Parse;
                let GroupAndElement(group, tag) = GroupAndElement::parse(reader, opts)?;
                Ok(if matches!(group, Group::Metadata) {
                    match tag {
                        $(
                            $tag => Self::Meta(DicomMetaInfo::$name(TagLength::<$underlying>::parse_explicit(reader, opts)?)),
                        )*
                        _ => {
                            Self::Unknown {
                                tag,
                                group,
                                value: UnknownDicomEntry::Explicit(UnknownExplicitValue::parse(reader, opts)?)
                            }
                        }
                    }
                } else {
                    let opts = WithTransferSyntax {
                        ctx,
                        opts,
                    };
                    if ctx.transfer_syntax.is_explicit() {
                        Self::parse_explicit_from_tag(group, tag, reader, &opts)?
                    } else {
                        Self::parse_implicit_from_tag(group, tag, reader, &opts)?
                    }
                })
            }
        }

        #[cfg(feature = "async_parsing")]
        impl <O: atom_parser::Offset + Unpin> DicomEntry<O> {
            pub async fn parse_async<R: atom_parser::AsyncReader<O> + Unpin, P: atom_parser::Options + Unpin>(reader: &mut R, opts: &P, ctx: &mut TransferSyntaxCtx) -> Result<Self, atom_parser::ParseError> {
                use atom_parser::AsyncParse;
                let GroupAndElement(group, tag) = GroupAndElement::parse_async(reader, opts).await?;
                Ok(if matches!(group, Group::Metadata) {
                    match tag {
                        $(
                            $tag => Self::Meta(DicomMetaInfo::$name(TagLength::<$underlying>::parse_explicit_async(reader, opts).await?)),
                        )*
                        _ => {
                            Self::Unknown {
                                tag,
                                group,
                                value: UnknownDicomEntry::Explicit(UnknownExplicitValue::parse_async(reader, opts).await?)
                            }
                        }
                    }
                } else {
                    let opts = WithTransferSyntax {
                        ctx,
                        opts,
                    };

                    if ctx.transfer_syntax.is_explicit() {
                        Self::parse_explicit_from_tag_async(group, tag, reader, &opts).await?
                    } else {
                        Self::parse_implicit_from_tag_async(group, tag, reader, &opts).await?
                    }
                })
            }
        }
    }
}

// part 6 Table 7.1
// these entries are always parsed as explicit little endian
// and provide hints for the rest of the bitstream
meta_tags! {
    [0x0000, FileMetaInformationGroupLength => UnsignedLong],
    [0x0001, FileMetaInformationVersion => MaybeSequenced<OtherByte>],
    [0x0002, MediaStorageSOPClassUID => UniqueIdentifier],
    [0x0003, MediaStorageSOPInstanceUID => UniqueIdentifier],
    [0x0010, TransferSyntaxUID => UniqueIdentifier],
    [0x0012, ImplementationClassUID => UniqueIdentifier],
    [0x0013, ImplementationVersionName => ShortString],
    [0x0016, SourceApplicationEntityTitle => ApplicationEntity],
    [0x0017, SendingApplicationEntityTitle => ApplicationEntity],
    [0x0018, ReceivingApplicationEntityTitle => ApplicationEntity],
    [0x0026, SourcePresentationAddress => UniversalResource],
    [0x0027, SendingPresentationAddress => UniversalResource],
    [0x0028, ReceivingPresentationAddress => UniversalResource],
    [0x0031, RTVMetaInformationVersion => MaybeSequenced<OtherByte>],
    [0x0032, RTVCommunicationSOPClassUID => UniqueIdentifier],
    [0x0033, RTVCommunicationSOPInstanceUID => UniqueIdentifier],
    [0x0035, RTVSourceIdentifier => MaybeSequenced<OtherByte>],
    [0x0036, RTVFlowIdentifier => MaybeSequenced<OtherByte>],
    [0x0037, RTVFlowRTPSamplingRate => UnsignedLong],
    [0x0038, RTVFlowActualFrameDuration => FloatingPoint64],
    [0x0100, PrivateInformationCreatorUID => UniqueIdentifier],
    [0x0102, PrivateInformation => MaybeSequenced<OtherByte>],
}

macro_rules! predefined_tags {
    (
        $(
            $(#[$meta:meta])*
            [($(@<$bind_group:tt>)? $group:pat, $(@<$bind_tag:tt>)? $tag:pat), $name:ident => $underlying:ty]
        ),*
        $(,)?
    ) => {
        #[derive(Debug)]
        pub enum DicomEntry<O> {
            Meta(DicomMetaInfo<O>),
            $(
                $(#[$meta])*
                $name {
                    $(
                        $bind_group: Group,
                    )?
                    $(
                        $bind_tag: u16,
                    )?
                    value: DictionaryValue<$underlying, O>,
                },
            )*
            Unknown{
                group: Group,
                tag: u16,
                value: UnknownDicomEntry<O>
            },
        }

        #[cfg(feature = "sync_parsing")]
        impl <O: atom_parser::Offset> DicomEntry<O> {
            pub fn parse_explicit_from_tag<R: atom_parser::Reader<O>, P: atom_parser::Options>(group: Group, element: u16, reader: &mut R, opts: &P) -> Result<Self, atom_parser::ParseError> {
                Ok(match (group, element) {
                    $(
                        (
                            $($bind_group @ )? $group,
                            $($bind_tag @ )? $tag,
                        ) => {
                            let value = TagLength::<$underlying>::parse_explicit(reader, opts)?;
                            Self::$name {
                                $($bind_group,)?
                                $($bind_tag,)?
                                value,
                            }
                        }
                    )*
                    (group, tag) => {
                        Self::Unknown {
                            group,
                            tag,
                            value: UnknownDicomEntry::Explicit(UnknownExplicitValue::parse(reader, opts)?),
                        }
                    }
                })
            }
        }

        #[cfg(feature = "async_parsing")]
        impl <O: atom_parser::Offset + Unpin> DicomEntry<O> {
            pub async fn parse_explicit_from_tag_async<R: atom_parser::AsyncReader<O> + Unpin, P: atom_parser::Options + Unpin>(group: Group, element: u16, reader: &mut R, opts: &P) -> Result<Self, atom_parser::ParseError> {
                Ok(match (group, element) {
                    $(
                        (
                            $($bind_group @ )? $group,
                            $($bind_tag @ )? $tag,
                        ) => {
                            let value = TagLength::<$underlying>::parse_explicit_async(reader, opts).await?;
                            Self::$name {
                                $($bind_group,)?
                                $($bind_tag,)?
                                value,
                            }
                        }
                    )*
                    (group, tag) => {
                        Self::Unknown {
                            group,
                            tag,
                            value: UnknownDicomEntry::Explicit(UnknownExplicitValue::parse_async(reader, opts).await?),
                        }
                    }
                })
            }
        }

        #[cfg(feature = "sync_parsing")]
        impl <O: atom_parser::Offset> DicomEntry<O> {
            pub fn parse_implicit_from_tag<R: atom_parser::Reader<O>, P: atom_parser::Options>(group: Group, element: u16, reader: &mut R, opts: &P) -> Result<Self, atom_parser::ParseError> {
                use atom_parser::Parse;
                Ok(match (group, element) {
                    $(
                        (
                            $($bind_group @ )? $group,
                            $($bind_tag @ )? $tag,
                        ) => {
                            let value = TagLength::<$underlying>::parse_implicit(reader, opts)?;
                            Self::$name {
                                $($bind_group,)?
                                $($bind_tag,)?
                                value,
                            }
                        }
                    )*
                    (group, tag) => {
                        let len = u32::parse(reader, opts)?;

                        let value = if len == u32::MAX {
                            let extent = crate::sequence::parse_item_sequence_implicit_undefined_len(reader, opts)?;
                            let sequence = ItemSequence::from_extent(extent);
                            UnknownDicomEntry::Implicit(UnknownImplicitValue::Sequence(sequence))
                        } else {
                            UnknownDicomEntry::Implicit(UnknownImplicitValue::Value(<atom_parser::Padded<O, u32, UnknownValue>>::parse_from_len(len, reader, opts)?))
                        };
                        Self::Unknown {
                            group,
                            tag,
                            value,
                        }
                    }
                })
            }
        }

        #[cfg(feature = "async_parsing")]
        impl <O: atom_parser::Offset + Unpin> DicomEntry<O> {
            pub async fn parse_implicit_from_tag_async<R: atom_parser::AsyncReader<O> + Unpin, P: atom_parser::Options + Unpin>(group: Group, element: u16, reader: &mut R, opts: &P) -> Result<Self, atom_parser::ParseError> {
                use atom_parser::AsyncParse;
                Ok(match (group, element) {
                    $(
                        (
                            $($bind_group @ )? $group,
                            $($bind_tag @ )? $tag,
                        ) => {
                            let value = TagLength::<$underlying>::parse_implicit_async(reader, opts).await?;
                            Self::$name {
                                $($bind_group,)?
                                $($bind_tag,)?
                                value,
                            }
                        }
                    )*
                    (group, tag) => {
                        let len = u32::parse_async(reader, opts).await?;

                        let value = if len == u32::MAX {
                            // FIXME: statemachine can maybe avoid this box
                            let extent = Box::pin(crate::sequence::parse_item_sequence_implicit_undefined_len_async(reader, opts)).await?;
                            let sequence = ItemSequence::from_extent(extent);
                            UnknownDicomEntry::Implicit(UnknownImplicitValue::Sequence(sequence))
                        } else {
                            UnknownDicomEntry::Implicit(UnknownImplicitValue::Value(<atom_parser::Padded<O, u32, UnknownValue>>::create_fut_from_len(len, reader, opts).await?))
                        };
                        Self::Unknown {
                            group,
                            tag,
                            value,
                        }
                    }
                })
            }
        }
    }
}

// table 6.1 data element registry
predefined_tags! {
    /// NOTE: RET
    [(Group::IdentifyingInfo, 0x1), LengthToEnd => UnsignedLong],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x5), SpecificCharacterSet => Delimited<CodeString>],
    [(Group::IdentifyingInfo, 0x6), LanguageCodeSequence => ItemSequence],
    /// Multiplicity is 2-n
    [(Group::IdentifyingInfo, 0x8), ImageType => Delimited<CodeString>],
    /// NOTE: RET
    [(Group::IdentifyingInfo, 0x10), RecognitionCode => ShortString],
    [(Group::IdentifyingInfo, 0x12), InstanceCreationDate => Date],
    [(Group::IdentifyingInfo, 0x13), InstanceCreationTime => Time],
    [(Group::IdentifyingInfo, 0x14), InstanceCreatorUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x15), InstanceCoercionDateTime => DateTime],
    [(Group::IdentifyingInfo, 0x16), SOPClassUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x17), AcquisitionUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x18), SOPInstanceUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x19), PyramidUID => UniqueIdentifier],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1a), RelatedGeneralSOPClassUID => Delimited<UniqueIdentifier>],
    [(Group::IdentifyingInfo, 0x1b), OriginalSpecializedSOPClassUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x1c), SyntheticData => CodeString],
    [(Group::IdentifyingInfo, 0x1d), SensitiveContentCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x20), StudyDate => Date],
    [(Group::IdentifyingInfo, 0x21), SeriesDate => Date],
    [(Group::IdentifyingInfo, 0x22), AcquisitionDate => Date],
    [(Group::IdentifyingInfo, 0x23), ContentDate => Date],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x24), OverlayDate => Date],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x25), CurveDate => Date],
    [(Group::IdentifyingInfo, 0x2a), AcquisitionDateTime => DateTime],
    [(Group::IdentifyingInfo, 0x30), StudyTime => Time],
    [(Group::IdentifyingInfo, 0x31), SeriesTime => Time],
    [(Group::IdentifyingInfo, 0x32), AcquisitionTime => Time],
    [(Group::IdentifyingInfo, 0x33), ContentTime => Time],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x34), OverlayTime => Time],
    /// NOTE: RET
    [(Group::IdentifyingInfo, 0x35), CurveTime => Time],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x40), DataSetType => UnsignedShort],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x41), DataSetSubtype => LongString],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x42), NuclearMedicineSeriesType => CodeString],
    [(Group::IdentifyingInfo, 0x50), AccessionNumber => ShortString],
    [(Group::IdentifyingInfo, 0x51), IssuerOfAccessionNumberSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x52), QueryRetrieveLevel => CodeString],
    [(Group::IdentifyingInfo, 0x53), QueryRetrieveView => CodeString],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x54), RetrieveAETitle => Delimited<ApplicationEntity>],
    [(Group::IdentifyingInfo, 0x55), StationAETitle => ApplicationEntity],
    [(Group::IdentifyingInfo, 0x56), InstanceAvailability => CodeString],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x58), FailedSOPInstanceUIDList => Delimited<UniqueIdentifier>],
    [(Group::IdentifyingInfo, 0x60), Modality => CodeString],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x61), ModalitiesInStudy => Delimited<CodeString>],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x62), SOPClassesInStudy => Delimited<UniqueIdentifier>],
    [(Group::IdentifyingInfo, 0x63), AnatomicRegionsInStudyCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x64), ConversionType => CodeString],
    [(Group::IdentifyingInfo, 0x68), PresentationIntentType => CodeString],
    [(Group::IdentifyingInfo, 0x70), Manufacturer => LongString],
    [(Group::IdentifyingInfo, 0x80), InstitutionName => LongString],
    [(Group::IdentifyingInfo, 0x81), InstitutionAddress => ShortText],
    [(Group::IdentifyingInfo, 0x82), InstitutionCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x90), ReferringPhysicianName => PersonName],
    [(Group::IdentifyingInfo, 0x92), ReferringPhysicianAddress => ShortText],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x94), ReferringPhysicianTelephoneNumbers => Delimited<ShortString>],
    [(Group::IdentifyingInfo, 0x96), ReferringPhysicianIdentificationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x9c), ConsultingPhysicianName => Delimited<PersonName>],
    [(Group::IdentifyingInfo, 0x9d), ConsultingPhysicianIdentificationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x100), CodeValue => ShortString],
    /// NOTE: DICOS
    [(Group::IdentifyingInfo, 0x101), ExtendedCodeValue => LongString],
    [(Group::IdentifyingInfo, 0x102), CodingSchemeDesignator => ShortString],
    [(Group::IdentifyingInfo, 0x103), CodingSchemeVersion => ShortString],
    [(Group::IdentifyingInfo, 0x104), CodeMeaning => LongString],
    [(Group::IdentifyingInfo, 0x105), MappingResource => CodeString],
    [(Group::IdentifyingInfo, 0x106), ContextGroupVersion => DateTime],
    [(Group::IdentifyingInfo, 0x107), ContextGroupLocalVersion => DateTime],
    /// NOTE: DICOS
    [(Group::IdentifyingInfo, 0x108), ExtendedCodeMeaning => LongText],
    [(Group::IdentifyingInfo, 0x109), CodingSchemeResourcesSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x10a), CodingSchemeURLType => CodeString],
    [(Group::IdentifyingInfo, 0x10b), ContextGroupExtensionFlag => CodeString],
    [(Group::IdentifyingInfo, 0x10c), CodingSchemeUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x10d), ContextGroupExtensionCreatorUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x10e), CodingSchemeURL => UniversalResource],
    [(Group::IdentifyingInfo, 0x10f), ContextIdentifier => CodeString],
    [(Group::IdentifyingInfo, 0x110), CodingSchemeIdentificationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x112), CodingSchemeRegistry => LongString],
    [(Group::IdentifyingInfo, 0x114), CodingSchemeExternalID => ShortText],
    [(Group::IdentifyingInfo, 0x115), CodingSchemeName => ShortText],
    [(Group::IdentifyingInfo, 0x116), CodingSchemeResponsibleOrganization => ShortText],
    [(Group::IdentifyingInfo, 0x117), ContextUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x118), MappingResourceUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x119), LongCodeValue => UnlimitedCharacters],
    [(Group::IdentifyingInfo, 0x120), URNCodeValue => UniversalResource],
    [(Group::IdentifyingInfo, 0x121), EquivalentCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x122), MappingResourceName => LongString],
    [(Group::IdentifyingInfo, 0x123), ContextGroupIdentificationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x124), MappingResourceIdentificationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x201), TimezoneOffsetFromUTC => ShortString],
    [(Group::IdentifyingInfo, 0x220), ResponsibleGroupCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x221), EquipmentModality => CodeString],
    [(Group::IdentifyingInfo, 0x222), ManufacturerRelatedModelGroup => LongString],
    [(Group::IdentifyingInfo, 0x300), PrivateDataElementCharacteristicsSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x301), PrivateGroupReference => UnsignedShort],
    [(Group::IdentifyingInfo, 0x302), PrivateCreatorReference => LongString],
    [(Group::IdentifyingInfo, 0x303), BlockIdentifyingInformationStatus => CodeString],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x304), NonidentifyingPrivateElements => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x306), IdentifyingPrivateElements => Trailing<UnsignedShort>],
    [(Group::IdentifyingInfo, 0x305), DeidentificationActionSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x307), DeidentificationAction => CodeString],
    [(Group::IdentifyingInfo, 0x308), PrivateDataElement => UnsignedShort],
    /// Multiplicity is 1-3
    [(Group::IdentifyingInfo, 0x309), PrivateDataElementValueMultiplicity => Trailing<UnsignedLong>],
    [(Group::IdentifyingInfo, 0x30a), PrivateDataElementValueRepresentation => CodeString],
    /// Multiplicity is 1-2
    [(Group::IdentifyingInfo, 0x30b), PrivateDataElementNumberOfItems => Trailing<UnsignedLong>],
    [(Group::IdentifyingInfo, 0x30c), PrivateDataElementName => UnlimitedCharacters],
    [(Group::IdentifyingInfo, 0x30d), PrivateDataElementKeyword => UnlimitedCharacters],
    [(Group::IdentifyingInfo, 0x30e), PrivateDataElementDescription => UnlimitedText],
    [(Group::IdentifyingInfo, 0x30f), PrivateDataElementEncoding => UnlimitedText],
    [(Group::IdentifyingInfo, 0x310), PrivateDataElementDefinitionSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x400), ScopeOfInventorySequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x401), InventoryPurpose => LongText],
    [(Group::IdentifyingInfo, 0x402), InventoryInstanceDescription => LongText],
    [(Group::IdentifyingInfo, 0x403), InventoryLevel => CodeString],
    [(Group::IdentifyingInfo, 0x404), ItemInventoryDateTime => DateTime],
    [(Group::IdentifyingInfo, 0x405), RemovedFromOperationalUse => CodeString],
    [(Group::IdentifyingInfo, 0x406), ReasonForRemovalCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x407), StoredInstanceBaseURI => UniversalResource],
    [(Group::IdentifyingInfo, 0x408), FolderAccessURI => UniversalResource],
    [(Group::IdentifyingInfo, 0x409), FileAccessURI => UniversalResource],
    [(Group::IdentifyingInfo, 0x40a), ContainerFileType => CodeString],
    [(Group::IdentifyingInfo, 0x40b), FilenameInContainer => UniversalResource],
    [(Group::IdentifyingInfo, 0x40c), FileOffsetInContainer => UnsignedVeryLong],
    [(Group::IdentifyingInfo, 0x40d), FileLengthInContainer => UnsignedVeryLong],
    [(Group::IdentifyingInfo, 0x40e), StoredInstanceTransferSyntaxUID => UniqueIdentifier],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x40f), ExtendedMatchingMechanisms => Delimited<CodeString>],
    [(Group::IdentifyingInfo, 0x410), RangeMatchingSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x411), ListOfUIDMatchingSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x412), EmptyValueMatchingSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x413), GeneralMatchingSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x414), RequestedStatusInterval => UnsignedShort],
    [(Group::IdentifyingInfo, 0x415), RetainInstances => CodeString],
    [(Group::IdentifyingInfo, 0x416), ExpirationDateTime => DateTime],
    [(Group::IdentifyingInfo, 0x417), TransactionStatus => CodeString],
    [(Group::IdentifyingInfo, 0x418), TransactionStatusComment => LongText],
    [(Group::IdentifyingInfo, 0x419), FileSetAccessSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x41a), FileAccessSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x41b), RecordKey => MaybeSequenced<OtherByte>],
    [(Group::IdentifyingInfo, 0x41c), PriorRecordKey => MaybeSequenced<OtherByte>],
    [(Group::IdentifyingInfo, 0x41d), MetadataSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x41e), UpdatedMetadataSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x41f), StudyUpdateDateTime => DateTime],
    [(Group::IdentifyingInfo, 0x420), InventoryAccessEndPointsSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x421), StudyAccessEndPointsSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x422), IncorporatedInventoryInstanceSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x423), InventoriedStudiesSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x424), InventoriedSeriesSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x425), InventoriedInstancesSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x426), InventoryCompletionStatus => CodeString],
    [(Group::IdentifyingInfo, 0x427), NumberOfStudyRecordsInInstance => UnsignedLong],
    [(Group::IdentifyingInfo, 0x428), TotalNumberOfStudyRecords => UnsignedVeryLong],
    [(Group::IdentifyingInfo, 0x429), MaximumNumberOfRecords => UnsignedVeryLong],
    /// NOTE: RET
    [(Group::IdentifyingInfo, 0x1000), NetworkID => ApplicationEntity],
    [(Group::IdentifyingInfo, 0x1010), StationName => ShortString],
    [(Group::IdentifyingInfo, 0x1030), StudyDescription => LongString],
    [(Group::IdentifyingInfo, 0x1032), ProcedureCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x103e), SeriesDescription => LongString],
    [(Group::IdentifyingInfo, 0x103f), SeriesDescriptionCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1040), InstitutionalDepartmentName => LongString],
    [(Group::IdentifyingInfo, 0x1041), InstitutionalDepartmentTypeCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1048), PhysiciansOfRecord => Delimited<PersonName>],
    [(Group::IdentifyingInfo, 0x1049), PhysiciansOfRecordIdentificationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1050), PerformingPhysicianName => Delimited<PersonName>],
    [(Group::IdentifyingInfo, 0x1052), PerformingPhysicianIdentificationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1060), NameOfPhysiciansReadingStudy => Delimited<PersonName>],
    [(Group::IdentifyingInfo, 0x1062), PhysiciansReadingStudyIdentificationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1070), OperatorsName => Delimited<PersonName>],
    [(Group::IdentifyingInfo, 0x1072), OperatorIdentificationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1080), AdmittingDiagnosesDescription => Delimited<LongString>],
    [(Group::IdentifyingInfo, 0x1084), AdmittingDiagnosesCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1088), PyramidDescription => LongString],
    [(Group::IdentifyingInfo, 0x1090), ManufacturerModelName => LongString],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x1100), ReferencedResultsSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1110), ReferencedStudySequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1111), ReferencedPerformedProcedureStepSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1112), ReferencedInstancesBySOPClassSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1115), ReferencedSeriesSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1120), ReferencedPatientSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1125), ReferencedVisitSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x1130), ReferencedOverlaySequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1134), ReferencedStereometricInstanceSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x113a), ReferencedWaveformSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1140), ReferencedImageSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x1145), ReferencedCurveSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x114a), ReferencedInstanceSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x114b), ReferencedRealWorldValueMappingInstanceSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x114c), ReferencedSegmentationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x114d), ReferencedSurfaceSegmentationSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1150), ReferencedSOPClassUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x1155), ReferencedSOPInstanceUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x1156), DefinitionSourceSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x115a), SOPClassesSupported => Delimited<UniqueIdentifier>],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1160), ReferencedFrameNumber => Delimited<IntegerString>],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x1161), SimpleFrameList => Trailing<UnsignedLong>],
    /// Multiplicity is 3-3n
    [(Group::IdentifyingInfo, 0x1162), CalculatedFrameList => Trailing<UnsignedLong>],
    [(Group::IdentifyingInfo, 0x1163), TimeRange => Repeated<FloatingPoint64, 2>],
    [(Group::IdentifyingInfo, 0x1164), FrameExtractionSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1167), MultiFrameSourceSOPInstanceUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x1190), RetrieveURL => UniversalResource],
    [(Group::IdentifyingInfo, 0x1195), TransactionUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x1196), WarningReason => UnsignedShort],
    [(Group::IdentifyingInfo, 0x1197), FailureReason => UnsignedShort],
    [(Group::IdentifyingInfo, 0x1198), FailedSOPSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1199), ReferencedSOPSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x119a), OtherFailuresSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x119b), FailedStudySequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1200), StudiesContainingOtherReferencedInstancesSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1250), RelatedSeriesSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1301), PrincipalDiagnosisCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1302), PrimaryDiagnosisCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1303), SecondaryDiagnosesCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x1304), HistologicalDiagnosesCodeSequence => ItemSequence],
    /// NOTE: RET (1993)
    [(Group::IdentifyingInfo, 0x2110), LossyImageCompressionRetired => CodeString],
    [(Group::IdentifyingInfo, 0x2111), DerivationDescription => ShortText],
    [(Group::IdentifyingInfo, 0x2112), SourceImageSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x2120), StageName => ShortString],
    [(Group::IdentifyingInfo, 0x2122), StageNumber => IntegerString],
    [(Group::IdentifyingInfo, 0x2124), NumberOfStages => IntegerString],
    [(Group::IdentifyingInfo, 0x2127), ViewName => ShortString],
    [(Group::IdentifyingInfo, 0x2128), ViewNumber => IntegerString],
    [(Group::IdentifyingInfo, 0x2129), NumberOfEventTimers => IntegerString],
    [(Group::IdentifyingInfo, 0x212a), NumberOfViewsInStage => IntegerString],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x2130), EventElapsedTimes => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x2132), EventTimerNames => Delimited<LongString>],
    [(Group::IdentifyingInfo, 0x2133), EventTimerSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x2134), EventTimeOffset => FloatingPoint64],
    [(Group::IdentifyingInfo, 0x2135), EventCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x2142), StartTrim => IntegerString],
    [(Group::IdentifyingInfo, 0x2143), StopTrim => IntegerString],
    [(Group::IdentifyingInfo, 0x2144), RecommendedDisplayFrameRate => IntegerString],
    /// NOTE: RET (1993)
    [(Group::IdentifyingInfo, 0x2200), TransducerPosition => CodeString],
    /// NOTE: RET (1993)
    [(Group::IdentifyingInfo, 0x2204), TransducerOrientation => CodeString],
    /// NOTE: RET (1993)
    [(Group::IdentifyingInfo, 0x2208), AnatomicStructure => CodeString],
    [(Group::IdentifyingInfo, 0x2218), AnatomicRegionSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x2220), AnatomicRegionModifierSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x2228), PrimaryAnatomicStructureSequence => ItemSequence],
    /// NOTE: RET (2017c)
    [(Group::IdentifyingInfo, 0x2229), AnatomicStructureSpaceOrRegionSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x2230), PrimaryAnatomicStructureModifierSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x2240), TransducerPositionSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x2242), TransducerPositionModifierSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x2244), TransducerOrientationSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::IdentifyingInfo, 0x2246), TransducerOrientationModifierSequence => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x2251), AnatomicStructureSpaceOrRegionCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x2253), AnatomicPortalOfEntranceCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x2255), AnatomicApproachDirectionCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x2256), AnatomicPerspectiveDescriptionTrial => ShortText],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x2257), AnatomicPerspectiveCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x2258), AnatomicLocationOfExaminingInstrumentDescriptionTrial => ShortText],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x2259), AnatomicLocationOfExaminingInstrumentCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x225a), AnatomicStructureSpaceOrRegionModifierCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::IdentifyingInfo, 0x225c), OnAxisBackgroundAnatomicStructureCodeSequenceTrial => ItemSequence],
    [(Group::IdentifyingInfo, 0x3001), AlternateRepresentationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x3002), AvailableTransferSyntaxUID => Delimited<UniqueIdentifier>],
    /// Multiplicity is 1-n
    [(Group::IdentifyingInfo, 0x3010), IrradiationEventUID => Delimited<UniqueIdentifier>],
    [(Group::IdentifyingInfo, 0x3011), SourceIrradiationEventSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x3012), RadiopharmaceuticalAdministrationEventUID => UniqueIdentifier],
    /// NOTE: RET
    [(Group::IdentifyingInfo, 0x4000), IdentifyingComments => LongText],
    /// Multiplicity is 4-5
    [(Group::IdentifyingInfo, 0x9007), FrameType => Delimited<CodeString>],
    [(Group::IdentifyingInfo, 0x9092), ReferencedImageEvidenceSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9121), ReferencedRawDataSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9123), CreatorVersionUID => UniqueIdentifier],
    [(Group::IdentifyingInfo, 0x9124), DerivationImageSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9154), SourceImageEvidenceSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9205), PixelPresentation => CodeString],
    [(Group::IdentifyingInfo, 0x9206), VolumetricProperties => CodeString],
    [(Group::IdentifyingInfo, 0x9207), VolumeBasedCalculationTechnique => CodeString],
    [(Group::IdentifyingInfo, 0x9208), ComplexImageComponent => CodeString],
    [(Group::IdentifyingInfo, 0x9209), AcquisitionContrast => CodeString],
    [(Group::IdentifyingInfo, 0x9215), DerivationCodeSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9237), ReferencedPresentationStateSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9410), ReferencedOtherPlaneSequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9458), FrameDisplaySequence => ItemSequence],
    [(Group::IdentifyingInfo, 0x9459), RecommendedDisplayFrameRateInFloat => FloatingPoint32],
    [(Group::IdentifyingInfo, 0x9460), SkipFrameRangeFlag => CodeString],
    [(Group::Unknown(0x10), 0x10), PatientName => PersonName],
    [(Group::Unknown(0x10), 0x11), PersonNamesToUseSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x12), NameToUse => LongText],
    [(Group::Unknown(0x10), 0x13), NameToUseComment => UnlimitedText],
    [(Group::Unknown(0x10), 0x14), ThirdPersonPronounsSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x15), PronounCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x16), PronounComment => UnlimitedText],
    [(Group::Unknown(0x10), 0x20), PatientID => LongString],
    [(Group::Unknown(0x10), 0x21), IssuerOfPatientID => LongString],
    [(Group::Unknown(0x10), 0x22), TypeOfPatientID => CodeString],
    [(Group::Unknown(0x10), 0x24), IssuerOfPatientIDQualifiersSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x26), SourcePatientGroupIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x27), GroupOfPatientsIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x28), SubjectRelativePositionInImage => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x10), 0x30), PatientBirthDate => Date],
    [(Group::Unknown(0x10), 0x32), PatientBirthTime => Time],
    [(Group::Unknown(0x10), 0x33), PatientBirthDateInAlternativeCalendar => LongString],
    [(Group::Unknown(0x10), 0x34), PatientDeathDateInAlternativeCalendar => LongString],
    [(Group::Unknown(0x10), 0x35), PatientAlternativeCalendar => CodeString],
    [(Group::Unknown(0x10), 0x40), PatientSex => CodeString],
    [(Group::Unknown(0x10), 0x41), GenderIdentitySequence => ItemSequence],
    [(Group::Unknown(0x10), 0x42), SexParametersForClinicalUseCategoryComment => UnlimitedText],
    [(Group::Unknown(0x10), 0x43), SexParametersForClinicalUseCategorySequence => ItemSequence],
    [(Group::Unknown(0x10), 0x44), GenderIdentityCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x45), GenderIdentityComment => UnlimitedText],
    [(Group::Unknown(0x10), 0x46), SexParametersForClinicalUseCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x47), SexParametersForClinicalUseCategoryReference => UniversalResource],
    [(Group::Unknown(0x10), 0x50), PatientInsurancePlanCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x101), PatientPrimaryLanguageCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x102), PatientPrimaryLanguageModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x200), QualityControlSubject => CodeString],
    [(Group::Unknown(0x10), 0x201), QualityControlSubjectTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x212), StrainDescription => UnlimitedCharacters],
    [(Group::Unknown(0x10), 0x213), StrainNomenclature => LongString],
    [(Group::Unknown(0x10), 0x214), StrainStockNumber => LongString],
    [(Group::Unknown(0x10), 0x215), StrainSourceRegistryCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x216), StrainStockSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x217), StrainSource => LongString],
    [(Group::Unknown(0x10), 0x218), StrainAdditionalInformation => UnlimitedText],
    [(Group::Unknown(0x10), 0x219), StrainCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x221), GeneticModificationsSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x222), GeneticModificationsDescription => UnlimitedCharacters],
    [(Group::Unknown(0x10), 0x223), GeneticModificationsNomenclature => LongString],
    [(Group::Unknown(0x10), 0x229), GeneticModificationsCodeSequence => ItemSequence],
    /// NOTE: RET (2017a)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x10), 0x1000), OtherPatientIDs => Delimited<LongString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x10), 0x1001), OtherPatientNames => Delimited<PersonName>],
    [(Group::Unknown(0x10), 0x1002), OtherPatientIDsSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x1005), PatientBirthName => PersonName],
    [(Group::Unknown(0x10), 0x1010), PatientAge => AgeString],
    [(Group::Unknown(0x10), 0x1020), PatientSize => DecimalString],
    [(Group::Unknown(0x10), 0x1021), PatientSizeCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x1022), PatientBodyMassIndex => DecimalString],
    [(Group::Unknown(0x10), 0x1023), MeasuredAPDimension => DecimalString],
    [(Group::Unknown(0x10), 0x1024), MeasuredLateralDimension => DecimalString],
    [(Group::Unknown(0x10), 0x1030), PatientWeight => DecimalString],
    [(Group::Unknown(0x10), 0x1040), PatientAddress => LongString],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x10), 0x1050), InsurancePlanIdentification => Delimited<LongString>],
    [(Group::Unknown(0x10), 0x1060), PatientMotherBirthName => PersonName],
    [(Group::Unknown(0x10), 0x1080), MilitaryRank => LongString],
    [(Group::Unknown(0x10), 0x1081), BranchOfService => LongString],
    /// NOTE: RET (2017a)
    [(Group::Unknown(0x10), 0x1090), MedicalRecordLocator => LongString],
    [(Group::Unknown(0x10), 0x1100), ReferencedPatientPhotoSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x10), 0x2000), MedicalAlerts => Delimited<LongString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x10), 0x2110), Allergies => Delimited<LongString>],
    [(Group::Unknown(0x10), 0x2150), CountryOfResidence => LongString],
    [(Group::Unknown(0x10), 0x2152), RegionOfResidence => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x10), 0x2154), PatientTelephoneNumbers => Delimited<ShortString>],
    [(Group::Unknown(0x10), 0x2155), PatientTelecomInformation => LongText],
    /// NOTE: RET (2025a)
    [(Group::Unknown(0x10), 0x2160), EthnicGroup => ShortString],
    [(Group::Unknown(0x10), 0x2161), EthnicGroupCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x10), 0x2162), EthnicGroups => Delimited<UnlimitedCharacters>],
    [(Group::Unknown(0x10), 0x2180), Occupation => ShortString],
    [(Group::Unknown(0x10), 0x21a0), SmokingStatus => CodeString],
    [(Group::Unknown(0x10), 0x21b0), AdditionalPatientHistory => LongText],
    [(Group::Unknown(0x10), 0x21c0), PregnancyStatus => UnsignedShort],
    [(Group::Unknown(0x10), 0x21d0), LastMenstrualDate => Date],
    [(Group::Unknown(0x10), 0x21f0), PatientReligiousPreference => LongString],
    [(Group::Unknown(0x10), 0x2201), PatientSpeciesDescription => LongString],
    [(Group::Unknown(0x10), 0x2202), PatientSpeciesCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x2203), PatientSexNeutered => CodeString],
    [(Group::Unknown(0x10), 0x2210), AnatomicalOrientationType => CodeString],
    [(Group::Unknown(0x10), 0x2292), PatientBreedDescription => LongString],
    [(Group::Unknown(0x10), 0x2293), PatientBreedCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x2294), BreedRegistrationSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x2295), BreedRegistrationNumber => LongString],
    [(Group::Unknown(0x10), 0x2296), BreedRegistryCodeSequence => ItemSequence],
    [(Group::Unknown(0x10), 0x2297), ResponsiblePerson => PersonName],
    [(Group::Unknown(0x10), 0x2298), ResponsiblePersonRole => CodeString],
    [(Group::Unknown(0x10), 0x2299), ResponsibleOrganization => LongString],
    [(Group::Unknown(0x10), 0x4000), PatientComments => LongText],
    [(Group::Unknown(0x10), 0x9431), ExaminedBodyThickness => FloatingPoint32],
    [(Group::Unknown(0x12), 0x10), ClinicalTrialSponsorName => LongString],
    [(Group::Unknown(0x12), 0x20), ClinicalTrialProtocolID => LongString],
    [(Group::Unknown(0x12), 0x21), ClinicalTrialProtocolName => LongString],
    [(Group::Unknown(0x12), 0x22), IssuerOfClinicalTrialProtocolID => LongString],
    [(Group::Unknown(0x12), 0x23), OtherClinicalTrialProtocolIDsSequence => ItemSequence],
    [(Group::Unknown(0x12), 0x30), ClinicalTrialSiteID => LongString],
    [(Group::Unknown(0x12), 0x31), ClinicalTrialSiteName => LongString],
    [(Group::Unknown(0x12), 0x32), IssuerOfClinicalTrialSiteID => LongString],
    [(Group::Unknown(0x12), 0x40), ClinicalTrialSubjectID => LongString],
    [(Group::Unknown(0x12), 0x41), IssuerOfClinicalTrialSubjectID => LongString],
    [(Group::Unknown(0x12), 0x42), ClinicalTrialSubjectReadingID => LongString],
    [(Group::Unknown(0x12), 0x43), IssuerOfClinicalTrialSubjectReadingID => LongString],
    [(Group::Unknown(0x12), 0x50), ClinicalTrialTimePointID => LongString],
    [(Group::Unknown(0x12), 0x51), ClinicalTrialTimePointDescription => ShortText],
    [(Group::Unknown(0x12), 0x52), LongitudinalTemporalOffsetFromEvent => FloatingPoint64],
    [(Group::Unknown(0x12), 0x53), LongitudinalTemporalEventType => CodeString],
    [(Group::Unknown(0x12), 0x54), ClinicalTrialTimePointTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x12), 0x55), IssuerOfClinicalTrialTimePointID => LongString],
    [(Group::Unknown(0x12), 0x60), ClinicalTrialCoordinatingCenterName => LongString],
    [(Group::Unknown(0x12), 0x62), PatientIdentityRemoved => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x12), 0x63), DeidentificationMethod => Delimited<LongString>],
    [(Group::Unknown(0x12), 0x64), DeidentificationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x12), 0x71), ClinicalTrialSeriesID => LongString],
    [(Group::Unknown(0x12), 0x72), ClinicalTrialSeriesDescription => LongString],
    [(Group::Unknown(0x12), 0x73), IssuerOfClinicalTrialSeriesID => LongString],
    [(Group::Unknown(0x12), 0x81), ClinicalTrialProtocolEthicsCommitteeName => LongString],
    [(Group::Unknown(0x12), 0x82), ClinicalTrialProtocolEthicsCommitteeApprovalNumber => LongString],
    [(Group::Unknown(0x12), 0x83), ConsentForClinicalTrialUseSequence => ItemSequence],
    [(Group::Unknown(0x12), 0x84), DistributionType => CodeString],
    [(Group::Unknown(0x12), 0x85), ConsentForDistributionFlag => CodeString],
    [(Group::Unknown(0x12), 0x86), EthicsCommitteeApprovalEffectivenessStartDate => Date],
    [(Group::Unknown(0x12), 0x87), EthicsCommitteeApprovalEffectivenessEndDate => Date],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x14), 0x23), CADFileFormat => ShortText],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x14), 0x24), ComponentReferenceSystem => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x25), ComponentManufacturingProcedure => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x28), ComponentManufacturer => ShortText],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x30), MaterialThickness => Delimited<DecimalString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x32), MaterialPipeDiameter => Delimited<DecimalString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x34), MaterialIsolationDiameter => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x42), MaterialGrade => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x44), MaterialPropertiesDescription => ShortText],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x14), 0x45), MaterialPropertiesFileFormatRetired => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x46), MaterialNotes => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x50), ComponentShape => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x52), CurvatureType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x54), OuterDiameter => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x56), InnerDiameter => DecimalString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x100), ComponentWelderIDs => Delimited<LongString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x101), SecondaryApprovalStatus => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x102), SecondaryReviewDate => Date],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x103), SecondaryReviewTime => Time],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x104), SecondaryReviewerName => PersonName],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x105), RepairID => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x106), MultipleComponentApprovalSequence => ItemSequence],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x107), OtherApprovalStatus => Delimited<CodeString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x108), OtherSecondaryApprovalStatus => Delimited<CodeString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x200), DataElementLabelSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x201), DataElementLabelItemSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x202), DataElement => AttributeTag],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x203), DataElementName => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x204), DataElementDescription => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x205), DataElementConditionality => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x206), DataElementMinimumCharacters => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x207), DataElementMaximumCharacters => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x1010), ActualEnvironmentalConditions => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x1020), ExpiryDate => Date],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x1040), EnvironmentalConditions => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2002), EvaluatorSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2004), EvaluatorNumber => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2006), EvaluatorName => PersonName],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2008), EvaluationAttempt => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2012), IndicationSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2014), IndicationNumber => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2016), IndicationLabel => ShortString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2018), IndicationDescription => ShortText],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x201a), IndicationType => Delimited<CodeString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x201c), IndicationDisposition => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x201e), IndicationROISequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2030), IndicationPhysicalPropertySequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2032), PropertyLabel => ShortString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2202), CoordinateSystemNumberOfAxes => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2204), CoordinateSystemAxesSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2206), CoordinateSystemAxisDescription => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2208), CoordinateSystemDataSetMapping => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x220a), CoordinateSystemAxisNumber => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x220c), CoordinateSystemAxisType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x220e), CoordinateSystemAxisUnits => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2210), CoordinateSystemAxisValues => MaybeSequenced<OtherByte>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2220), CoordinateSystemTransformSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2222), TransformDescription => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2224), TransformNumberOfAxes => IntegerString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x2226), TransformOrderOfAxes => Delimited<IntegerString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x2228), TransformedAxisUnits => CodeString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x222a), CoordinateSystemTransformRotationAndScaleMatrix => Delimited<DecimalString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x222c), CoordinateSystemTransformTranslationMatrix => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3011), InternalDetectorFrameTime => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3012), NumberOfFramesIntegrated => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3020), DetectorTemperatureSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3022), SensorName => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3024), HorizontalOffsetOfSensor => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3026), VerticalOffsetOfSensor => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3028), SensorTemperature => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3040), DarkCurrentSequence => ItemSequence],
    /// NOTE: DICONDE
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(Group::Unknown(0x14), 0x3050), DarkCurrentCounts => MaybeSequenced<UnknownValue>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3060), GainCorrectionReferenceSequence => ItemSequence],
    /// NOTE: DICONDE
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(Group::Unknown(0x14), 0x3070), AirCounts => MaybeSequenced<UnknownValue>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3071), KVUsedInGainCalibration => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3072), MAUsedInGainCalibration => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3073), NumberOfFramesUsedForIntegration => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3074), FilterMaterialUsedInGainCalibration => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3075), FilterThicknessUsedInGainCalibration => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3076), DateOfGainCalibration => Date],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3077), TimeOfGainCalibration => Time],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3080), BadPixelImage => MaybeSequenced<OtherByte>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3099), CalibrationNotes => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3100), LinearityCorrectionTechnique => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x3101), BeamHardeningCorrectionTechnique => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4002), PulserEquipmentSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4004), PulserType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4006), PulserNotes => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4008), ReceiverEquipmentSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x400a), AmplifierType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x400c), ReceiverNotes => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x400e), PreAmplifierEquipmentSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x400f), PreAmplifierNotes => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4010), TransmitTransducerSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4011), ReceiveTransducerSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4012), NumberOfElements => UnsignedShort],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4013), ElementShape => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4014), ElementDimensionA => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4015), ElementDimensionB => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4016), ElementPitchA => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4017), MeasuredBeamDimensionA => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4018), MeasuredBeamDimensionB => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4019), LocationOfMeasuredBeamDiameter => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x401a), NominalFrequency => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x401b), MeasuredCenterFrequency => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x401c), MeasuredBandwidth => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x401d), ElementPitchB => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4020), PulserSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4022), PulseWidth => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4024), ExcitationFrequency => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4026), ModulationType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4028), Damping => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4030), ReceiverSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4031), AcquiredSoundpathLength => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4032), AcquisitionCompressionType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4033), AcquisitionSampleSize => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4034), RectifierSmoothing => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4035), DACSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4036), DACType => CodeString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x4038), DACGainPoints => Delimited<DecimalString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x403a), DACTimePoints => Delimited<DecimalString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x403c), DACAmplitude => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4040), PreAmplifierSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4050), TransmitTransducerSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4051), ReceiveTransducerSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4052), IncidentAngle => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4054), CouplingTechnique => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4056), CouplingMedium => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4057), CouplingVelocity => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4058), ProbeCenterLocationX => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4059), ProbeCenterLocationZ => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x405a), SoundPathLength => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x405c), DelayLawIdentifier => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4060), GateSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4062), GateThreshold => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4064), VelocityOfSound => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4070), CalibrationSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4072), CalibrationProcedure => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4074), ProcedureVersion => ShortString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4076), ProcedureCreationDate => Date],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4078), ProcedureExpirationDate => Date],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x407a), ProcedureLastModifiedDate => Date],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x407c), CalibrationTime => Delimited<Time>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x407e), CalibrationDate => Delimited<Date>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4080), ProbeDriveEquipmentSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4081), DriveType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4082), ProbeDriveNotes => LongText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4083), DriveProbeSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4084), ProbeInductance => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4085), ProbeResistance => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4086), ReceiveProbeSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4087), ProbeDriveSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4088), BridgeResistors => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4089), ProbeOrientationAngle => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x408b), UserSelectedGainY => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x408c), UserSelectedPhase => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x408d), UserSelectedOffsetX => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x408e), UserSelectedOffsetY => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4091), ChannelSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4092), ChannelThreshold => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x409a), ScannerSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x409b), ScanProcedure => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x409c), TranslationRateX => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x409d), TranslationRateY => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x409f), ChannelOverlap => DecimalString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x40a0), ImageQualityIndicatorType => Delimited<LongString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x40a1), ImageQualityIndicatorMaterial => Delimited<LongString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x40a2), ImageQualityIndicatorSize => Delimited<LongString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4101), WaveDimensionsDefinitionSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4102), WaveDimensionNumber => UnsignedShort],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4103), WaveDimensionDescription => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4104), WaveDimensionUnit => UnsignedShort],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4105), WaveDimensionValueType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4106), WaveDimensionValuesSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4107), ReferencedWaveDimension => UnsignedShort],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4108), IntegerNumericValue => SignedLong],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x4109), ByteNumericValue => MaybeSequenced<OtherByte>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x410a), ShortNumericValue => OtherWord],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x410b), SinglePrecisionFloatingPointNumericValue => OtherFloat],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x410c), DoublePrecisionFloatingPointNumericValue => OtherDouble],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5002), LINACEnergy => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5004), LINACOutput => IntegerString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5100), ActiveAperture => UnsignedShort],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5101), TotalAperture => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5102), ApertureElevation => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5103), MainLobeAngle => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5104), MainRoofAngle => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5105), ConnectorType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5106), WedgeModelNumber => ShortString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5107), WedgeAngleFloat => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5108), WedgeRoofAngle => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5109), WedgeElement1Position => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x510a), WedgeMaterialVelocity => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x510b), WedgeMaterial => ShortString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x510c), WedgeOffsetZ => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x510d), WedgeOriginOffsetX => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x510e), WedgeTimeDelay => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x510f), WedgeName => ShortString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5110), WedgeManufacturerName => ShortString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5111), WedgeDescription => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5112), NominalBeamAngle => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5113), WedgeOffsetX => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5114), WedgeOffsetY => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5115), WedgeTotalLength => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5116), WedgeInContactLength => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5117), WedgeFrontGap => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5118), WedgeTotalHeight => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x5119), WedgeFrontHeight => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x511a), WedgeRearHeight => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x511b), WedgeTotalWidth => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x511c), WedgeInContactWidth => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x511d), WedgeChamferHeight => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x511e), WedgeCurve => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x511f), RadiusAlongWedge => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6001), ThermalCameraSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6002), AcquisitionFrameRate => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6003), IntegrationTime => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6004), NumberOfCalibrationFrames => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6005), NumberOfRowsInFullAcquisitionImage => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6006), NumberOfColumnsInFullAcquisitionImage => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6007), ThermalSourceSettingsSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6008), SourceHorizontalPitch => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6009), SourceVerticalPitch => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x600a), SourceHorizontalScanSpeed => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x600b), ThermalSourceModulationFrequency => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x600c), InductionSourceSettingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x600d), CoilFrequency => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x600e), CurrentAmplitudeAcrossCoil => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x600f), FlashSourceSettingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6010), FlashDuration => DecimalString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x6011), FlashFrameNumber => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6012), LaserSourceSettingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6013), HorizontalLaserSpotDimension => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6014), VerticalLaserSpotDimension => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6015), LaserWavelength => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6016), LaserPower => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6017), ForcedGasSettingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6018), VibrationSourceSettingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6019), VibrationExcitationFrequency => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x601a), VibrationExcitationVoltage => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x601b), ThermographyDataCaptureMethod => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x601c), ThermalTechnique => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x601d), ThermalCameraCoreSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x601e), DetectorWavelengthRange => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x601f), ThermalCameraCalibrationType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6020), AcquisitionImageCounter => UnsignedVeryLong],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6021), FrontPanelTemperature => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6022), AirGapTemperature => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6023), VerticalPixelSize => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6024), HorizontalPixelSize => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6025), DataStreamingProtocol => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6026), LensSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6027), FieldOfView => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6028), LensFilterManufacturer => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6029), CutoffFilterType => CodeString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x602a), LensFilterCutOffWavelength => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x602b), ThermalSourceSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x602c), ThermalSourceMotionState => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x602d), ThermalSourceMotionType => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x602e), InductionHeatingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x602f), CoilConfigurationID => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6030), NumberOfTurnsInCoil => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6031), ShapeOfIndividualTurn => CodeString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x6032), SizeOfIndividualTurn => Delimited<DecimalString>],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x6033), DistanceBetweenTurns => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6034), FlashHeatingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6035), NumberOfLamps => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6036), FlashSynchronizationProtocol => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6037), FlashModificationStatus => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6038), LaserHeatingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6039), LaserManufacturer => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x603a), LaserModelNumber => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x603b), LaserTypeDescription => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x603c), ForcedGasHeatingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x603d), GasUsedForHeatingCoolingPart => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x603e), VibrationSonicHeatingSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x603f), ProbeManufacturer => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6040), ProbeModelNumber => LongString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6041), ApertureSize => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6042), ProbeResonantFrequency => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6043), HeatSourceDescription => UnlimitedText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6044), SurfacePreparationWithOpticalCoating => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6045), OpticalCoatingType => ShortText],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6046), ThermalConductivityOfExposedSurface => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6047), MaterialDensity => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6048), SpecificHeatOfInspectionSurface => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6049), EmissivityOfInspectionSurface => DecimalString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x604a), ElectromagneticClassificationOfInspectionSurface => Delimited<CodeString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x604c), MovingWindowSize => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x604d), MovingWindowType => CodeString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x604e), MovingWindowWeights => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x604f), MovingWindowPitch => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6050), MovingWindowPaddingScheme => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6051), MovingWindowPaddingLength => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6052), SpatialFilteringParametersSequence => ItemSequence],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6053), SpatialFilteringScheme => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6056), HorizontalMovingWindowSize => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6057), VerticalMovingWindowSize => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6059), PolynomialFittingSequence => ItemSequence],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x605a), FittingDataType => Delimited<CodeString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x605b), OperationOnTimeAxisBeforeFitting => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x605c), OperationOnPixelIntensityBeforeFitting => CodeString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x605d), OrderOfPolynomial => DecimalString],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x605e), IndependentVariableForPolynomialFit => CodeString],
    /// NOTE: DICONDE
    /// Multiplicity is 1-n
    [(Group::Unknown(0x14), 0x605f), PolynomialCoefficients => Delimited<DecimalString>],
    /// NOTE: DICONDE
    [(Group::Unknown(0x14), 0x6060), ThermographyPixelDataUnit => CodeString],
    [(Group::Unknown(0x16), 0x1), WhitePoint => DecimalString],
    [(Group::Unknown(0x16), 0x2), PrimaryChromaticities => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x3), BatteryLevel => UnlimitedText],
    [(Group::Unknown(0x16), 0x4), ExposureTimeInSeconds => DecimalString],
    [(Group::Unknown(0x16), 0x5), FNumber => DecimalString],
    [(Group::Unknown(0x16), 0x6), OECFRows => IntegerString],
    [(Group::Unknown(0x16), 0x7), OECFColumns => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x16), 0x8), OECFColumnNames => Delimited<UnlimitedCharacters>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x16), 0x9), OECFValues => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0xa), SpatialFrequencyResponseRows => IntegerString],
    [(Group::Unknown(0x16), 0xb), SpatialFrequencyResponseColumns => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x16), 0xc), SpatialFrequencyResponseColumnNames => Delimited<UnlimitedCharacters>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x16), 0xd), SpatialFrequencyResponseValues => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0xe), ColorFilterArrayPatternRows => IntegerString],
    [(Group::Unknown(0x16), 0xf), ColorFilterArrayPatternColumns => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x16), 0x10), ColorFilterArrayPatternValues => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x11), FlashFiringStatus => UnsignedShort],
    [(Group::Unknown(0x16), 0x12), FlashReturnStatus => UnsignedShort],
    [(Group::Unknown(0x16), 0x13), FlashMode => UnsignedShort],
    [(Group::Unknown(0x16), 0x14), FlashFunctionPresent => UnsignedShort],
    [(Group::Unknown(0x16), 0x15), FlashRedEyeMode => UnsignedShort],
    [(Group::Unknown(0x16), 0x16), ExposureProgram => UnsignedShort],
    [(Group::Unknown(0x16), 0x17), SpectralSensitivity => UnlimitedText],
    [(Group::Unknown(0x16), 0x18), PhotographicSensitivity => IntegerString],
    [(Group::Unknown(0x16), 0x19), SelfTimerMode => IntegerString],
    [(Group::Unknown(0x16), 0x1a), SensitivityType => UnsignedShort],
    [(Group::Unknown(0x16), 0x1b), StandardOutputSensitivity => IntegerString],
    [(Group::Unknown(0x16), 0x1c), RecommendedExposureIndex => IntegerString],
    [(Group::Unknown(0x16), 0x1d), ISOSpeed => IntegerString],
    [(Group::Unknown(0x16), 0x1e), ISOSpeedLatitudeyyy => IntegerString],
    [(Group::Unknown(0x16), 0x1f), ISOSpeedLatitudezzz => IntegerString],
    [(Group::Unknown(0x16), 0x20), EXIFVersion => UnlimitedText],
    [(Group::Unknown(0x16), 0x21), ShutterSpeedValue => DecimalString],
    [(Group::Unknown(0x16), 0x22), ApertureValue => DecimalString],
    [(Group::Unknown(0x16), 0x23), BrightnessValue => DecimalString],
    [(Group::Unknown(0x16), 0x24), ExposureBiasValue => DecimalString],
    [(Group::Unknown(0x16), 0x25), MaxApertureValue => DecimalString],
    [(Group::Unknown(0x16), 0x26), SubjectDistance => DecimalString],
    [(Group::Unknown(0x16), 0x27), MeteringMode => UnsignedShort],
    [(Group::Unknown(0x16), 0x28), LightSource => UnsignedShort],
    [(Group::Unknown(0x16), 0x29), FocalLength => DecimalString],
    /// Multiplicity is 2-4
    [(Group::Unknown(0x16), 0x2a), SubjectArea => Delimited<IntegerString>],
    [(Group::Unknown(0x16), 0x2b), MakerNote => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x16), 0x30), Temperature => DecimalString],
    [(Group::Unknown(0x16), 0x31), Humidity => DecimalString],
    [(Group::Unknown(0x16), 0x32), Pressure => DecimalString],
    [(Group::Unknown(0x16), 0x33), WaterDepth => DecimalString],
    [(Group::Unknown(0x16), 0x34), Acceleration => DecimalString],
    [(Group::Unknown(0x16), 0x35), CameraElevationAngle => DecimalString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x16), 0x36), FlashEnergy => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x37), SubjectLocation => Delimited<IntegerString>],
    [(Group::Unknown(0x16), 0x38), PhotographicExposureIndex => DecimalString],
    [(Group::Unknown(0x16), 0x39), SensingMethod => UnsignedShort],
    [(Group::Unknown(0x16), 0x3a), FileSource => UnsignedShort],
    [(Group::Unknown(0x16), 0x3b), SceneType => UnsignedShort],
    [(Group::Unknown(0x16), 0x41), CustomRendered => UnsignedShort],
    [(Group::Unknown(0x16), 0x42), ExposureMode => UnsignedShort],
    [(Group::Unknown(0x16), 0x43), WhiteBalance => UnsignedShort],
    [(Group::Unknown(0x16), 0x44), DigitalZoomRatio => DecimalString],
    [(Group::Unknown(0x16), 0x45), FocalLengthIn35mmFilm => IntegerString],
    [(Group::Unknown(0x16), 0x46), SceneCaptureType => UnsignedShort],
    [(Group::Unknown(0x16), 0x47), GainControl => UnsignedShort],
    [(Group::Unknown(0x16), 0x48), Contrast => UnsignedShort],
    [(Group::Unknown(0x16), 0x49), Saturation => UnsignedShort],
    [(Group::Unknown(0x16), 0x4a), Sharpness => UnsignedShort],
    [(Group::Unknown(0x16), 0x4b), DeviceSettingDescription => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x16), 0x4c), SubjectDistanceRange => UnsignedShort],
    [(Group::Unknown(0x16), 0x4d), CameraOwnerName => UnlimitedText],
    [(Group::Unknown(0x16), 0x4e), LensSpecification => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x4f), LensMake => UnlimitedText],
    [(Group::Unknown(0x16), 0x50), LensModel => UnlimitedText],
    [(Group::Unknown(0x16), 0x51), LensSerialNumber => UnlimitedText],
    [(Group::Unknown(0x16), 0x61), InteroperabilityIndex => CodeString],
    [(Group::Unknown(0x16), 0x62), InteroperabilityVersion => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x16), 0x70), GPSVersionID => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x16), 0x71), GPSLatitudeRef => CodeString],
    [(Group::Unknown(0x16), 0x72), GPSLatitude => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x73), GPSLongitudeRef => CodeString],
    [(Group::Unknown(0x16), 0x74), GPSLongitude => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x75), GPSAltitudeRef => UnsignedShort],
    [(Group::Unknown(0x16), 0x76), GPSAltitude => DecimalString],
    [(Group::Unknown(0x16), 0x77), GPSTimeStamp => DateTime],
    [(Group::Unknown(0x16), 0x78), GPSSatellites => UnlimitedText],
    [(Group::Unknown(0x16), 0x79), GPSStatus => CodeString],
    [(Group::Unknown(0x16), 0x7a), GPSMeasureMode => CodeString],
    [(Group::Unknown(0x16), 0x7b), GPSDOP => DecimalString],
    [(Group::Unknown(0x16), 0x7c), GPSSpeedRef => CodeString],
    [(Group::Unknown(0x16), 0x7d), GPSSpeed => DecimalString],
    [(Group::Unknown(0x16), 0x7e), GPSTrackRef => CodeString],
    [(Group::Unknown(0x16), 0x7f), GPSTrack => DecimalString],
    [(Group::Unknown(0x16), 0x80), GPSImgDirectionRef => CodeString],
    [(Group::Unknown(0x16), 0x81), GPSImgDirection => DecimalString],
    [(Group::Unknown(0x16), 0x82), GPSMapDatum => UnlimitedText],
    [(Group::Unknown(0x16), 0x83), GPSDestLatitudeRef => CodeString],
    [(Group::Unknown(0x16), 0x84), GPSDestLatitude => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x85), GPSDestLongitudeRef => CodeString],
    [(Group::Unknown(0x16), 0x86), GPSDestLongitude => Delimited<DecimalString>],
    [(Group::Unknown(0x16), 0x87), GPSDestBearingRef => CodeString],
    [(Group::Unknown(0x16), 0x88), GPSDestBearing => DecimalString],
    [(Group::Unknown(0x16), 0x89), GPSDestDistanceRef => CodeString],
    [(Group::Unknown(0x16), 0x8a), GPSDestDistance => DecimalString],
    [(Group::Unknown(0x16), 0x8b), GPSProcessingMethod => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x16), 0x8c), GPSAreaInformation => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x16), 0x8d), GPSDateStamp => DateTime],
    [(Group::Unknown(0x16), 0x8e), GPSDifferential => IntegerString],
    [(Group::Unknown(0x16), 0x1001), LightSourcePolarization => CodeString],
    [(Group::Unknown(0x16), 0x1002), EmitterColorTemperature => DecimalString],
    [(Group::Unknown(0x16), 0x1003), ContactMethod => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x16), 0x1004), ImmersionMedia => Delimited<CodeString>],
    [(Group::Unknown(0x16), 0x1005), OpticalMagnificationFactor => DecimalString],
    [(Group::Unknown(0x18), 0x10), ContrastBolusAgent => LongString],
    [(Group::Unknown(0x18), 0x12), ContrastBolusAgentSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x13), ContrastBolusT1Relaxivity => FloatingPoint32],
    [(Group::Unknown(0x18), 0x14), ContrastBolusAdministrationRouteSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x15), BodyPartExamined => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x20), ScanningSequence => Delimited<CodeString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x21), SequenceVariant => Delimited<CodeString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x22), ScanOptions => Delimited<CodeString>],
    [(Group::Unknown(0x18), 0x23), MRAcquisitionType => CodeString],
    [(Group::Unknown(0x18), 0x24), SequenceName => ShortString],
    [(Group::Unknown(0x18), 0x25), AngioFlag => CodeString],
    [(Group::Unknown(0x18), 0x26), InterventionDrugInformationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x27), InterventionDrugStopTime => Time],
    [(Group::Unknown(0x18), 0x28), InterventionDrugDose => DecimalString],
    [(Group::Unknown(0x18), 0x29), InterventionDrugCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x2a), AdditionalDrugSequence => ItemSequence],
    /// NOTE: RET (1993)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x30), Radionuclide => Delimited<LongString>],
    [(Group::Unknown(0x18), 0x31), Radiopharmaceutical => LongString],
    /// NOTE: RET (1993)
    [(Group::Unknown(0x18), 0x32), EnergyWindowCenterline => DecimalString],
    /// NOTE: RET (1993)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x33), EnergyWindowTotalWidth => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x34), InterventionDrugName => LongString],
    [(Group::Unknown(0x18), 0x35), InterventionDrugStartTime => Time],
    [(Group::Unknown(0x18), 0x36), InterventionSequence => ItemSequence],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x18), 0x37), TherapyType => CodeString],
    [(Group::Unknown(0x18), 0x38), InterventionStatus => CodeString],
    /// NOTE: RET (2003)
    [(Group::Unknown(0x18), 0x39), TherapyDescription => CodeString],
    [(Group::Unknown(0x18), 0x3a), InterventionDescription => ShortText],
    [(Group::Unknown(0x18), 0x40), CineRate => IntegerString],
    [(Group::Unknown(0x18), 0x42), InitialCineRunState => CodeString],
    [(Group::Unknown(0x18), 0x50), SliceThickness => DecimalString],
    [(Group::Unknown(0x18), 0x60), KVP => DecimalString],
    [(Group::Unknown(0x18), 0x70), CountsAccumulated => IntegerString],
    [(Group::Unknown(0x18), 0x71), AcquisitionTerminationCondition => CodeString],
    [(Group::Unknown(0x18), 0x72), EffectiveDuration => DecimalString],
    [(Group::Unknown(0x18), 0x73), AcquisitionStartCondition => CodeString],
    [(Group::Unknown(0x18), 0x74), AcquisitionStartConditionData => IntegerString],
    [(Group::Unknown(0x18), 0x75), AcquisitionTerminationConditionData => IntegerString],
    [(Group::Unknown(0x18), 0x80), RepetitionTime => DecimalString],
    [(Group::Unknown(0x18), 0x81), EchoTime => DecimalString],
    [(Group::Unknown(0x18), 0x82), InversionTime => DecimalString],
    [(Group::Unknown(0x18), 0x83), NumberOfAverages => DecimalString],
    [(Group::Unknown(0x18), 0x84), ImagingFrequency => DecimalString],
    [(Group::Unknown(0x18), 0x85), ImagedNucleus => ShortString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x86), EchoNumbers => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x87), MagneticFieldStrength => DecimalString],
    [(Group::Unknown(0x18), 0x88), SpacingBetweenSlices => DecimalString],
    [(Group::Unknown(0x18), 0x89), NumberOfPhaseEncodingSteps => IntegerString],
    [(Group::Unknown(0x18), 0x90), DataCollectionDiameter => DecimalString],
    [(Group::Unknown(0x18), 0x91), EchoTrainLength => IntegerString],
    [(Group::Unknown(0x18), 0x93), PercentSampling => DecimalString],
    [(Group::Unknown(0x18), 0x94), PercentPhaseFieldOfView => DecimalString],
    [(Group::Unknown(0x18), 0x95), PixelBandwidth => DecimalString],
    [(Group::Unknown(0x18), 0x1000), DeviceSerialNumber => LongString],
    [(Group::Unknown(0x18), 0x1002), DeviceUID => UniqueIdentifier],
    [(Group::Unknown(0x18), 0x1003), DeviceID => LongString],
    [(Group::Unknown(0x18), 0x1004), PlateID => LongString],
    [(Group::Unknown(0x18), 0x1005), GeneratorID => LongString],
    [(Group::Unknown(0x18), 0x1006), GridID => LongString],
    [(Group::Unknown(0x18), 0x1007), CassetteID => LongString],
    [(Group::Unknown(0x18), 0x1008), GantryID => LongString],
    [(Group::Unknown(0x18), 0x1009), UniqueDeviceIdentifier => UnlimitedText],
    [(Group::Unknown(0x18), 0x100a), UDISequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x100b), ManufacturerDeviceClassUID => Delimited<UniqueIdentifier>],
    [(Group::Unknown(0x18), 0x1010), SecondaryCaptureDeviceID => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x18), 0x1011), HardcopyCreationDeviceID => LongString],
    [(Group::Unknown(0x18), 0x1012), DateOfSecondaryCapture => Date],
    [(Group::Unknown(0x18), 0x1014), TimeOfSecondaryCapture => Time],
    [(Group::Unknown(0x18), 0x1016), SecondaryCaptureDeviceManufacturer => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x18), 0x1017), HardcopyDeviceManufacturer => LongString],
    [(Group::Unknown(0x18), 0x1018), SecondaryCaptureDeviceManufacturerModelName => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1019), SecondaryCaptureDeviceSoftwareVersions => Delimited<LongString>],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x101a), HardcopyDeviceSoftwareVersion => Delimited<LongString>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x18), 0x101b), HardcopyDeviceManufacturerModelName => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1020), SoftwareVersions => Delimited<LongString>],
    [(Group::Unknown(0x18), 0x1022), VideoImageFormatAcquired => ShortString],
    [(Group::Unknown(0x18), 0x1023), DigitalImageFormatAcquired => LongString],
    [(Group::Unknown(0x18), 0x1030), ProtocolName => LongString],
    [(Group::Unknown(0x18), 0x1040), ContrastBolusRoute => LongString],
    [(Group::Unknown(0x18), 0x1041), ContrastBolusVolume => DecimalString],
    [(Group::Unknown(0x18), 0x1042), ContrastBolusStartTime => Time],
    [(Group::Unknown(0x18), 0x1043), ContrastBolusStopTime => Time],
    [(Group::Unknown(0x18), 0x1044), ContrastBolusTotalDose => DecimalString],
    [(Group::Unknown(0x18), 0x1045), SyringeCounts => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1046), ContrastFlowRate => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1047), ContrastFlowDuration => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x1048), ContrastBolusIngredient => CodeString],
    [(Group::Unknown(0x18), 0x1049), ContrastBolusIngredientConcentration => DecimalString],
    [(Group::Unknown(0x18), 0x1050), SpatialResolution => DecimalString],
    [(Group::Unknown(0x18), 0x1060), TriggerTime => DecimalString],
    [(Group::Unknown(0x18), 0x1061), TriggerSourceOrType => LongString],
    [(Group::Unknown(0x18), 0x1062), NominalInterval => IntegerString],
    [(Group::Unknown(0x18), 0x1063), FrameTime => DecimalString],
    [(Group::Unknown(0x18), 0x1064), CardiacFramingType => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1065), FrameTimeVector => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x1066), FrameDelay => DecimalString],
    [(Group::Unknown(0x18), 0x1067), ImageTriggerDelay => DecimalString],
    [(Group::Unknown(0x18), 0x1068), MultiplexGroupTimeOffset => DecimalString],
    [(Group::Unknown(0x18), 0x1069), TriggerTimeOffset => DecimalString],
    [(Group::Unknown(0x18), 0x106a), SynchronizationTrigger => CodeString],
    [(Group::Unknown(0x18), 0x106c), SynchronizationChannel => Repeated<UnsignedShort, 2>],
    [(Group::Unknown(0x18), 0x106e), TriggerSamplePosition => UnsignedLong],
    [(Group::Unknown(0x18), 0x1070), RadiopharmaceuticalRoute => LongString],
    [(Group::Unknown(0x18), 0x1071), RadiopharmaceuticalVolume => DecimalString],
    [(Group::Unknown(0x18), 0x1072), RadiopharmaceuticalStartTime => Time],
    [(Group::Unknown(0x18), 0x1073), RadiopharmaceuticalStopTime => Time],
    [(Group::Unknown(0x18), 0x1074), RadionuclideTotalDose => DecimalString],
    [(Group::Unknown(0x18), 0x1075), RadionuclideHalfLife => DecimalString],
    [(Group::Unknown(0x18), 0x1076), RadionuclidePositronFraction => DecimalString],
    [(Group::Unknown(0x18), 0x1077), RadiopharmaceuticalSpecificActivity => DecimalString],
    [(Group::Unknown(0x18), 0x1078), RadiopharmaceuticalStartDateTime => DateTime],
    [(Group::Unknown(0x18), 0x1079), RadiopharmaceuticalStopDateTime => DateTime],
    [(Group::Unknown(0x18), 0x1080), BeatRejectionFlag => CodeString],
    [(Group::Unknown(0x18), 0x1081), LowRRValue => IntegerString],
    [(Group::Unknown(0x18), 0x1082), HighRRValue => IntegerString],
    [(Group::Unknown(0x18), 0x1083), IntervalsAcquired => IntegerString],
    [(Group::Unknown(0x18), 0x1084), IntervalsRejected => IntegerString],
    [(Group::Unknown(0x18), 0x1085), PVCRejection => LongString],
    [(Group::Unknown(0x18), 0x1086), SkipBeats => IntegerString],
    [(Group::Unknown(0x18), 0x1088), HeartRate => IntegerString],
    [(Group::Unknown(0x18), 0x1090), CardiacNumberOfImages => IntegerString],
    [(Group::Unknown(0x18), 0x1094), TriggerWindow => IntegerString],
    [(Group::Unknown(0x18), 0x1100), ReconstructionDiameter => DecimalString],
    [(Group::Unknown(0x18), 0x1110), DistanceSourceToDetector => DecimalString],
    [(Group::Unknown(0x18), 0x1111), DistanceSourceToPatient => DecimalString],
    [(Group::Unknown(0x18), 0x1114), EstimatedRadiographicMagnificationFactor => DecimalString],
    [(Group::Unknown(0x18), 0x1120), GantryDetectorTilt => DecimalString],
    [(Group::Unknown(0x18), 0x1121), GantryDetectorSlew => DecimalString],
    [(Group::Unknown(0x18), 0x1130), TableHeight => DecimalString],
    [(Group::Unknown(0x18), 0x1131), TableTraverse => DecimalString],
    [(Group::Unknown(0x18), 0x1134), TableMotion => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1135), TableVerticalIncrement => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1136), TableLateralIncrement => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1137), TableLongitudinalIncrement => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x1138), TableAngle => DecimalString],
    [(Group::Unknown(0x18), 0x113a), TableType => CodeString],
    [(Group::Unknown(0x18), 0x1140), RotationDirection => CodeString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x18), 0x1141), AngularPosition => DecimalString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1142), RadialPosition => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x1143), ScanArc => DecimalString],
    [(Group::Unknown(0x18), 0x1144), AngularStep => DecimalString],
    [(Group::Unknown(0x18), 0x1145), CenterOfRotationOffset => DecimalString],
    /// NOTE: RET (1993)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1146), RotationOffset => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x1147), FieldOfViewShape => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x1149), FieldOfViewDimensions => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x1150), ExposureTime => IntegerString],
    [(Group::Unknown(0x18), 0x1151), XRayTubeCurrent => IntegerString],
    [(Group::Unknown(0x18), 0x1152), Exposure => IntegerString],
    [(Group::Unknown(0x18), 0x1153), ExposureInuAs => IntegerString],
    [(Group::Unknown(0x18), 0x1154), AveragePulseWidth => DecimalString],
    [(Group::Unknown(0x18), 0x1155), RadiationSetting => CodeString],
    [(Group::Unknown(0x18), 0x1156), RectificationType => CodeString],
    [(Group::Unknown(0x18), 0x115a), RadiationMode => CodeString],
    [(Group::Unknown(0x18), 0x115e), ImageAndFluoroscopyAreaDoseProduct => DecimalString],
    [(Group::Unknown(0x18), 0x1160), FilterType => ShortString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1161), TypeOfFilters => Delimited<LongString>],
    [(Group::Unknown(0x18), 0x1162), IntensifierSize => DecimalString],
    [(Group::Unknown(0x18), 0x1164), ImagerPixelSpacing => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1166), Grid => Delimited<CodeString>],
    [(Group::Unknown(0x18), 0x1170), GeneratorPower => IntegerString],
    [(Group::Unknown(0x18), 0x1180), CollimatorGridName => ShortString],
    [(Group::Unknown(0x18), 0x1181), CollimatorType => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x1182), FocalDistance => Delimited<IntegerString>],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x1183), XFocusCenter => Delimited<DecimalString>],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x1184), YFocusCenter => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1190), FocalSpots => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x1191), AnodeTargetMaterial => CodeString],
    [(Group::Unknown(0x18), 0x11a0), BodyPartThickness => DecimalString],
    [(Group::Unknown(0x18), 0x11a2), CompressionForce => DecimalString],
    [(Group::Unknown(0x18), 0x11a3), CompressionPressure => DecimalString],
    [(Group::Unknown(0x18), 0x11a4), PaddleDescription => LongString],
    [(Group::Unknown(0x18), 0x11a5), CompressionContactArea => DecimalString],
    [(Group::Unknown(0x18), 0x11b0), AcquisitionMode => LongString],
    [(Group::Unknown(0x18), 0x11b1), DoseModeName => LongString],
    [(Group::Unknown(0x18), 0x11b2), AcquiredSubtractionMaskFlag => CodeString],
    [(Group::Unknown(0x18), 0x11b3), FluoroscopyPersistenceFlag => CodeString],
    [(Group::Unknown(0x18), 0x11b4), FluoroscopyLastImageHoldPersistenceFlag => CodeString],
    [(Group::Unknown(0x18), 0x11b5), UpperLimitNumberOfPersistentFluoroscopyFrames => IntegerString],
    [(Group::Unknown(0x18), 0x11b6), ContrastBolusAutoInjectionTriggerFlag => CodeString],
    [(Group::Unknown(0x18), 0x11b7), ContrastBolusInjectionDelay => FloatingPoint64],
    [(Group::Unknown(0x18), 0x11b8), XAAcquisitionPhaseDetailsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x11b9), XAAcquisitionFrameRate => FloatingPoint64],
    [(Group::Unknown(0x18), 0x11ba), XAPlaneDetailsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x11bb), AcquisitionFieldOfViewLabel => LongString],
    [(Group::Unknown(0x18), 0x11bc), XRayFilterDetailsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x11bd), XAAcquisitionDuration => FloatingPoint64],
    [(Group::Unknown(0x18), 0x11be), ReconstructionPipelineType => CodeString],
    [(Group::Unknown(0x18), 0x11bf), ImageFilterDetailsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x11c0), AppliedMaskSubtractionFlag => CodeString],
    [(Group::Unknown(0x18), 0x11c1), RequestedSeriesDescriptionCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1200), DateOfLastCalibration => Delimited<Date>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1201), TimeOfLastCalibration => Delimited<Time>],
    [(Group::Unknown(0x18), 0x1202), DateTimeOfLastCalibration => DateTime],
    [(Group::Unknown(0x18), 0x1203), CalibrationDateTime => DateTime],
    [(Group::Unknown(0x18), 0x1204), DateOfManufacture => Date],
    [(Group::Unknown(0x18), 0x1205), DateOfInstallation => Date],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1210), ConvolutionKernel => Delimited<ShortString>],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1240), UpperLowerPixelValues => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x1242), ActualFrameDuration => IntegerString],
    [(Group::Unknown(0x18), 0x1243), CountRate => IntegerString],
    [(Group::Unknown(0x18), 0x1244), PreferredPlaybackSequencing => UnsignedShort],
    [(Group::Unknown(0x18), 0x1250), ReceiveCoilName => ShortString],
    [(Group::Unknown(0x18), 0x1251), TransmitCoilName => ShortString],
    [(Group::Unknown(0x18), 0x1260), PlateType => ShortString],
    [(Group::Unknown(0x18), 0x1261), PhosphorType => LongString],
    [(Group::Unknown(0x18), 0x1271), WaterEquivalentDiameter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x1272), WaterEquivalentDiameterCalculationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x1300), ScanVelocity => DecimalString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1301), WholeBodyTechnique => Delimited<CodeString>],
    [(Group::Unknown(0x18), 0x1302), ScanLength => IntegerString],
    [(Group::Unknown(0x18), 0x1310), AcquisitionMatrix => Repeated<UnsignedShort, 4>],
    [(Group::Unknown(0x18), 0x1312), InPlanePhaseEncodingDirection => CodeString],
    [(Group::Unknown(0x18), 0x1314), FlipAngle => DecimalString],
    [(Group::Unknown(0x18), 0x1315), VariableFlipAngleFlag => CodeString],
    [(Group::Unknown(0x18), 0x1316), SAR => DecimalString],
    [(Group::Unknown(0x18), 0x1318), DBdt => DecimalString],
    [(Group::Unknown(0x18), 0x1320), B1rms => FloatingPoint32],
    [(Group::Unknown(0x18), 0x1400), AcquisitionDeviceProcessingDescription => LongString],
    [(Group::Unknown(0x18), 0x1401), AcquisitionDeviceProcessingCode => LongString],
    [(Group::Unknown(0x18), 0x1402), CassetteOrientation => CodeString],
    [(Group::Unknown(0x18), 0x1403), CassetteSize => CodeString],
    [(Group::Unknown(0x18), 0x1404), ExposuresOnPlate => UnsignedShort],
    [(Group::Unknown(0x18), 0x1405), RelativeXRayExposure => IntegerString],
    [(Group::Unknown(0x18), 0x1411), ExposureIndex => DecimalString],
    [(Group::Unknown(0x18), 0x1412), TargetExposureIndex => DecimalString],
    [(Group::Unknown(0x18), 0x1413), DeviationIndex => DecimalString],
    [(Group::Unknown(0x18), 0x1450), ColumnAngulation => DecimalString],
    [(Group::Unknown(0x18), 0x1460), TomoLayerHeight => DecimalString],
    [(Group::Unknown(0x18), 0x1470), TomoAngle => DecimalString],
    [(Group::Unknown(0x18), 0x1480), TomoTime => DecimalString],
    [(Group::Unknown(0x18), 0x1490), TomoType => CodeString],
    [(Group::Unknown(0x18), 0x1491), TomoClass => CodeString],
    [(Group::Unknown(0x18), 0x1495), NumberOfTomosynthesisSourceImages => IntegerString],
    [(Group::Unknown(0x18), 0x1500), PositionerMotion => CodeString],
    [(Group::Unknown(0x18), 0x1508), PositionerType => CodeString],
    [(Group::Unknown(0x18), 0x1510), PositionerPrimaryAngle => DecimalString],
    [(Group::Unknown(0x18), 0x1511), PositionerSecondaryAngle => DecimalString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1520), PositionerPrimaryAngleIncrement => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x1521), PositionerSecondaryAngleIncrement => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x1530), DetectorPrimaryAngle => DecimalString],
    [(Group::Unknown(0x18), 0x1531), DetectorSecondaryAngle => DecimalString],
    /// Multiplicity is 1-3
    [(Group::Unknown(0x18), 0x1600), ShutterShape => Delimited<CodeString>],
    [(Group::Unknown(0x18), 0x1602), ShutterLeftVerticalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1604), ShutterRightVerticalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1606), ShutterUpperHorizontalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1608), ShutterLowerHorizontalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1610), CenterOfCircularShutter => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x1612), RadiusOfCircularShutter => IntegerString],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x18), 0x1620), VerticesOfThePolygonalShutter => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x1622), ShutterPresentationValue => UnsignedShort],
    [(Group::Unknown(0x18), 0x1623), ShutterOverlayGroup => UnsignedShort],
    [(Group::Unknown(0x18), 0x1624), ShutterPresentationColorCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x18), 0x1630), OutlineShapeType => CodeString],
    [(Group::Unknown(0x18), 0x1631), OutlineLeftVerticalEdge => FloatingPoint64],
    [(Group::Unknown(0x18), 0x1632), OutlineRightVerticalEdge => FloatingPoint64],
    [(Group::Unknown(0x18), 0x1633), OutlineUpperHorizontalEdge => FloatingPoint64],
    [(Group::Unknown(0x18), 0x1634), OutlineLowerHorizontalEdge => FloatingPoint64],
    [(Group::Unknown(0x18), 0x1635), CenterOfCircularOutline => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x18), 0x1636), DiameterOfCircularOutline => FloatingPoint64],
    [(Group::Unknown(0x18), 0x1637), NumberOfPolygonalVertices => UnsignedLong],
    [(Group::Unknown(0x18), 0x1638), VerticesOfThePolygonalOutline => OtherFloat],
    /// Multiplicity is 1-3
    [(Group::Unknown(0x18), 0x1700), CollimatorShape => Delimited<CodeString>],
    [(Group::Unknown(0x18), 0x1702), CollimatorLeftVerticalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1704), CollimatorRightVerticalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1706), CollimatorUpperHorizontalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1708), CollimatorLowerHorizontalEdge => IntegerString],
    [(Group::Unknown(0x18), 0x1710), CenterOfCircularCollimator => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x1712), RadiusOfCircularCollimator => IntegerString],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x18), 0x1720), VerticesOfThePolygonalCollimator => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x1800), AcquisitionTimeSynchronized => CodeString],
    [(Group::Unknown(0x18), 0x1801), TimeSource => ShortString],
    [(Group::Unknown(0x18), 0x1802), TimeDistributionProtocol => CodeString],
    [(Group::Unknown(0x18), 0x1803), NTPSourceAddress => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x2001), PageNumberVector => Delimited<IntegerString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x2002), FrameLabelVector => Delimited<ShortString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x2003), FramePrimaryAngleVector => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x2004), FrameSecondaryAngleVector => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x2005), SliceLocationVector => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x2006), DisplayWindowLabelVector => Delimited<ShortString>],
    [(Group::Unknown(0x18), 0x2010), NominalScannedPixelSpacing => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x2020), DigitizingDeviceTransportDirection => CodeString],
    [(Group::Unknown(0x18), 0x2030), RotationOfScannedFilm => DecimalString],
    [(Group::Unknown(0x18), 0x2041), BiopsyTargetSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x2042), TargetUID => UniqueIdentifier],
    [(Group::Unknown(0x18), 0x2043), LocalizingCursorPosition => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x18), 0x2044), CalculatedTargetPosition => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x18), 0x2045), TargetLabel => ShortString],
    [(Group::Unknown(0x18), 0x2046), DisplayedZValue => FloatingPoint32],
    [(Group::Unknown(0x18), 0x3100), IVUSAcquisition => CodeString],
    [(Group::Unknown(0x18), 0x3101), IVUSPullbackRate => DecimalString],
    [(Group::Unknown(0x18), 0x3102), IVUSGatedRate => DecimalString],
    [(Group::Unknown(0x18), 0x3103), IVUSPullbackStartFrameNumber => IntegerString],
    [(Group::Unknown(0x18), 0x3104), IVUSPullbackStopFrameNumber => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x3105), LesionNumber => Delimited<IntegerString>],
    /// NOTE: RET
    [(Group::Unknown(0x18), 0x4000), AcquisitionComments => LongText],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x5000), OutputPower => Delimited<ShortString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x5010), TransducerData => Delimited<LongString>],
    [(Group::Unknown(0x18), 0x5011), TransducerIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x5012), FocusDepth => DecimalString],
    [(Group::Unknown(0x18), 0x5020), ProcessingFunction => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x18), 0x5021), PostprocessingFunction => LongString],
    [(Group::Unknown(0x18), 0x5022), MechanicalIndex => DecimalString],
    [(Group::Unknown(0x18), 0x5024), BoneThermalIndex => DecimalString],
    [(Group::Unknown(0x18), 0x5026), CranialThermalIndex => DecimalString],
    [(Group::Unknown(0x18), 0x5027), SoftTissueThermalIndex => DecimalString],
    [(Group::Unknown(0x18), 0x5028), SoftTissueFocusThermalIndex => DecimalString],
    [(Group::Unknown(0x18), 0x5029), SoftTissueSurfaceThermalIndex => DecimalString],
    /// NOTE: RET
    [(Group::Unknown(0x18), 0x5030), DynamicRange => DecimalString],
    /// NOTE: RET
    [(Group::Unknown(0x18), 0x5040), TotalGain => DecimalString],
    [(Group::Unknown(0x18), 0x5050), DepthOfScanField => IntegerString],
    [(Group::Unknown(0x18), 0x5100), PatientPosition => CodeString],
    [(Group::Unknown(0x18), 0x5101), ViewPosition => CodeString],
    [(Group::Unknown(0x18), 0x5104), ProjectionEponymousNameCodeSequence => ItemSequence],
    /// NOTE: RET (2003)
    [(Group::Unknown(0x18), 0x5210), ImageTransformationMatrix => Delimited<DecimalString>],
    /// NOTE: RET (2003)
    [(Group::Unknown(0x18), 0x5212), ImageTranslationVector => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x6000), Sensitivity => DecimalString],
    [(Group::Unknown(0x18), 0x6011), SequenceOfUltrasoundRegions => ItemSequence],
    [(Group::Unknown(0x18), 0x6012), RegionSpatialFormat => UnsignedShort],
    [(Group::Unknown(0x18), 0x6014), RegionDataType => UnsignedShort],
    [(Group::Unknown(0x18), 0x6016), RegionFlags => UnsignedLong],
    [(Group::Unknown(0x18), 0x6018), RegionLocationMinX0 => UnsignedLong],
    [(Group::Unknown(0x18), 0x601a), RegionLocationMinY0 => UnsignedLong],
    [(Group::Unknown(0x18), 0x601c), RegionLocationMaxX1 => UnsignedLong],
    [(Group::Unknown(0x18), 0x601e), RegionLocationMaxY1 => UnsignedLong],
    [(Group::Unknown(0x18), 0x6020), ReferencePixelX0 => SignedLong],
    [(Group::Unknown(0x18), 0x6022), ReferencePixelY0 => SignedLong],
    [(Group::Unknown(0x18), 0x6024), PhysicalUnitsXDirection => UnsignedShort],
    [(Group::Unknown(0x18), 0x6026), PhysicalUnitsYDirection => UnsignedShort],
    [(Group::Unknown(0x18), 0x6028), ReferencePixelPhysicalValueX => FloatingPoint64],
    [(Group::Unknown(0x18), 0x602a), ReferencePixelPhysicalValueY => FloatingPoint64],
    [(Group::Unknown(0x18), 0x602c), PhysicalDeltaX => FloatingPoint64],
    [(Group::Unknown(0x18), 0x602e), PhysicalDeltaY => FloatingPoint64],
    [(Group::Unknown(0x18), 0x6030), TransducerFrequency => UnsignedLong],
    [(Group::Unknown(0x18), 0x6031), TransducerType => CodeString],
    [(Group::Unknown(0x18), 0x6032), PulseRepetitionFrequency => UnsignedLong],
    [(Group::Unknown(0x18), 0x6034), DopplerCorrectionAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x6036), SteeringAngle => FloatingPoint64],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x18), 0x6038), DopplerSampleVolumeXPositionRetired => UnsignedLong],
    [(Group::Unknown(0x18), 0x6039), DopplerSampleVolumeXPosition => SignedLong],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x18), 0x603a), DopplerSampleVolumeYPositionRetired => UnsignedLong],
    [(Group::Unknown(0x18), 0x603b), DopplerSampleVolumeYPosition => SignedLong],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x18), 0x603c), TMLinePositionX0Retired => UnsignedLong],
    [(Group::Unknown(0x18), 0x603d), TMLinePositionX0 => SignedLong],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x18), 0x603e), TMLinePositionY0Retired => UnsignedLong],
    [(Group::Unknown(0x18), 0x603f), TMLinePositionY0 => SignedLong],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x18), 0x6040), TMLinePositionX1Retired => UnsignedLong],
    [(Group::Unknown(0x18), 0x6041), TMLinePositionX1 => SignedLong],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x18), 0x6042), TMLinePositionY1Retired => UnsignedLong],
    [(Group::Unknown(0x18), 0x6043), TMLinePositionY1 => SignedLong],
    [(Group::Unknown(0x18), 0x6044), PixelComponentOrganization => UnsignedShort],
    [(Group::Unknown(0x18), 0x6046), PixelComponentMask => UnsignedLong],
    [(Group::Unknown(0x18), 0x6048), PixelComponentRangeStart => UnsignedLong],
    [(Group::Unknown(0x18), 0x604a), PixelComponentRangeStop => UnsignedLong],
    [(Group::Unknown(0x18), 0x604c), PixelComponentPhysicalUnits => UnsignedShort],
    [(Group::Unknown(0x18), 0x604e), PixelComponentDataType => UnsignedShort],
    [(Group::Unknown(0x18), 0x6050), NumberOfTableBreakPoints => UnsignedLong],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x6052), TableOfXBreakPoints => Trailing<UnsignedLong>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x6054), TableOfYBreakPoints => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x18), 0x6056), NumberOfTableEntries => UnsignedLong],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x6058), TableOfPixelValues => Trailing<UnsignedLong>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x605a), TableOfParameterValues => Trailing<FloatingPoint32>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x6060), RWaveTimeVector => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x18), 0x6070), ActiveImageAreaOverlayGroup => UnsignedShort],
    [(Group::Unknown(0x18), 0x7000), DetectorConditionsNominalFlag => CodeString],
    [(Group::Unknown(0x18), 0x7001), DetectorTemperature => DecimalString],
    [(Group::Unknown(0x18), 0x7004), DetectorType => CodeString],
    [(Group::Unknown(0x18), 0x7005), DetectorConfiguration => CodeString],
    [(Group::Unknown(0x18), 0x7006), DetectorDescription => LongText],
    [(Group::Unknown(0x18), 0x7008), DetectorMode => LongText],
    [(Group::Unknown(0x18), 0x700a), DetectorID => ShortString],
    [(Group::Unknown(0x18), 0x700c), DateOfLastDetectorCalibration => Date],
    [(Group::Unknown(0x18), 0x700e), TimeOfLastDetectorCalibration => Time],
    [(Group::Unknown(0x18), 0x7010), ExposuresOnDetectorSinceLastCalibration => IntegerString],
    [(Group::Unknown(0x18), 0x7011), ExposuresOnDetectorSinceManufactured => IntegerString],
    [(Group::Unknown(0x18), 0x7012), DetectorTimeSinceLastExposure => DecimalString],
    [(Group::Unknown(0x18), 0x7014), DetectorActiveTime => DecimalString],
    [(Group::Unknown(0x18), 0x7016), DetectorActivationOffsetFromExposure => DecimalString],
    [(Group::Unknown(0x18), 0x701a), DetectorBinning => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x7020), DetectorElementPhysicalSize => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x7022), DetectorElementSpacing => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x7024), DetectorActiveShape => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x7026), DetectorActiveDimensions => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x7028), DetectorActiveOrigin => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x702a), DetectorManufacturerName => LongString],
    [(Group::Unknown(0x18), 0x702b), DetectorManufacturerModelName => LongString],
    [(Group::Unknown(0x18), 0x7030), FieldOfViewOrigin => Delimited<DecimalString>],
    [(Group::Unknown(0x18), 0x7032), FieldOfViewRotation => DecimalString],
    [(Group::Unknown(0x18), 0x7034), FieldOfViewHorizontalFlip => CodeString],
    [(Group::Unknown(0x18), 0x7036), PixelDataAreaOriginRelativeToFOV => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x18), 0x7038), PixelDataAreaRotationAngleRelativeToFOV => FloatingPoint32],
    [(Group::Unknown(0x18), 0x7040), GridAbsorbingMaterial => LongText],
    [(Group::Unknown(0x18), 0x7041), GridSpacingMaterial => LongText],
    [(Group::Unknown(0x18), 0x7042), GridThickness => DecimalString],
    [(Group::Unknown(0x18), 0x7044), GridPitch => DecimalString],
    [(Group::Unknown(0x18), 0x7046), GridAspectRatio => Delimited<IntegerString>],
    [(Group::Unknown(0x18), 0x7048), GridPeriod => DecimalString],
    [(Group::Unknown(0x18), 0x704c), GridFocalDistance => DecimalString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x7050), FilterMaterial => Delimited<CodeString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x7052), FilterThicknessMinimum => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x7054), FilterThicknessMaximum => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x7056), FilterBeamPathLengthMinimum => Trailing<FloatingPoint32>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x7058), FilterBeamPathLengthMaximum => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x18), 0x7060), ExposureControlMode => CodeString],
    [(Group::Unknown(0x18), 0x7062), ExposureControlModeDescription => LongText],
    [(Group::Unknown(0x18), 0x7064), ExposureStatus => CodeString],
    [(Group::Unknown(0x18), 0x7065), PhototimerSetting => DecimalString],
    [(Group::Unknown(0x18), 0x8150), ExposureTimeInuS => DecimalString],
    [(Group::Unknown(0x18), 0x8151), XRayTubeCurrentInuA => DecimalString],
    [(Group::Unknown(0x18), 0x9004), ContentQualification => CodeString],
    [(Group::Unknown(0x18), 0x9005), PulseSequenceName => ShortString],
    [(Group::Unknown(0x18), 0x9006), MRImagingModifierSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9008), EchoPulseSequence => CodeString],
    [(Group::Unknown(0x18), 0x9009), InversionRecovery => CodeString],
    [(Group::Unknown(0x18), 0x9010), FlowCompensation => CodeString],
    [(Group::Unknown(0x18), 0x9011), MultipleSpinEcho => CodeString],
    [(Group::Unknown(0x18), 0x9012), MultiPlanarExcitation => CodeString],
    [(Group::Unknown(0x18), 0x9014), PhaseContrast => CodeString],
    [(Group::Unknown(0x18), 0x9015), TimeOfFlightContrast => CodeString],
    [(Group::Unknown(0x18), 0x9016), Spoiling => CodeString],
    [(Group::Unknown(0x18), 0x9017), SteadyStatePulseSequence => CodeString],
    [(Group::Unknown(0x18), 0x9018), EchoPlanarPulseSequence => CodeString],
    [(Group::Unknown(0x18), 0x9019), TagAngleFirstAxis => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9020), MagnetizationTransfer => CodeString],
    [(Group::Unknown(0x18), 0x9021), T2Preparation => CodeString],
    [(Group::Unknown(0x18), 0x9022), BloodSignalNulling => CodeString],
    [(Group::Unknown(0x18), 0x9024), SaturationRecovery => CodeString],
    [(Group::Unknown(0x18), 0x9025), SpectrallySelectedSuppression => CodeString],
    [(Group::Unknown(0x18), 0x9026), SpectrallySelectedExcitation => CodeString],
    [(Group::Unknown(0x18), 0x9027), SpatialPresaturation => CodeString],
    [(Group::Unknown(0x18), 0x9028), Tagging => CodeString],
    [(Group::Unknown(0x18), 0x9029), OversamplingPhase => CodeString],
    [(Group::Unknown(0x18), 0x9030), TagSpacingFirstDimension => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9032), GeometryOfKSpaceTraversal => CodeString],
    [(Group::Unknown(0x18), 0x9033), SegmentedKSpaceTraversal => CodeString],
    [(Group::Unknown(0x18), 0x9034), RectilinearPhaseEncodeReordering => CodeString],
    [(Group::Unknown(0x18), 0x9035), TagThickness => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9036), PartialFourierDirection => CodeString],
    [(Group::Unknown(0x18), 0x9037), CardiacSynchronizationTechnique => CodeString],
    [(Group::Unknown(0x18), 0x9041), ReceiveCoilManufacturerName => LongString],
    [(Group::Unknown(0x18), 0x9042), MRReceiveCoilSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9043), ReceiveCoilType => CodeString],
    [(Group::Unknown(0x18), 0x9044), QuadratureReceiveCoil => CodeString],
    [(Group::Unknown(0x18), 0x9045), MultiCoilDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9046), MultiCoilConfiguration => LongString],
    [(Group::Unknown(0x18), 0x9047), MultiCoilElementName => ShortString],
    [(Group::Unknown(0x18), 0x9048), MultiCoilElementUsed => CodeString],
    [(Group::Unknown(0x18), 0x9049), MRTransmitCoilSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9050), TransmitCoilManufacturerName => LongString],
    [(Group::Unknown(0x18), 0x9051), TransmitCoilType => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9052), SpectralWidth => Trailing<FloatingPoint64>],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9053), ChemicalShiftReference => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x18), 0x9054), VolumeLocalizationTechnique => CodeString],
    [(Group::Unknown(0x18), 0x9058), MRAcquisitionFrequencyEncodingSteps => UnsignedShort],
    [(Group::Unknown(0x18), 0x9059), Decoupling => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9060), DecoupledNucleus => Delimited<CodeString>],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9061), DecouplingFrequency => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x18), 0x9062), DecouplingMethod => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9063), DecouplingChemicalShiftReference => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x18), 0x9064), KSpaceFiltering => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9065), TimeDomainFiltering => Delimited<CodeString>],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9066), NumberOfZeroFills => Trailing<UnsignedShort>],
    [(Group::Unknown(0x18), 0x9067), BaselineCorrection => CodeString],
    [(Group::Unknown(0x18), 0x9069), ParallelReductionFactorInPlane => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9070), CardiacRRIntervalSpecified => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9073), AcquisitionDuration => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9074), FrameAcquisitionDateTime => DateTime],
    [(Group::Unknown(0x18), 0x9075), DiffusionDirectionality => CodeString],
    [(Group::Unknown(0x18), 0x9076), DiffusionGradientDirectionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9077), ParallelAcquisition => CodeString],
    [(Group::Unknown(0x18), 0x9078), ParallelAcquisitionTechnique => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9079), InversionTimes => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x18), 0x9080), MetaboliteMapDescription => ShortText],
    [(Group::Unknown(0x18), 0x9081), PartialFourier => CodeString],
    [(Group::Unknown(0x18), 0x9082), EffectiveEchoTime => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9083), MetaboliteMapCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9084), ChemicalShiftSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9085), CardiacSignalSource => CodeString],
    [(Group::Unknown(0x18), 0x9087), DiffusionBValue => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9089), DiffusionGradientOrientation => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9090), VelocityEncodingDirection => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9091), VelocityEncodingMinimumValue => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9092), VelocityEncodingAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9093), NumberOfKSpaceTrajectories => UnsignedShort],
    [(Group::Unknown(0x18), 0x9094), CoverageOfKSpace => CodeString],
    [(Group::Unknown(0x18), 0x9095), SpectroscopyAcquisitionPhaseRows => UnsignedLong],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x18), 0x9096), ParallelReductionFactorInPlaneRetired => FloatingPoint64],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9098), TransmitterFrequency => Trailing<FloatingPoint64>],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9100), ResonantNucleus => Delimited<CodeString>],
    [(Group::Unknown(0x18), 0x9101), FrequencyCorrection => CodeString],
    [(Group::Unknown(0x18), 0x9103), MRSpectroscopyFOVGeometrySequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9104), SlabThickness => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9105), SlabOrientation => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9106), MidSlabPosition => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9107), MRSpatialSaturationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9112), MRTimingAndRelatedParametersSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9114), MREchoSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9115), MRModifierSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9117), MRDiffusionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9118), CardiacSynchronizationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9119), MRAveragesSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9125), MRFOVGeometrySequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9126), VolumeLocalizationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9127), SpectroscopyAcquisitionDataColumns => UnsignedLong],
    [(Group::Unknown(0x18), 0x9147), DiffusionAnisotropyType => CodeString],
    [(Group::Unknown(0x18), 0x9151), FrameReferenceDateTime => DateTime],
    [(Group::Unknown(0x18), 0x9152), MRMetaboliteMapSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9155), ParallelReductionFactorOutOfPlane => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9159), SpectroscopyAcquisitionOutOfPlanePhaseSteps => UnsignedLong],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x18), 0x9166), BulkMotionStatus => CodeString],
    [(Group::Unknown(0x18), 0x9168), ParallelReductionFactorSecondInPlane => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9169), CardiacBeatRejectionTechnique => CodeString],
    [(Group::Unknown(0x18), 0x9170), RespiratoryMotionCompensationTechnique => CodeString],
    [(Group::Unknown(0x18), 0x9171), RespiratorySignalSource => CodeString],
    [(Group::Unknown(0x18), 0x9172), BulkMotionCompensationTechnique => CodeString],
    [(Group::Unknown(0x18), 0x9173), BulkMotionSignalSource => CodeString],
    [(Group::Unknown(0x18), 0x9174), ApplicableSafetyStandardAgency => CodeString],
    [(Group::Unknown(0x18), 0x9175), ApplicableSafetyStandardDescription => LongString],
    [(Group::Unknown(0x18), 0x9176), OperatingModeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9177), OperatingModeType => CodeString],
    [(Group::Unknown(0x18), 0x9178), OperatingMode => CodeString],
    [(Group::Unknown(0x18), 0x9179), SpecificAbsorptionRateDefinition => CodeString],
    [(Group::Unknown(0x18), 0x9180), GradientOutputType => CodeString],
    [(Group::Unknown(0x18), 0x9181), SpecificAbsorptionRateValue => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9182), GradientOutput => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9183), FlowCompensationDirection => CodeString],
    [(Group::Unknown(0x18), 0x9184), TaggingDelay => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9185), RespiratoryMotionCompensationTechniqueDescription => ShortText],
    [(Group::Unknown(0x18), 0x9186), RespiratorySignalSourceID => ShortString],
    /// NOTE: RET (2003)
    [(Group::Unknown(0x18), 0x9195), ChemicalShiftMinimumIntegrationLimitInHz => FloatingPoint64],
    /// NOTE: RET (2003)
    [(Group::Unknown(0x18), 0x9196), ChemicalShiftMaximumIntegrationLimitInHz => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9197), MRVelocityEncodingSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9198), FirstOrderPhaseCorrection => CodeString],
    [(Group::Unknown(0x18), 0x9199), WaterReferencedPhaseCorrection => CodeString],
    [(Group::Unknown(0x18), 0x9200), MRSpectroscopyAcquisitionType => CodeString],
    [(Group::Unknown(0x18), 0x9214), RespiratoryCyclePosition => CodeString],
    [(Group::Unknown(0x18), 0x9217), VelocityEncodingMaximumValue => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9218), TagSpacingSecondDimension => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9219), TagAngleSecondAxis => SignedShort],
    [(Group::Unknown(0x18), 0x9220), FrameAcquisitionDuration => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9226), MRImageFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9227), MRSpectroscopyFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9231), MRAcquisitionPhaseEncodingStepsInPlane => UnsignedShort],
    [(Group::Unknown(0x18), 0x9232), MRAcquisitionPhaseEncodingStepsOutOfPlane => UnsignedShort],
    [(Group::Unknown(0x18), 0x9234), SpectroscopyAcquisitionPhaseColumns => UnsignedLong],
    [(Group::Unknown(0x18), 0x9236), CardiacCyclePosition => CodeString],
    [(Group::Unknown(0x18), 0x9239), SpecificAbsorptionRateSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9240), RFEchoTrainLength => UnsignedShort],
    [(Group::Unknown(0x18), 0x9241), GradientEchoTrainLength => UnsignedShort],
    [(Group::Unknown(0x18), 0x9250), ArterialSpinLabelingContrast => CodeString],
    [(Group::Unknown(0x18), 0x9251), MRArterialSpinLabelingSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9252), ASLTechniqueDescription => LongString],
    [(Group::Unknown(0x18), 0x9253), ASLSlabNumber => UnsignedShort],
    [(Group::Unknown(0x18), 0x9254), ASLSlabThickness => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9255), ASLSlabOrientation => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9256), ASLMidSlabPosition => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9257), ASLContext => CodeString],
    [(Group::Unknown(0x18), 0x9258), ASLPulseTrainDuration => UnsignedLong],
    [(Group::Unknown(0x18), 0x9259), ASLCrusherFlag => CodeString],
    [(Group::Unknown(0x18), 0x925a), ASLCrusherFlowLimit => FloatingPoint64],
    [(Group::Unknown(0x18), 0x925b), ASLCrusherDescription => LongString],
    [(Group::Unknown(0x18), 0x925c), ASLBolusCutoffFlag => CodeString],
    [(Group::Unknown(0x18), 0x925d), ASLBolusCutoffTimingSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x925e), ASLBolusCutoffTechnique => LongString],
    [(Group::Unknown(0x18), 0x925f), ASLBolusCutoffDelayTime => UnsignedLong],
    [(Group::Unknown(0x18), 0x9260), ASLSlabSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9295), ChemicalShiftMinimumIntegrationLimitInppm => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9296), ChemicalShiftMaximumIntegrationLimitInppm => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9297), WaterReferenceAcquisition => CodeString],
    [(Group::Unknown(0x18), 0x9298), EchoPeakPosition => IntegerString],
    [(Group::Unknown(0x18), 0x9301), CTAcquisitionTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9302), AcquisitionType => CodeString],
    [(Group::Unknown(0x18), 0x9303), TubeAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9304), CTAcquisitionDetailsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9305), RevolutionTime => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9306), SingleCollimationWidth => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9307), TotalCollimationWidth => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9308), CTTableDynamicsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9309), TableSpeed => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9310), TableFeedPerRotation => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9311), SpiralPitchFactor => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9312), CTGeometrySequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9313), DataCollectionCenterPatient => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9314), CTReconstructionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9315), ReconstructionAlgorithm => CodeString],
    [(Group::Unknown(0x18), 0x9316), ConvolutionKernelGroup => CodeString],
    [(Group::Unknown(0x18), 0x9317), ReconstructionFieldOfView => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x18), 0x9318), ReconstructionTargetCenterPatient => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9319), ReconstructionAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9320), ImageFilter => ShortString],
    [(Group::Unknown(0x18), 0x9321), CTExposureSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9322), ReconstructionPixelSpacing => Repeated<FloatingPoint64, 2>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9323), ExposureModulationType => Delimited<CodeString>],
    /// NOTE: RET (2020a)
    [(Group::Unknown(0x18), 0x9324), EstimatedDoseSaving => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9325), CTXRayDetailsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9326), CTPositionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9327), TablePosition => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9328), ExposureTimeInms => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9329), CTImageFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9330), XRayTubeCurrentInmA => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9332), ExposureInmAs => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9333), ConstantVolumeFlag => CodeString],
    [(Group::Unknown(0x18), 0x9334), FluoroscopyFlag => CodeString],
    [(Group::Unknown(0x18), 0x9335), DistanceSourceToDataCollectionCenter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9337), ContrastBolusAgentNumber => UnsignedShort],
    [(Group::Unknown(0x18), 0x9338), ContrastBolusIngredientCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9340), ContrastAdministrationProfileSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9341), ContrastBolusUsageSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9342), ContrastBolusAgentAdministered => CodeString],
    [(Group::Unknown(0x18), 0x9343), ContrastBolusAgentDetected => CodeString],
    [(Group::Unknown(0x18), 0x9344), ContrastBolusAgentPhase => CodeString],
    [(Group::Unknown(0x18), 0x9345), CTDIvol => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9346), CTDIPhantomTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9351), CalciumScoringMassFactorPatient => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9352), CalciumScoringMassFactorDevice => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x18), 0x9353), EnergyWeightingFactor => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9360), CTAdditionalXRaySourceSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9361), MultienergyCTAcquisition => CodeString],
    [(Group::Unknown(0x18), 0x9362), MultienergyCTAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9363), MultienergyCTProcessingSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9364), MultienergyCTCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9365), MultienergyCTXRaySourceSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9366), XRaySourceIndex => UnsignedShort],
    [(Group::Unknown(0x18), 0x9367), XRaySourceID => UnlimitedCharacters],
    [(Group::Unknown(0x18), 0x9368), MultienergySourceTechnique => CodeString],
    [(Group::Unknown(0x18), 0x9369), SourceStartDateTime => DateTime],
    [(Group::Unknown(0x18), 0x936a), SourceEndDateTime => DateTime],
    [(Group::Unknown(0x18), 0x936b), SwitchingPhaseNumber => UnsignedShort],
    [(Group::Unknown(0x18), 0x936c), SwitchingPhaseNominalDuration => DecimalString],
    [(Group::Unknown(0x18), 0x936d), SwitchingPhaseTransitionDuration => DecimalString],
    [(Group::Unknown(0x18), 0x936e), EffectiveBinEnergy => DecimalString],
    [(Group::Unknown(0x18), 0x936f), MultienergyCTXRayDetectorSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9370), XRayDetectorIndex => UnsignedShort],
    [(Group::Unknown(0x18), 0x9371), XRayDetectorID => UnlimitedCharacters],
    [(Group::Unknown(0x18), 0x9372), MultienergyDetectorType => CodeString],
    [(Group::Unknown(0x18), 0x9373), XRayDetectorLabel => ShortText],
    [(Group::Unknown(0x18), 0x9374), NominalMaxEnergy => DecimalString],
    [(Group::Unknown(0x18), 0x9375), NominalMinEnergy => DecimalString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9376), ReferencedXRayDetectorIndex => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9377), ReferencedXRaySourceIndex => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9378), ReferencedPathIndex => Trailing<UnsignedShort>],
    [(Group::Unknown(0x18), 0x9379), MultienergyCTPathSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x937a), MultienergyCTPathIndex => UnsignedShort],
    [(Group::Unknown(0x18), 0x937b), MultienergyAcquisitionDescription => UnlimitedText],
    [(Group::Unknown(0x18), 0x937c), MonoenergeticEnergyEquivalent => FloatingPoint64],
    [(Group::Unknown(0x18), 0x937d), MaterialCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x937e), DecompositionMethod => CodeString],
    [(Group::Unknown(0x18), 0x937f), DecompositionDescription => UnlimitedText],
    [(Group::Unknown(0x18), 0x9380), DecompositionAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9381), DecompositionMaterialSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9382), MaterialAttenuationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9383), PhotonEnergy => DecimalString],
    [(Group::Unknown(0x18), 0x9384), XRayMassAttenuationCoefficient => DecimalString],
    [(Group::Unknown(0x18), 0x9390), MetalArtifactReductionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9391), MetalArtifactReductionApplied => CodeString],
    [(Group::Unknown(0x18), 0x9392), MetalArtifactReductionAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9401), ProjectionPixelCalibrationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9402), DistanceSourceToIsocenter => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9403), DistanceObjectToTableTop => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9404), ObjectPixelSpacingInCenterOfBeam => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x18), 0x9405), PositionerPositionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9406), TablePositionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9407), CollimatorShapeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9410), PlanesInAcquisition => CodeString],
    [(Group::Unknown(0x18), 0x9412), XAXRFFrameCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9417), FrameAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9420), XRayReceptorType => CodeString],
    [(Group::Unknown(0x18), 0x9423), AcquisitionProtocolName => LongString],
    [(Group::Unknown(0x18), 0x9424), AcquisitionProtocolDescription => LongText],
    [(Group::Unknown(0x18), 0x9425), ContrastBolusIngredientOpaque => CodeString],
    [(Group::Unknown(0x18), 0x9426), DistanceReceptorPlaneToDetectorHousing => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9427), IntensifierActiveShape => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9428), IntensifierActiveDimensions => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x18), 0x9429), PhysicalDetectorSize => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x18), 0x9430), PositionOfIsocenterProjection => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x18), 0x9432), FieldOfViewSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9433), FieldOfViewDescription => LongString],
    [(Group::Unknown(0x18), 0x9434), ExposureControlSensingRegionsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9435), ExposureControlSensingRegionShape => CodeString],
    [(Group::Unknown(0x18), 0x9436), ExposureControlSensingRegionLeftVerticalEdge => SignedShort],
    [(Group::Unknown(0x18), 0x9437), ExposureControlSensingRegionRightVerticalEdge => SignedShort],
    [(Group::Unknown(0x18), 0x9438), ExposureControlSensingRegionUpperHorizontalEdge => SignedShort],
    [(Group::Unknown(0x18), 0x9439), ExposureControlSensingRegionLowerHorizontalEdge => SignedShort],
    [(Group::Unknown(0x18), 0x9440), CenterOfCircularExposureControlSensingRegion => Repeated<SignedShort, 2>],
    [(Group::Unknown(0x18), 0x9441), RadiusOfCircularExposureControlSensingRegion => UnsignedShort],
    /// Multiplicity is 2-n
    [(Group::Unknown(0x18), 0x9442), VerticesOfThePolygonalExposureControlSensingRegion => Trailing<SignedShort>],
    [(Group::Unknown(0x18), 0x9447), ColumnAngulationPatient => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9449), BeamAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9451), FrameDetectorParametersSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9452), CalculatedAnatomyThickness => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9455), CalibrationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9456), ObjectThicknessSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9457), PlaneIdentification => CodeString],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x18), 0x9461), FieldOfViewDimensionsInFloat => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x18), 0x9462), IsocenterReferenceSystemSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9463), PositionerIsocenterPrimaryAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9464), PositionerIsocenterSecondaryAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9465), PositionerIsocenterDetectorRotationAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9466), TableXPositionToIsocenter => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9467), TableYPositionToIsocenter => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9468), TableZPositionToIsocenter => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9469), TableHorizontalRotationAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9470), TableHeadTiltAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9471), TableCradleTiltAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9472), FrameDisplayShutterSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9473), AcquiredImageAreaDoseProduct => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9474), CArmPositionerTabletopRelationship => CodeString],
    [(Group::Unknown(0x18), 0x9476), XRayGeometrySequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9477), IrradiationEventIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9504), XRay3DFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9506), ContributingSourcesSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9507), XRay3DAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9508), PrimaryPositionerScanArc => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9509), SecondaryPositionerScanArc => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9510), PrimaryPositionerScanStartAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9511), SecondaryPositionerScanStartAngle => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9514), PrimaryPositionerIncrement => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9515), SecondaryPositionerIncrement => FloatingPoint32],
    [(Group::Unknown(0x18), 0x9516), StartAcquisitionDateTime => DateTime],
    [(Group::Unknown(0x18), 0x9517), EndAcquisitionDateTime => DateTime],
    [(Group::Unknown(0x18), 0x9518), PrimaryPositionerIncrementSign => SignedShort],
    [(Group::Unknown(0x18), 0x9519), SecondaryPositionerIncrementSign => SignedShort],
    [(Group::Unknown(0x18), 0x9524), ApplicationName => LongString],
    [(Group::Unknown(0x18), 0x9525), ApplicationVersion => LongString],
    [(Group::Unknown(0x18), 0x9526), ApplicationManufacturer => LongString],
    [(Group::Unknown(0x18), 0x9527), AlgorithmType => CodeString],
    [(Group::Unknown(0x18), 0x9528), AlgorithmDescription => LongString],
    [(Group::Unknown(0x18), 0x9530), XRay3DReconstructionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9531), ReconstructionDescription => LongString],
    [(Group::Unknown(0x18), 0x9538), PerProjectionAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9541), DetectorPositionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9542), XRayAcquisitionDoseSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9543), XRaySourceIsocenterPrimaryAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9544), XRaySourceIsocenterSecondaryAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9545), BreastSupportIsocenterPrimaryAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9546), BreastSupportIsocenterSecondaryAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9547), BreastSupportXPositionToIsocenter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9548), BreastSupportYPositionToIsocenter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9549), BreastSupportZPositionToIsocenter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9550), DetectorIsocenterPrimaryAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9551), DetectorIsocenterSecondaryAngle => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9552), DetectorXPositionToIsocenter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9553), DetectorYPositionToIsocenter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9554), DetectorZPositionToIsocenter => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9555), XRayGridSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9556), XRayFilterSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9557), DetectorActiveAreaTLHCPosition => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x18), 0x9558), DetectorActiveAreaOrientation => Repeated<FloatingPoint64, 6>],
    [(Group::Unknown(0x18), 0x9559), PositionerPrimaryAngleDirection => CodeString],
    [(Group::Unknown(0x18), 0x9601), DiffusionBMatrixSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9602), DiffusionBValueXX => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9603), DiffusionBValueXY => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9604), DiffusionBValueXZ => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9605), DiffusionBValueYY => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9606), DiffusionBValueYZ => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9607), DiffusionBValueZZ => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9621), FunctionalMRSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9622), FunctionalSettlingPhaseFramesPresent => CodeString],
    [(Group::Unknown(0x18), 0x9623), FunctionalSyncPulse => DateTime],
    [(Group::Unknown(0x18), 0x9624), SettlingPhaseFrame => CodeString],
    [(Group::Unknown(0x18), 0x9701), DecayCorrectionDateTime => DateTime],
    [(Group::Unknown(0x18), 0x9715), StartDensityThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9716), StartRelativeDensityDifferenceThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9717), StartCardiacTriggerCountThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9718), StartRespiratoryTriggerCountThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9719), TerminationCountsThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9720), TerminationDensityThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9721), TerminationRelativeDensityThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9722), TerminationTimeThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9723), TerminationCardiacTriggerCountThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9724), TerminationRespiratoryTriggerCountThreshold => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9725), DetectorGeometry => CodeString],
    [(Group::Unknown(0x18), 0x9726), TransverseDetectorSeparation => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9727), AxialDetectorDimension => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9729), RadiopharmaceuticalAgentNumber => UnsignedShort],
    [(Group::Unknown(0x18), 0x9732), PETFrameAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9733), PETDetectorMotionDetailsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9734), PETTableDynamicsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9735), PETPositionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9736), PETFrameCorrectionFactorsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9737), RadiopharmaceuticalUsageSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9738), AttenuationCorrectionSource => CodeString],
    [(Group::Unknown(0x18), 0x9739), NumberOfIterations => UnsignedShort],
    [(Group::Unknown(0x18), 0x9740), NumberOfSubsets => UnsignedShort],
    [(Group::Unknown(0x18), 0x9749), PETReconstructionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9751), PETFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9755), TimeOfFlightInformationUsed => CodeString],
    [(Group::Unknown(0x18), 0x9756), ReconstructionType => CodeString],
    [(Group::Unknown(0x18), 0x9758), DecayCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9759), AttenuationCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9760), ScatterCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9761), DeadTimeCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9762), GantryMotionCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9763), PatientMotionCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9764), CountLossNormalizationCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9765), RandomsCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9766), NonUniformRadialSamplingCorrected => CodeString],
    [(Group::Unknown(0x18), 0x9767), SensitivityCalibrated => CodeString],
    [(Group::Unknown(0x18), 0x9768), DetectorNormalizationCorrection => CodeString],
    [(Group::Unknown(0x18), 0x9769), IterativeReconstructionMethod => CodeString],
    [(Group::Unknown(0x18), 0x9770), AttenuationCorrectionTemporalRelationship => CodeString],
    [(Group::Unknown(0x18), 0x9771), PatientPhysiologicalStateSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9772), PatientPhysiologicalStateCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9801), DepthsOfFocus => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x18), 0x9803), ExcludedIntervalsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9804), ExclusionStartDateTime => DateTime],
    [(Group::Unknown(0x18), 0x9805), ExclusionDuration => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9806), USImageDescriptionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9807), ImageDataTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9808), DataType => CodeString],
    [(Group::Unknown(0x18), 0x9809), TransducerScanPatternCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x980b), AliasedDataType => CodeString],
    [(Group::Unknown(0x18), 0x980c), PositionMeasuringDeviceUsed => CodeString],
    [(Group::Unknown(0x18), 0x980d), TransducerGeometryCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x980e), TransducerBeamSteeringCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x980f), TransducerApplicationCodeSequence => ItemSequence],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x18), 0x9810), ZeroVelocityPixelValue => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x18), 0x9821), PhotoacousticExcitationCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9822), ExcitationSpectralWidth => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9823), ExcitationEnergy => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9824), ExcitationPulseDuration => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9825), ExcitationWavelengthSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9826), ExcitationWavelength => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9828), IlluminationTranslationFlag => CodeString],
    [(Group::Unknown(0x18), 0x9829), AcousticCouplingMediumFlag => CodeString],
    [(Group::Unknown(0x18), 0x982a), AcousticCouplingMediumCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x982b), AcousticCouplingMediumTemperature => FloatingPoint64],
    [(Group::Unknown(0x18), 0x982c), TransducerResponseSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x982d), CenterFrequency => FloatingPoint64],
    [(Group::Unknown(0x18), 0x982e), FractionalBandwidth => FloatingPoint64],
    [(Group::Unknown(0x18), 0x982f), LowerCutoffFrequency => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9830), UpperCutoffFrequency => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9831), TransducerTechnologySequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9832), SoundSpeedCorrectionMechanismCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9833), ObjectSoundSpeed => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9834), AcousticCouplingMediumSoundSpeed => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9835), PhotoacousticImageFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9836), ImageDataTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9900), ReferenceLocationLabel => LongString],
    [(Group::Unknown(0x18), 0x9901), ReferenceLocationDescription => UnlimitedText],
    [(Group::Unknown(0x18), 0x9902), ReferenceBasisCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9903), ReferenceGeometryCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9904), OffsetDistance => DecimalString],
    [(Group::Unknown(0x18), 0x9905), OffsetDirection => CodeString],
    [(Group::Unknown(0x18), 0x9906), PotentialScheduledProtocolCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9907), PotentialRequestedProcedureCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9908), PotentialReasonsForProcedure => Delimited<UnlimitedCharacters>],
    [(Group::Unknown(0x18), 0x9909), PotentialReasonsForProcedureCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x990a), PotentialDiagnosticTasks => Delimited<UnlimitedCharacters>],
    [(Group::Unknown(0x18), 0x990b), ContraindicationsCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x990c), ReferencedDefinedProtocolSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x990d), ReferencedPerformedProtocolSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x990e), PredecessorProtocolSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x990f), ProtocolPlanningInformation => UnlimitedText],
    [(Group::Unknown(0x18), 0x9910), ProtocolDesignRationale => UnlimitedText],
    [(Group::Unknown(0x18), 0x9911), PatientSpecificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9912), ModelSpecificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9913), ParametersSpecificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9914), InstructionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9915), InstructionIndex => UnsignedShort],
    [(Group::Unknown(0x18), 0x9916), InstructionText => LongString],
    [(Group::Unknown(0x18), 0x9917), InstructionDescription => UnlimitedText],
    [(Group::Unknown(0x18), 0x9918), InstructionPerformedFlag => CodeString],
    [(Group::Unknown(0x18), 0x9919), InstructionPerformedDateTime => DateTime],
    [(Group::Unknown(0x18), 0x991a), InstructionPerformanceComment => UnlimitedText],
    [(Group::Unknown(0x18), 0x991b), PatientPositioningInstructionSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x991c), PositioningMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x991d), PositioningLandmarkSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x991e), TargetFrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x18), 0x991f), AcquisitionProtocolElementSpecificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9920), AcquisitionProtocolElementSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9921), ProtocolElementNumber => UnsignedShort],
    [(Group::Unknown(0x18), 0x9922), ProtocolElementName => LongString],
    [(Group::Unknown(0x18), 0x9923), ProtocolElementCharacteristicsSummary => UnlimitedText],
    [(Group::Unknown(0x18), 0x9924), ProtocolElementPurpose => UnlimitedText],
    [(Group::Unknown(0x18), 0x9930), AcquisitionMotion => CodeString],
    [(Group::Unknown(0x18), 0x9931), AcquisitionStartLocationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9932), AcquisitionEndLocationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9933), ReconstructionProtocolElementSpecificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9934), ReconstructionProtocolElementSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9935), StorageProtocolElementSpecificationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9936), StorageProtocolElementSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9937), RequestedSeriesDescription => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9938), SourceAcquisitionProtocolElementNumber => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x9939), SourceAcquisitionBeamNumber => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x18), 0x993a), SourceReconstructionProtocolElementNumber => Trailing<UnsignedShort>],
    [(Group::Unknown(0x18), 0x993b), ReconstructionStartLocationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x993c), ReconstructionEndLocationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x993d), ReconstructionAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x993e), ReconstructionTargetCenterLocationSequence => ItemSequence],
    [(Group::Unknown(0x18), 0x9941), ImageFilterDescription => UnlimitedText],
    [(Group::Unknown(0x18), 0x9942), CTDIvolNotificationTrigger => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9943), DLPNotificationTrigger => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9944), AutoKVPSelectionType => CodeString],
    [(Group::Unknown(0x18), 0x9945), AutoKVPUpperBound => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9946), AutoKVPLowerBound => FloatingPoint64],
    [(Group::Unknown(0x18), 0x9947), ProtocolDefinedPatientPosition => CodeString],
    [(Group::Unknown(0x18), 0xa001), ContributingEquipmentSequence => ItemSequence],
    [(Group::Unknown(0x18), 0xa002), ContributionDateTime => DateTime],
    [(Group::Unknown(0x18), 0xa003), ContributionDescription => ShortText],
    [(Group::Unknown(0x20), 0xd), StudyInstanceUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0xe), SeriesInstanceUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0x10), StudyID => ShortString],
    [(Group::Unknown(0x20), 0x11), SeriesNumber => IntegerString],
    [(Group::Unknown(0x20), 0x12), AcquisitionNumber => IntegerString],
    [(Group::Unknown(0x20), 0x13), InstanceNumber => IntegerString],
    /// NOTE: RET (1993)
    [(Group::Unknown(0x20), 0x14), IsotopeNumber => IntegerString],
    /// NOTE: RET (1993)
    [(Group::Unknown(0x20), 0x15), PhaseNumber => IntegerString],
    /// NOTE: RET (1993)
    [(Group::Unknown(0x20), 0x16), IntervalNumber => IntegerString],
    /// NOTE: RET (1993)
    [(Group::Unknown(0x20), 0x17), TimeSlotNumber => IntegerString],
    /// NOTE: RET (1993)
    [(Group::Unknown(0x20), 0x18), AngleNumber => IntegerString],
    [(Group::Unknown(0x20), 0x19), ItemNumber => IntegerString],
    [(Group::Unknown(0x20), 0x20), PatientOrientation => Delimited<CodeString>],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x20), 0x22), OverlayNumber => IntegerString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x20), 0x24), CurveNumber => IntegerString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x20), 0x26), LUTNumber => IntegerString],
    [(Group::Unknown(0x20), 0x27), PyramidLabel => LongString],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x30), ImagePosition => Delimited<DecimalString>],
    [(Group::Unknown(0x20), 0x32), ImagePositionPatient => Delimited<DecimalString>],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x35), ImageOrientation => Delimited<DecimalString>],
    [(Group::Unknown(0x20), 0x37), ImageOrientationPatient => Delimited<DecimalString>],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x50), Location => DecimalString],
    [(Group::Unknown(0x20), 0x52), FrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0x60), Laterality => CodeString],
    [(Group::Unknown(0x20), 0x62), ImageLaterality => CodeString],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x70), ImageGeometryType => LongString],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), 0x80), MaskingImage => Delimited<CodeString>],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x20), 0xaa), ReportNumber => IntegerString],
    [(Group::Unknown(0x20), 0x100), TemporalPositionIdentifier => IntegerString],
    [(Group::Unknown(0x20), 0x105), NumberOfTemporalPositions => IntegerString],
    [(Group::Unknown(0x20), 0x110), TemporalResolution => DecimalString],
    [(Group::Unknown(0x20), 0x200), SynchronizationFrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0x242), SOPInstanceUIDOfConcatenationSource => UniqueIdentifier],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x20), 0x1000), SeriesInStudy => IntegerString],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x1001), AcquisitionsInSeries => IntegerString],
    [(Group::Unknown(0x20), 0x1002), ImagesInAcquisition => IntegerString],
    /// NOTE: RET (2006)
    [(Group::Unknown(0x20), 0x1003), ImagesInSeries => IntegerString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x20), 0x1004), AcquisitionsInStudy => IntegerString],
    /// NOTE: RET (2006)
    [(Group::Unknown(0x20), 0x1005), ImagesInStudy => IntegerString],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), 0x1020), Reference => Delimited<LongString>],
    [(Group::Unknown(0x20), 0x103f), TargetPositionReferenceIndicator => LongString],
    [(Group::Unknown(0x20), 0x1040), PositionReferenceIndicator => LongString],
    [(Group::Unknown(0x20), 0x1041), SliceLocation => DecimalString],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), 0x1070), OtherStudyNumbers => Delimited<IntegerString>],
    [(Group::Unknown(0x20), 0x1200), NumberOfPatientRelatedStudies => IntegerString],
    [(Group::Unknown(0x20), 0x1202), NumberOfPatientRelatedSeries => IntegerString],
    [(Group::Unknown(0x20), 0x1204), NumberOfPatientRelatedInstances => IntegerString],
    [(Group::Unknown(0x20), 0x1206), NumberOfStudyRelatedSeries => IntegerString],
    [(Group::Unknown(0x20), 0x1208), NumberOfStudyRelatedInstances => IntegerString],
    [(Group::Unknown(0x20), 0x1209), NumberOfSeriesRelatedInstances => IntegerString],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), @<tag> 0x3100..=0x31ff), SourceImageIDs => Delimited<CodeString>],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x3401), ModifyingDeviceID => CodeString],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x3402), ModifiedImageID => CodeString],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x3403), ModifiedImageDate => Date],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x3404), ModifyingDeviceManufacturer => LongString],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x3405), ModifiedImageTime => Time],
    /// NOTE: RET
    [(Group::Unknown(0x20), 0x3406), ModifiedImageDescription => LongString],
    [(Group::Unknown(0x20), 0x4000), ImageComments => LongText],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), 0x5000), OriginalImageIdentification => Trailing<AttributeTag>],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), 0x5002), OriginalImageIdentificationNomenclature => Delimited<LongString>],
    [(Group::Unknown(0x20), 0x9056), StackID => ShortString],
    [(Group::Unknown(0x20), 0x9057), InStackPositionNumber => UnsignedLong],
    [(Group::Unknown(0x20), 0x9071), FrameAnatomySequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9072), FrameLaterality => CodeString],
    [(Group::Unknown(0x20), 0x9111), FrameContentSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9113), PlanePositionSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9116), PlaneOrientationSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9128), TemporalPositionIndex => UnsignedLong],
    [(Group::Unknown(0x20), 0x9153), NominalCardiacTriggerDelayTime => FloatingPoint64],
    [(Group::Unknown(0x20), 0x9154), NominalCardiacTriggerTimePriorToRPeak => FloatingPoint32],
    [(Group::Unknown(0x20), 0x9155), ActualCardiacTriggerTimePriorToRPeak => FloatingPoint32],
    [(Group::Unknown(0x20), 0x9156), FrameAcquisitionNumber => UnsignedShort],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), 0x9157), DimensionIndexValues => Trailing<UnsignedLong>],
    [(Group::Unknown(0x20), 0x9158), FrameComments => LongText],
    [(Group::Unknown(0x20), 0x9161), ConcatenationUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0x9162), InConcatenationNumber => UnsignedShort],
    [(Group::Unknown(0x20), 0x9163), InConcatenationTotalNumber => UnsignedShort],
    [(Group::Unknown(0x20), 0x9164), DimensionOrganizationUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0x9165), DimensionIndexPointer => AttributeTag],
    [(Group::Unknown(0x20), 0x9167), FunctionalGroupPointer => AttributeTag],
    [(Group::Unknown(0x20), 0x9168), TotalNumberOfFramesInConcatenation => UnsignedLong],
    [(Group::Unknown(0x20), 0x9170), UnassignedSharedConvertedAttributesSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9171), UnassignedPerFrameConvertedAttributesSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9172), ConversionSourceAttributesSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9213), DimensionIndexPrivateCreator => LongString],
    [(Group::Unknown(0x20), 0x9221), DimensionOrganizationSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9222), DimensionIndexSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9228), ConcatenationFrameOffsetNumber => UnsignedLong],
    [(Group::Unknown(0x20), 0x9238), FunctionalGroupPrivateCreator => LongString],
    [(Group::Unknown(0x20), 0x9241), NominalPercentageOfCardiacPhase => FloatingPoint32],
    [(Group::Unknown(0x20), 0x9245), NominalPercentageOfRespiratoryPhase => FloatingPoint32],
    [(Group::Unknown(0x20), 0x9246), StartingRespiratoryAmplitude => FloatingPoint32],
    [(Group::Unknown(0x20), 0x9247), StartingRespiratoryPhase => CodeString],
    [(Group::Unknown(0x20), 0x9248), EndingRespiratoryAmplitude => FloatingPoint32],
    [(Group::Unknown(0x20), 0x9249), EndingRespiratoryPhase => CodeString],
    [(Group::Unknown(0x20), 0x9250), RespiratoryTriggerType => CodeString],
    [(Group::Unknown(0x20), 0x9251), RRIntervalTimeNominal => FloatingPoint64],
    [(Group::Unknown(0x20), 0x9252), ActualCardiacTriggerDelayTime => FloatingPoint64],
    [(Group::Unknown(0x20), 0x9253), RespiratorySynchronizationSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9254), RespiratoryIntervalTime => FloatingPoint64],
    [(Group::Unknown(0x20), 0x9255), NominalRespiratoryTriggerDelayTime => FloatingPoint64],
    [(Group::Unknown(0x20), 0x9256), RespiratoryTriggerDelayThreshold => FloatingPoint64],
    [(Group::Unknown(0x20), 0x9257), ActualRespiratoryTriggerDelayTime => FloatingPoint64],
    [(Group::Unknown(0x20), 0x9301), ImagePositionVolume => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x20), 0x9302), ImageOrientationVolume => Repeated<FloatingPoint64, 6>],
    [(Group::Unknown(0x20), 0x9307), UltrasoundAcquisitionGeometry => CodeString],
    [(Group::Unknown(0x20), 0x9308), ApexPosition => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x20), 0x9309), VolumeToTransducerMappingMatrix => Repeated<FloatingPoint64, 16>],
    [(Group::Unknown(0x20), 0x930a), VolumeToTableMappingMatrix => Repeated<FloatingPoint64, 16>],
    [(Group::Unknown(0x20), 0x930b), VolumeToTransducerRelationship => CodeString],
    [(Group::Unknown(0x20), 0x930c), PatientFrameOfReferenceSource => CodeString],
    [(Group::Unknown(0x20), 0x930d), TemporalPositionTimeOffset => FloatingPoint64],
    [(Group::Unknown(0x20), 0x930e), PlanePositionVolumeSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x930f), PlaneOrientationVolumeSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9310), TemporalPositionSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9311), DimensionOrganizationType => CodeString],
    [(Group::Unknown(0x20), 0x9312), VolumeFrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0x9313), TableFrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x20), 0x9421), DimensionDescriptionLabel => LongString],
    [(Group::Unknown(0x20), 0x9450), PatientOrientationInFrameSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9453), FrameLabel => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x20), 0x9518), AcquisitionIndex => Trailing<UnsignedShort>],
    [(Group::Unknown(0x20), 0x9529), ContributingSOPInstancesReferenceSequence => ItemSequence],
    [(Group::Unknown(0x20), 0x9536), ReconstructionIndex => UnsignedShort],
    [(Group::Unknown(0x22), 0x1), LightPathFilterPassThroughWavelength => UnsignedShort],
    [(Group::Unknown(0x22), 0x2), LightPathFilterPassBand => Repeated<UnsignedShort, 2>],
    [(Group::Unknown(0x22), 0x3), ImagePathFilterPassThroughWavelength => UnsignedShort],
    [(Group::Unknown(0x22), 0x4), ImagePathFilterPassBand => Repeated<UnsignedShort, 2>],
    [(Group::Unknown(0x22), 0x5), PatientEyeMovementCommanded => CodeString],
    [(Group::Unknown(0x22), 0x6), PatientEyeMovementCommandCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x7), SphericalLensPower => FloatingPoint32],
    [(Group::Unknown(0x22), 0x8), CylinderLensPower => FloatingPoint32],
    [(Group::Unknown(0x22), 0x9), CylinderAxis => FloatingPoint32],
    [(Group::Unknown(0x22), 0xa), EmmetropicMagnification => FloatingPoint32],
    [(Group::Unknown(0x22), 0xb), IntraOcularPressure => FloatingPoint32],
    [(Group::Unknown(0x22), 0xc), HorizontalFieldOfView => FloatingPoint32],
    [(Group::Unknown(0x22), 0xd), PupilDilated => CodeString],
    [(Group::Unknown(0x22), 0xe), DegreeOfDilation => FloatingPoint32],
    [(Group::Unknown(0x22), 0xf), VertexDistance => FloatingPoint64],
    [(Group::Unknown(0x22), 0x10), StereoBaselineAngle => FloatingPoint32],
    [(Group::Unknown(0x22), 0x11), StereoBaselineDisplacement => FloatingPoint32],
    [(Group::Unknown(0x22), 0x12), StereoHorizontalPixelOffset => FloatingPoint32],
    [(Group::Unknown(0x22), 0x13), StereoVerticalPixelOffset => FloatingPoint32],
    [(Group::Unknown(0x22), 0x14), StereoRotation => FloatingPoint32],
    [(Group::Unknown(0x22), 0x15), AcquisitionDeviceTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x16), IlluminationTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x17), LightPathFilterTypeStackCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x18), ImagePathFilterTypeStackCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x19), LensesCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1a), ChannelDescriptionCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1b), RefractiveStateSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1c), MydriaticAgentCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1d), RelativeImagePositionCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1e), CameraAngleOfView => FloatingPoint32],
    [(Group::Unknown(0x22), 0x20), StereoPairsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x21), LeftImageSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x22), RightImageSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x28), StereoPairsPresent => CodeString],
    [(Group::Unknown(0x22), 0x30), AxialLengthOfTheEye => FloatingPoint32],
    [(Group::Unknown(0x22), 0x31), OphthalmicFrameLocationSequence => ItemSequence],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x22), 0x32), ReferenceCoordinates => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x22), 0x35), DepthSpatialResolution => FloatingPoint32],
    [(Group::Unknown(0x22), 0x36), MaximumDepthDistortion => FloatingPoint32],
    [(Group::Unknown(0x22), 0x37), AlongScanSpatialResolution => FloatingPoint32],
    [(Group::Unknown(0x22), 0x38), MaximumAlongScanDistortion => FloatingPoint32],
    [(Group::Unknown(0x22), 0x39), OphthalmicImageOrientation => CodeString],
    [(Group::Unknown(0x22), 0x41), DepthOfTransverseImage => FloatingPoint32],
    [(Group::Unknown(0x22), 0x42), MydriaticAgentConcentrationUnitsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x48), AcrossScanSpatialResolution => FloatingPoint32],
    [(Group::Unknown(0x22), 0x49), MaximumAcrossScanDistortion => FloatingPoint32],
    [(Group::Unknown(0x22), 0x4e), MydriaticAgentConcentration => DecimalString],
    [(Group::Unknown(0x22), 0x55), IlluminationWaveLength => FloatingPoint32],
    [(Group::Unknown(0x22), 0x56), IlluminationPower => FloatingPoint32],
    [(Group::Unknown(0x22), 0x57), IlluminationBandwidth => FloatingPoint32],
    [(Group::Unknown(0x22), 0x58), MydriaticAgentSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1007), OphthalmicAxialMeasurementsRightEyeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1008), OphthalmicAxialMeasurementsLeftEyeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1009), OphthalmicAxialMeasurementsDeviceType => CodeString],
    [(Group::Unknown(0x22), 0x1010), OphthalmicAxialLengthMeasurementsType => CodeString],
    [(Group::Unknown(0x22), 0x1012), OphthalmicAxialLengthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1019), OphthalmicAxialLength => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1024), LensStatusCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1025), VitreousStatusCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1028), IOLFormulaCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1029), IOLFormulaDetail => LongString],
    [(Group::Unknown(0x22), 0x1033), KeratometerIndex => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1035), SourceOfOphthalmicAxialLengthCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1036), SourceOfCornealSizeDataCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1037), TargetRefraction => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1039), RefractiveProcedureOccurred => CodeString],
    [(Group::Unknown(0x22), 0x1040), RefractiveSurgeryTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1044), OphthalmicUltrasoundMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1045), SurgicallyInducedAstigmatismSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1046), TypeOfOpticalCorrection => CodeString],
    [(Group::Unknown(0x22), 0x1047), ToricIOLPowerSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1048), PredictedToricErrorSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1049), PreSelectedForImplantation => CodeString],
    [(Group::Unknown(0x22), 0x104a), ToricIOLPowerForExactEmmetropiaSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x104b), ToricIOLPowerForExactTargetRefractionSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1050), OphthalmicAxialLengthMeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1053), IOLPower => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1054), PredictedRefractiveError => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1059), OphthalmicAxialLengthVelocity => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1065), LensStatusDescription => LongString],
    [(Group::Unknown(0x22), 0x1066), VitreousStatusDescription => LongString],
    [(Group::Unknown(0x22), 0x1090), IOLPowerSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1092), LensConstantSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1093), IOLManufacturer => LongString],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x22), 0x1094), LensConstantDescription => LongString],
    [(Group::Unknown(0x22), 0x1095), ImplantName => LongString],
    [(Group::Unknown(0x22), 0x1096), KeratometryMeasurementTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1097), ImplantPartNumber => LongString],
    [(Group::Unknown(0x22), 0x1100), ReferencedOphthalmicAxialMeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1101), OphthalmicAxialLengthMeasurementsSegmentNameCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1103), RefractiveErrorBeforeRefractiveSurgeryCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1121), IOLPowerForExactEmmetropia => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1122), IOLPowerForExactTargetRefraction => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1125), AnteriorChamberDepthDefinitionCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1127), LensThicknessSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1128), AnteriorChamberDepthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x112a), CalculationCommentSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x112b), CalculationCommentType => CodeString],
    [(Group::Unknown(0x22), 0x112c), CalculationComment => LongText],
    [(Group::Unknown(0x22), 0x1130), LensThickness => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1131), AnteriorChamberDepth => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1132), SourceOfLensThicknessDataCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1133), SourceOfAnteriorChamberDepthDataCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1134), SourceOfRefractiveMeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1135), SourceOfRefractiveMeasurementsCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1140), OphthalmicAxialLengthMeasurementModified => CodeString],
    [(Group::Unknown(0x22), 0x1150), OphthalmicAxialLengthDataSourceCodeSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x22), 0x1153), OphthalmicAxialLengthAcquisitionMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1155), SignalToNoiseRatio => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1159), OphthalmicAxialLengthDataSourceDescription => LongString],
    [(Group::Unknown(0x22), 0x1210), OphthalmicAxialLengthMeasurementsTotalLengthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1211), OphthalmicAxialLengthMeasurementsSegmentalLengthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1212), OphthalmicAxialLengthMeasurementsLengthSummationSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1220), UltrasoundOphthalmicAxialLengthMeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1225), OpticalOphthalmicAxialLengthMeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1230), UltrasoundSelectedOphthalmicAxialLengthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1250), OphthalmicAxialLengthSelectionMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1255), OpticalSelectedOphthalmicAxialLengthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1257), SelectedSegmentalOphthalmicAxialLengthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1260), SelectedTotalOphthalmicAxialLengthSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1262), OphthalmicAxialLengthQualityMetricSequence => ItemSequence],
    /// NOTE: RET
    [(Group::Unknown(0x22), 0x1265), OphthalmicAxialLengthQualityMetricTypeCodeSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x22), 0x1273), OphthalmicAxialLengthQualityMetricTypeDescription => LongString],
    [(Group::Unknown(0x22), 0x1300), IntraocularLensCalculationsRightEyeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1310), IntraocularLensCalculationsLeftEyeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1330), ReferencedOphthalmicAxialLengthMeasurementQCImageSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1415), OphthalmicMappingDeviceType => CodeString],
    [(Group::Unknown(0x22), 0x1420), AcquisitionMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1423), AcquisitionMethodAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1436), OphthalmicThicknessMapTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1443), OphthalmicThicknessMappingNormalsSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1445), RetinalThicknessDefinitionCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1450), PixelValueMappingToCodedConceptSequence => ItemSequence],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x22), 0x1452), MappedPixelValue => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x22), 0x1454), PixelValueMappingExplanation => LongString],
    [(Group::Unknown(0x22), 0x1458), OphthalmicThicknessMapQualityThresholdSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1460), OphthalmicThicknessMapThresholdQualityRating => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1463), AnatomicStructureReferencePoint => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x22), 0x1465), RegistrationToLocalizerSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1466), RegisteredLocalizerUnits => CodeString],
    [(Group::Unknown(0x22), 0x1467), RegisteredLocalizerTopLeftHandCorner => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x22), 0x1468), RegisteredLocalizerBottomRightHandCorner => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x22), 0x1470), OphthalmicThicknessMapQualityRatingSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1472), RelevantOPTAttributesSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1512), TransformationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1513), TransformationAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1515), OphthalmicAxialLengthMethod => CodeString],
    [(Group::Unknown(0x22), 0x1517), OphthalmicFOV => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1518), TwoDimensionalToThreeDimensionalMapSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1525), WideFieldOphthalmicPhotographyQualityRatingSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1526), WideFieldOphthalmicPhotographyQualityThresholdSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1527), WideFieldOphthalmicPhotographyThresholdQualityRating => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1528), XCoordinatesCenterPixelViewAngle => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1529), YCoordinatesCenterPixelViewAngle => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1530), NumberOfMapPoints => UnsignedLong],
    [(Group::Unknown(0x22), 0x1531), TwoDimensionalToThreeDimensionalMapData => OtherFloat],
    [(Group::Unknown(0x22), 0x1612), DerivationAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1615), OphthalmicImageTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1616), OphthalmicImageTypeDescription => LongString],
    [(Group::Unknown(0x22), 0x1618), ScanPatternTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1620), ReferencedSurfaceMeshIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1622), OphthalmicVolumetricPropertiesFlag => CodeString],
    [(Group::Unknown(0x22), 0x1623), OphthalmicAnatomicReferencePointFrameCoordinate => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1624), OphthalmicAnatomicReferencePointXCoordinate => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1626), OphthalmicAnatomicReferencePointYCoordinate => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1627), OphthalmicEnFaceVolumeDescriptorSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1628), OphthalmicEnFaceImageQualityRatingSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1629), OphthalmicEnFaceVolumeDescriptorScope => CodeString],
    [(Group::Unknown(0x22), 0x1630), QualityThreshold => DecimalString],
    [(Group::Unknown(0x22), 0x1632), OphthalmicAnatomicReferencePointSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1633), OphthalmicAnatomicReferencePointLocalizationType => CodeString],
    [(Group::Unknown(0x22), 0x1634), PrimaryAnatomicStructureItemIndex => IntegerString],
    [(Group::Unknown(0x22), 0x1640), OCTBscanAnalysisAcquisitionParametersSequence => ItemSequence],
    [(Group::Unknown(0x22), 0x1642), NumberOfBscansPerFrame => UnsignedLong],
    [(Group::Unknown(0x22), 0x1643), BscanSlabThickness => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1644), DistanceBetweenBscanSlabs => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1645), BscanCycleTime => FloatingPoint32],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x22), 0x1646), BscanCycleTimeVector => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x22), 0x1649), AscanRate => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1650), BscanRate => FloatingPoint32],
    [(Group::Unknown(0x22), 0x1658), SurfaceMeshZPixelOffset => UnsignedLong],
    [(Group::Unknown(0x24), 0x10), VisualFieldHorizontalExtent => FloatingPoint32],
    [(Group::Unknown(0x24), 0x11), VisualFieldVerticalExtent => FloatingPoint32],
    [(Group::Unknown(0x24), 0x12), VisualFieldShape => CodeString],
    [(Group::Unknown(0x24), 0x16), ScreeningTestModeCodeSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x18), MaximumStimulusLuminance => FloatingPoint32],
    [(Group::Unknown(0x24), 0x20), BackgroundLuminance => FloatingPoint32],
    [(Group::Unknown(0x24), 0x21), StimulusColorCodeSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x24), BackgroundIlluminationColorCodeSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x25), StimulusArea => FloatingPoint32],
    [(Group::Unknown(0x24), 0x28), StimulusPresentationTime => FloatingPoint32],
    [(Group::Unknown(0x24), 0x32), FixationSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x33), FixationMonitoringCodeSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x34), VisualFieldCatchTrialSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x35), FixationCheckedQuantity => UnsignedShort],
    [(Group::Unknown(0x24), 0x36), PatientNotProperlyFixatedQuantity => UnsignedShort],
    [(Group::Unknown(0x24), 0x37), PresentedVisualStimuliDataFlag => CodeString],
    [(Group::Unknown(0x24), 0x38), NumberOfVisualStimuli => UnsignedShort],
    [(Group::Unknown(0x24), 0x39), ExcessiveFixationLossesDataFlag => CodeString],
    [(Group::Unknown(0x24), 0x40), ExcessiveFixationLosses => CodeString],
    [(Group::Unknown(0x24), 0x42), StimuliRetestingQuantity => UnsignedShort],
    [(Group::Unknown(0x24), 0x44), CommentsOnPatientPerformanceOfVisualField => LongText],
    [(Group::Unknown(0x24), 0x45), FalseNegativesEstimateFlag => CodeString],
    [(Group::Unknown(0x24), 0x46), FalseNegativesEstimate => FloatingPoint32],
    [(Group::Unknown(0x24), 0x48), NegativeCatchTrialsQuantity => UnsignedShort],
    [(Group::Unknown(0x24), 0x50), FalseNegativesQuantity => UnsignedShort],
    [(Group::Unknown(0x24), 0x51), ExcessiveFalseNegativesDataFlag => CodeString],
    [(Group::Unknown(0x24), 0x52), ExcessiveFalseNegatives => CodeString],
    [(Group::Unknown(0x24), 0x53), FalsePositivesEstimateFlag => CodeString],
    [(Group::Unknown(0x24), 0x54), FalsePositivesEstimate => FloatingPoint32],
    [(Group::Unknown(0x24), 0x55), CatchTrialsDataFlag => CodeString],
    [(Group::Unknown(0x24), 0x56), PositiveCatchTrialsQuantity => UnsignedShort],
    [(Group::Unknown(0x24), 0x57), TestPointNormalsDataFlag => CodeString],
    [(Group::Unknown(0x24), 0x58), TestPointNormalsSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x59), GlobalDeviationProbabilityNormalsFlag => CodeString],
    [(Group::Unknown(0x24), 0x60), FalsePositivesQuantity => UnsignedShort],
    [(Group::Unknown(0x24), 0x61), ExcessiveFalsePositivesDataFlag => CodeString],
    [(Group::Unknown(0x24), 0x62), ExcessiveFalsePositives => CodeString],
    [(Group::Unknown(0x24), 0x63), VisualFieldTestNormalsFlag => CodeString],
    [(Group::Unknown(0x24), 0x64), ResultsNormalsSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x65), AgeCorrectedSensitivityDeviationAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x66), GlobalDeviationFromNormal => FloatingPoint32],
    [(Group::Unknown(0x24), 0x67), GeneralizedDefectSensitivityDeviationAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x68), LocalizedDeviationFromNormal => FloatingPoint32],
    [(Group::Unknown(0x24), 0x69), PatientReliabilityIndicator => LongString],
    [(Group::Unknown(0x24), 0x70), VisualFieldMeanSensitivity => FloatingPoint32],
    [(Group::Unknown(0x24), 0x71), GlobalDeviationProbability => FloatingPoint32],
    [(Group::Unknown(0x24), 0x72), LocalDeviationProbabilityNormalsFlag => CodeString],
    [(Group::Unknown(0x24), 0x73), LocalizedDeviationProbability => FloatingPoint32],
    [(Group::Unknown(0x24), 0x74), ShortTermFluctuationCalculated => CodeString],
    [(Group::Unknown(0x24), 0x75), ShortTermFluctuation => FloatingPoint32],
    [(Group::Unknown(0x24), 0x76), ShortTermFluctuationProbabilityCalculated => CodeString],
    [(Group::Unknown(0x24), 0x77), ShortTermFluctuationProbability => FloatingPoint32],
    [(Group::Unknown(0x24), 0x78), CorrectedLocalizedDeviationFromNormalCalculated => CodeString],
    [(Group::Unknown(0x24), 0x79), CorrectedLocalizedDeviationFromNormal => FloatingPoint32],
    [(Group::Unknown(0x24), 0x80), CorrectedLocalizedDeviationFromNormalProbabilityCalculated => CodeString],
    [(Group::Unknown(0x24), 0x81), CorrectedLocalizedDeviationFromNormalProbability => FloatingPoint32],
    [(Group::Unknown(0x24), 0x83), GlobalDeviationProbabilitySequence => ItemSequence],
    [(Group::Unknown(0x24), 0x85), LocalizedDeviationProbabilitySequence => ItemSequence],
    [(Group::Unknown(0x24), 0x86), FovealSensitivityMeasured => CodeString],
    [(Group::Unknown(0x24), 0x87), FovealSensitivity => FloatingPoint32],
    [(Group::Unknown(0x24), 0x88), VisualFieldTestDuration => FloatingPoint32],
    [(Group::Unknown(0x24), 0x89), VisualFieldTestPointSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x90), VisualFieldTestPointXCoordinate => FloatingPoint32],
    [(Group::Unknown(0x24), 0x91), VisualFieldTestPointYCoordinate => FloatingPoint32],
    [(Group::Unknown(0x24), 0x92), AgeCorrectedSensitivityDeviationValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x93), StimulusResults => CodeString],
    [(Group::Unknown(0x24), 0x94), SensitivityValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x95), RetestStimulusSeen => CodeString],
    [(Group::Unknown(0x24), 0x96), RetestSensitivityValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x97), VisualFieldTestPointNormalsSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x98), QuantifiedDefect => FloatingPoint32],
    [(Group::Unknown(0x24), 0x100), AgeCorrectedSensitivityDeviationProbabilityValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x102), GeneralizedDefectCorrectedSensitivityDeviationFlag => CodeString],
    [(Group::Unknown(0x24), 0x103), GeneralizedDefectCorrectedSensitivityDeviationValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x104), GeneralizedDefectCorrectedSensitivityDeviationProbabilityValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x105), MinimumSensitivityValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x106), BlindSpotLocalized => CodeString],
    [(Group::Unknown(0x24), 0x107), BlindSpotXCoordinate => FloatingPoint32],
    [(Group::Unknown(0x24), 0x108), BlindSpotYCoordinate => FloatingPoint32],
    [(Group::Unknown(0x24), 0x110), VisualAcuityMeasurementSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x112), RefractiveParametersUsedOnPatientSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x113), MeasurementLaterality => CodeString],
    [(Group::Unknown(0x24), 0x114), OphthalmicPatientClinicalInformationLeftEyeSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x115), OphthalmicPatientClinicalInformationRightEyeSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x117), FovealPointNormativeDataFlag => CodeString],
    [(Group::Unknown(0x24), 0x118), FovealPointProbabilityValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x120), ScreeningBaselineMeasured => CodeString],
    [(Group::Unknown(0x24), 0x122), ScreeningBaselineMeasuredSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x124), ScreeningBaselineType => CodeString],
    [(Group::Unknown(0x24), 0x126), ScreeningBaselineValue => FloatingPoint32],
    [(Group::Unknown(0x24), 0x202), AlgorithmSource => LongString],
    [(Group::Unknown(0x24), 0x306), DataSetName => LongString],
    [(Group::Unknown(0x24), 0x307), DataSetVersion => LongString],
    [(Group::Unknown(0x24), 0x308), DataSetSource => LongString],
    [(Group::Unknown(0x24), 0x309), DataSetDescription => LongString],
    [(Group::Unknown(0x24), 0x317), VisualFieldTestReliabilityGlobalIndexSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x320), VisualFieldGlobalResultsIndexSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x325), DataObservationSequence => ItemSequence],
    [(Group::Unknown(0x24), 0x338), IndexNormalsFlag => CodeString],
    [(Group::Unknown(0x24), 0x341), IndexProbability => FloatingPoint32],
    [(Group::Unknown(0x24), 0x344), IndexProbabilitySequence => ItemSequence],
    [(Group::Unknown(0x28), 0x2), SamplesPerPixel => UnsignedShort],
    [(Group::Unknown(0x28), 0x3), SamplesPerPixelUsed => UnsignedShort],
    [(Group::Unknown(0x28), 0x4), PhotometricInterpretation => CodeString],
    /// NOTE: RET
    [(Group::Unknown(0x28), 0x5), ImageDimensions => UnsignedShort],
    [(Group::Unknown(0x28), 0x6), PlanarConfiguration => UnsignedShort],
    [(Group::Unknown(0x28), 0x8), NumberOfFrames => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x9), FrameIncrementPointer => Trailing<AttributeTag>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0xa), FrameDimensionPointer => Trailing<AttributeTag>],
    [(Group::Unknown(0x28), 0x10), Rows => UnsignedShort],
    [(Group::Unknown(0x28), 0x11), Columns => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x12), Planes => UnsignedShort],
    [(Group::Unknown(0x28), 0x14), UltrasoundColorDataPresent => UnsignedShort],
    [(Group::Unknown(0x28), 0x30), PixelSpacing => Delimited<DecimalString>],
    [(Group::Unknown(0x28), 0x31), ZoomFactor => Delimited<DecimalString>],
    [(Group::Unknown(0x28), 0x32), ZoomCenter => Delimited<DecimalString>],
    [(Group::Unknown(0x28), 0x34), PixelAspectRatio => Delimited<IntegerString>],
    /// NOTE: RET
    [(Group::Unknown(0x28), 0x40), ImageFormat => CodeString],
    /// NOTE: RET
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x50), ManipulatedImage => Delimited<LongString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x51), CorrectedImage => Delimited<CodeString>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x5f), CompressionRecognitionCode => LongString],
    /// NOTE: RET
    [(Group::Unknown(0x28), 0x60), CompressionCode => CodeString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x61), CompressionOriginator => ShortString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x62), CompressionLabel => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x63), CompressionDescription => ShortString],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x65), CompressionSequence => Delimited<CodeString>],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x66), CompressionStepPointers => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x68), RepeatInterval => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x69), BitsGrouped => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x70), PerimeterTable => Trailing<UnsignedShort>],
    /// NOTE: RET (2007)
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x71), PerimeterValue => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x80), PredictorRows => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x81), PredictorColumns => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x82), PredictorConstants => Trailing<UnsignedShort>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x90), BlockedPixels => CodeString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x91), BlockRows => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x92), BlockColumns => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x93), RowOverlap => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x94), ColumnOverlap => UnsignedShort],
    [(Group::Unknown(0x28), 0x100), BitsAllocated => UnsignedShort],
    [(Group::Unknown(0x28), 0x101), BitsStored => UnsignedShort],
    [(Group::Unknown(0x28), 0x102), HighBit => UnsignedShort],
    [(Group::Unknown(0x28), 0x103), PixelRepresentation => UnsignedShort],
    /// NOTE: RET
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x104), SmallestValidPixelValue => MaybeSequenced<UnknownValue>],
    /// NOTE: RET
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x105), LargestValidPixelValue => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x106), SmallestImagePixelValue => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x107), LargestImagePixelValue => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x108), SmallestPixelValueInSeries => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x109), LargestPixelValueInSeries => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2007)
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x110), SmallestImagePixelValueInPlane => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2007)
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x111), LargestImagePixelValueInPlane => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x120), PixelPaddingValue => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x28), 0x121), PixelPaddingRangeLimit => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x28), 0x122), FloatPixelPaddingValue => FloatingPoint32],
    [(Group::Unknown(0x28), 0x123), DoubleFloatPixelPaddingValue => FloatingPoint64],
    [(Group::Unknown(0x28), 0x124), FloatPixelPaddingRangeLimit => FloatingPoint32],
    [(Group::Unknown(0x28), 0x125), DoubleFloatPixelPaddingRangeLimit => FloatingPoint64],
    /// NOTE: RET
    [(Group::Unknown(0x28), 0x200), ImageLocation => UnsignedShort],
    [(Group::Unknown(0x28), 0x300), QualityControlImage => CodeString],
    [(Group::Unknown(0x28), 0x301), BurnedInAnnotation => CodeString],
    [(Group::Unknown(0x28), 0x302), RecognizableVisualFeatures => CodeString],
    [(Group::Unknown(0x28), 0x303), LongitudinalTemporalInformationModified => CodeString],
    [(Group::Unknown(0x28), 0x304), ReferencedColorPaletteInstanceUID => UniqueIdentifier],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x400), TransformLabel => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x401), TransformVersionNumber => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x402), NumberOfTransformSteps => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x403), SequenceOfCompressedData => Delimited<LongString>],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x404), DetailsOfCoefficients => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), @<tag> 0x400..=0x4f0), RowsForNthOrderCoefficients => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), @<tag> 0x401..=0x4f1), ColumnsForNthOrderCoefficients => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), @<tag> 0x402..=0x4f2), CoefficientCoding => Delimited<LongString>],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), @<tag> 0x403..=0x4f3), CoefficientCodingPointers => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x700), DCTLabel => LongString],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x701), DataBlockDescription => Delimited<CodeString>],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x702), DataBlock => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x710), NormalizationFactorFormat => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x720), ZonalMapNumberFormat => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x721), ZonalMapLocation => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x722), ZonalMapFormat => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x730), AdaptiveMapFormat => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x740), CodeNumberFormat => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), @<tag> 0x800..=0x8f0), CodeLabel => Delimited<CodeString>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), @<tag> 0x802..=0x8f2), NumberOfTables => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), @<tag> 0x803..=0x8f3), CodeTableLocation => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), @<tag> 0x804..=0x8f4), BitsForCodeWord => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), @<tag> 0x808..=0x8f8), ImageDataLocation => Trailing<AttributeTag>],
    [(Group::Unknown(0x28), 0xa02), PixelSpacingCalibrationType => CodeString],
    [(Group::Unknown(0x28), 0xa04), PixelSpacingCalibrationDescription => LongString],
    [(Group::Unknown(0x28), 0x1040), PixelIntensityRelationship => CodeString],
    [(Group::Unknown(0x28), 0x1041), PixelIntensityRelationshipSign => SignedShort],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x1050), WindowCenter => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x1051), WindowWidth => Delimited<DecimalString>],
    [(Group::Unknown(0x28), 0x1052), RescaleIntercept => DecimalString],
    [(Group::Unknown(0x28), 0x1053), RescaleSlope => DecimalString],
    [(Group::Unknown(0x28), 0x1054), RescaleType => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x1055), WindowCenterWidthExplanation => Delimited<LongString>],
    [(Group::Unknown(0x28), 0x1056), VOILUTFunction => CodeString],
    /// NOTE: RET
    [(Group::Unknown(0x28), 0x1080), GrayScale => CodeString],
    [(Group::Unknown(0x28), 0x1090), RecommendedViewingMode => CodeString],
    /// NOTE: RET
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 3
    [(Group::Unknown(0x28), 0x1100), GrayLookupTableDescriptor => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 3
    [(Group::Unknown(0x28), 0x1101), RedPaletteColorLookupTableDescriptor => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 3
    [(Group::Unknown(0x28), 0x1102), GreenPaletteColorLookupTableDescriptor => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 3
    [(Group::Unknown(0x28), 0x1103), BluePaletteColorLookupTableDescriptor => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x28), 0x1104), AlphaPaletteColorLookupTableDescriptor => Repeated<UnsignedShort, 3>],
    /// NOTE: RET (2007)
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 4
    [(Group::Unknown(0x28), 0x1111), LargeRedPaletteColorLookupTableDescriptor => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2007)
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 4
    [(Group::Unknown(0x28), 0x1112), LargeGreenPaletteColorLookupTableDescriptor => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2007)
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 4
    [(Group::Unknown(0x28), 0x1113), LargeBluePaletteColorLookupTableDescriptor => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x28), 0x1199), PaletteColorLookupTableUID => UniqueIdentifier],
    /// NOTE: RET
    /// Multiple reprs specified: UnsignedShort, SignedShort, OtherWord
    /// Multiplicity is 1-n or 1
    [(Group::Unknown(0x28), 0x1200), GrayLookupTableData => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x28), 0x1201), RedPaletteColorLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x1202), GreenPaletteColorLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x1203), BluePaletteColorLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x1204), AlphaPaletteColorLookupTableData => OtherWord],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x1211), LargeRedPaletteColorLookupTableData => OtherWord],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x1212), LargeGreenPaletteColorLookupTableData => OtherWord],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x1213), LargeBluePaletteColorLookupTableData => OtherWord],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x1214), LargePaletteColorLookupTableUID => UniqueIdentifier],
    [(Group::Unknown(0x28), 0x1221), SegmentedRedPaletteColorLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x1222), SegmentedGreenPaletteColorLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x1223), SegmentedBluePaletteColorLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x1224), SegmentedAlphaPaletteColorLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x1230), StoredValueColorRangeSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x1231), MinimumStoredValueMapped => FloatingPoint64],
    [(Group::Unknown(0x28), 0x1232), MaximumStoredValueMapped => FloatingPoint64],
    [(Group::Unknown(0x28), 0x1300), BreastImplantPresent => CodeString],
    [(Group::Unknown(0x28), 0x1350), PartialView => CodeString],
    [(Group::Unknown(0x28), 0x1351), PartialViewDescription => ShortText],
    [(Group::Unknown(0x28), 0x1352), PartialViewCodeSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x135a), SpatialLocationsPreserved => CodeString],
    [(Group::Unknown(0x28), 0x1401), DataFrameAssignmentSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x1402), DataPathAssignment => CodeString],
    [(Group::Unknown(0x28), 0x1403), BitsMappedToColorLookupTable => UnsignedShort],
    [(Group::Unknown(0x28), 0x1404), BlendingLUT1Sequence => ItemSequence],
    [(Group::Unknown(0x28), 0x1405), BlendingLUT1TransferFunction => CodeString],
    [(Group::Unknown(0x28), 0x1406), BlendingWeightConstant => FloatingPoint64],
    [(Group::Unknown(0x28), 0x1407), BlendingLookupTableDescriptor => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x28), 0x1408), BlendingLookupTableData => OtherWord],
    [(Group::Unknown(0x28), 0x140b), EnhancedPaletteColorLookupTableSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x140c), BlendingLUT2Sequence => ItemSequence],
    [(Group::Unknown(0x28), 0x140d), BlendingLUT2TransferFunction => CodeString],
    [(Group::Unknown(0x28), 0x140e), DataPathID => CodeString],
    [(Group::Unknown(0x28), 0x140f), RGBLUTTransferFunction => CodeString],
    [(Group::Unknown(0x28), 0x1410), AlphaLUTTransferFunction => CodeString],
    [(Group::Unknown(0x28), 0x2000), ICCProfile => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x28), 0x2002), ColorSpace => CodeString],
    [(Group::Unknown(0x28), 0x2110), LossyImageCompression => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x2112), LossyImageCompressionRatio => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x2114), LossyImageCompressionMethod => Delimited<CodeString>],
    [(Group::Unknown(0x28), 0x3000), ModalityLUTSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x3001), VariableModalityLUTSequence => ItemSequence],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 3
    [(Group::Unknown(0x28), 0x3002), LUTDescriptor => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x28), 0x3003), LUTExplanation => LongString],
    [(Group::Unknown(0x28), 0x3004), ModalityLUTType => LongString],
    /// Multiple reprs specified: UnsignedShort, OtherWord
    /// Multiplicity is 1-n or 1
    [(Group::Unknown(0x28), 0x3006), LUTData => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x28), 0x3010), VOILUTSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x3110), SoftcopyVOILUTSequence => ItemSequence],
    /// NOTE: RET
    [(Group::Unknown(0x28), 0x4000), ImagePresentationComments => LongText],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x28), 0x5000), BiPlaneAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x6010), RepresentativeFrameNumber => UnsignedShort],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x6020), FrameNumbersOfInterest => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x6022), FrameOfInterestDescription => Delimited<LongString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x6023), FrameOfInterestType => Delimited<CodeString>],
    /// NOTE: RET (2001)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x6030), MaskPointers => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x6040), RWavePointer => Trailing<UnsignedShort>],
    [(Group::Unknown(0x28), 0x6100), MaskSubtractionSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x6101), MaskOperation => CodeString],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x28), 0x6102), ApplicableFrameRange => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x6110), MaskFrameNumbers => Trailing<UnsignedShort>],
    [(Group::Unknown(0x28), 0x6112), ContrastFrameAveraging => UnsignedShort],
    [(Group::Unknown(0x28), 0x6114), MaskSubPixelShift => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x28), 0x6120), TIDOffset => SignedShort],
    [(Group::Unknown(0x28), 0x6190), MaskOperationExplanation => ShortText],
    [(Group::Unknown(0x28), 0x7000), EquipmentAdministratorSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7001), NumberOfDisplaySubsystems => UnsignedShort],
    [(Group::Unknown(0x28), 0x7002), CurrentConfigurationID => UnsignedShort],
    [(Group::Unknown(0x28), 0x7003), DisplaySubsystemID => UnsignedShort],
    [(Group::Unknown(0x28), 0x7004), DisplaySubsystemName => ShortString],
    [(Group::Unknown(0x28), 0x7005), DisplaySubsystemDescription => LongString],
    [(Group::Unknown(0x28), 0x7006), SystemStatus => CodeString],
    [(Group::Unknown(0x28), 0x7007), SystemStatusComment => LongString],
    [(Group::Unknown(0x28), 0x7008), TargetLuminanceCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7009), LuminanceCharacteristicsID => UnsignedShort],
    [(Group::Unknown(0x28), 0x700a), DisplaySubsystemConfigurationSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x700b), ConfigurationID => UnsignedShort],
    [(Group::Unknown(0x28), 0x700c), ConfigurationName => ShortString],
    [(Group::Unknown(0x28), 0x700d), ConfigurationDescription => LongString],
    [(Group::Unknown(0x28), 0x700e), ReferencedTargetLuminanceCharacteristicsID => UnsignedShort],
    [(Group::Unknown(0x28), 0x700f), QAResultsSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7010), DisplaySubsystemQAResultsSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7011), ConfigurationQAResultsSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7012), MeasurementEquipmentSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x7013), MeasurementFunctions => Delimited<CodeString>],
    [(Group::Unknown(0x28), 0x7014), MeasurementEquipmentType => CodeString],
    [(Group::Unknown(0x28), 0x7015), VisualEvaluationResultSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7016), DisplayCalibrationResultSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7017), DDLValue => UnsignedShort],
    [(Group::Unknown(0x28), 0x7018), CIExyWhitePoint => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x28), 0x7019), DisplayFunctionType => CodeString],
    [(Group::Unknown(0x28), 0x701a), GammaValue => FloatingPoint32],
    [(Group::Unknown(0x28), 0x701b), NumberOfLuminancePoints => UnsignedShort],
    [(Group::Unknown(0x28), 0x701c), LuminanceResponseSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x701d), TargetMinimumLuminance => FloatingPoint32],
    [(Group::Unknown(0x28), 0x701e), TargetMaximumLuminance => FloatingPoint32],
    [(Group::Unknown(0x28), 0x701f), LuminanceValue => FloatingPoint32],
    [(Group::Unknown(0x28), 0x7020), LuminanceResponseDescription => LongString],
    [(Group::Unknown(0x28), 0x7021), WhitePointFlag => CodeString],
    [(Group::Unknown(0x28), 0x7022), DisplayDeviceTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7023), DisplaySubsystemSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7024), LuminanceResultSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7025), AmbientLightValueSource => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x7026), MeasuredCharacteristics => Delimited<CodeString>],
    [(Group::Unknown(0x28), 0x7027), LuminanceUniformityResultSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7028), VisualEvaluationTestSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7029), TestResult => CodeString],
    [(Group::Unknown(0x28), 0x702a), TestResultComment => LongString],
    [(Group::Unknown(0x28), 0x702b), TestImageValidation => CodeString],
    [(Group::Unknown(0x28), 0x702c), TestPatternCodeSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x702d), MeasurementPatternCodeSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x702e), VisualEvaluationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x7fe0), PixelDataProviderURL => UniversalResource],
    [(Group::Unknown(0x28), 0x9001), DataPointRows => UnsignedLong],
    [(Group::Unknown(0x28), 0x9002), DataPointColumns => UnsignedLong],
    [(Group::Unknown(0x28), 0x9003), SignalDomainColumns => CodeString],
    /// NOTE: RET (2003)
    [(Group::Unknown(0x28), 0x9099), LargestMonochromePixelValue => UnsignedShort],
    [(Group::Unknown(0x28), 0x9108), DataRepresentation => CodeString],
    [(Group::Unknown(0x28), 0x9110), PixelMeasuresSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x9132), FrameVOILUTSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x9145), PixelValueTransformationSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x9235), SignalDomainRows => CodeString],
    [(Group::Unknown(0x28), 0x9411), DisplayFilterPercentage => FloatingPoint32],
    [(Group::Unknown(0x28), 0x9415), FramePixelShiftSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x9416), SubtractionItemID => UnsignedShort],
    [(Group::Unknown(0x28), 0x9422), PixelIntensityRelationshipLUTSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x9443), FramePixelDataPropertiesSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x9444), GeometricalProperties => CodeString],
    [(Group::Unknown(0x28), 0x9445), GeometricMaximumDistortion => FloatingPoint32],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x28), 0x9446), ImageProcessingApplied => Delimited<CodeString>],
    [(Group::Unknown(0x28), 0x9454), MaskSelectionMode => CodeString],
    [(Group::Unknown(0x28), 0x9474), LUTFunction => CodeString],
    [(Group::Unknown(0x28), 0x9478), MaskVisibilityPercentage => FloatingPoint32],
    [(Group::Unknown(0x28), 0x9501), PixelShiftSequence => ItemSequence],
    [(Group::Unknown(0x28), 0x9502), RegionPixelShiftSequence => ItemSequence],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x28), 0x9503), VerticesOfTheRegion => Trailing<SignedShort>],
    [(Group::Unknown(0x28), 0x9505), MultiFramePresentationSequence => ItemSequence],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x28), 0x9506), PixelShiftFrameRange => Trailing<UnsignedShort>],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x28), 0x9507), LUTFrameRange => Trailing<UnsignedShort>],
    [(Group::Unknown(0x28), 0x9520), ImageToEquipmentMappingMatrix => Delimited<DecimalString>],
    [(Group::Unknown(0x28), 0x9537), EquipmentCoordinateSystemIdentification => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0xa), StudyStatusID => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0xc), StudyPriorityID => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x12), StudyIDIssuer => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x32), StudyVerifiedDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x33), StudyVerifiedTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x34), StudyReadDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x35), StudyReadTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1000), ScheduledStudyStartDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1001), ScheduledStudyStartTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1010), ScheduledStudyStopDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1011), ScheduledStudyStopTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1020), ScheduledStudyLocation => LongString],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x32), 0x1021), ScheduledStudyLocationAETitle => Delimited<ApplicationEntity>],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1030), ReasonForStudy => LongString],
    [(Group::Unknown(0x32), 0x1031), RequestingPhysicianIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x32), 0x1032), RequestingPhysician => PersonName],
    [(Group::Unknown(0x32), 0x1033), RequestingService => LongString],
    [(Group::Unknown(0x32), 0x1034), RequestingServiceCodeSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1040), StudyArrivalDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1041), StudyArrivalTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1050), StudyCompletionDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1051), StudyCompletionTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x32), 0x1055), StudyComponentStatusID => CodeString],
    [(Group::Unknown(0x32), 0x1060), RequestedProcedureDescription => LongString],
    [(Group::Unknown(0x32), 0x1064), RequestedProcedureCodeSequence => ItemSequence],
    [(Group::Unknown(0x32), 0x1065), RequestedLateralityCodeSequence => ItemSequence],
    [(Group::Unknown(0x32), 0x1066), ReasonForVisit => UnlimitedText],
    [(Group::Unknown(0x32), 0x1067), ReasonForVisitCodeSequence => ItemSequence],
    [(Group::Unknown(0x32), 0x1070), RequestedContrastAgent => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x32), 0x4000), StudyComments => LongText],
    [(Group::Unknown(0x34), 0x1), FlowIdentifierSequence => ItemSequence],
    [(Group::Unknown(0x34), 0x2), FlowIdentifier => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x34), 0x3), FlowTransferSyntaxUID => UniqueIdentifier],
    [(Group::Unknown(0x34), 0x4), FlowRTPSamplingRate => UnsignedLong],
    [(Group::Unknown(0x34), 0x5), SourceIdentifier => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x34), 0x7), FrameOriginTimestamp => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x34), 0x8), IncludesImagingSubject => CodeString],
    [(Group::Unknown(0x34), 0x9), FrameUsefulnessGroupSequence => ItemSequence],
    [(Group::Unknown(0x34), 0xa), RealTimeBulkDataFlowSequence => ItemSequence],
    [(Group::Unknown(0x34), 0xb), CameraPositionGroupSequence => ItemSequence],
    [(Group::Unknown(0x34), 0xc), IncludesInformation => CodeString],
    [(Group::Unknown(0x34), 0xd), TimeOfFrameGroupSequence => ItemSequence],
    /// NOTE: RET (2023d)
    [(Group::Unknown(0x38), 0x4), ReferencedPatientAliasSequence => ItemSequence],
    [(Group::Unknown(0x38), 0x8), VisitStatusID => CodeString],
    [(Group::Unknown(0x38), 0x10), AdmissionID => LongString],
    /// NOTE: RET (2008)
    [(Group::Unknown(0x38), 0x11), IssuerOfAdmissionID => LongString],
    [(Group::Unknown(0x38), 0x14), IssuerOfAdmissionIDSequence => ItemSequence],
    [(Group::Unknown(0x38), 0x16), RouteOfAdmissions => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x1a), ScheduledAdmissionDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x1b), ScheduledAdmissionTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x1c), ScheduledDischargeDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x1d), ScheduledDischargeTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x1e), ScheduledPatientInstitutionResidence => LongString],
    [(Group::Unknown(0x38), 0x20), AdmittingDate => Date],
    [(Group::Unknown(0x38), 0x21), AdmittingTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x30), DischargeDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x32), DischargeTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x40), DischargeDiagnosisDescription => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x38), 0x44), DischargeDiagnosisCodeSequence => ItemSequence],
    [(Group::Unknown(0x38), 0x50), SpecialNeeds => LongString],
    [(Group::Unknown(0x38), 0x60), ServiceEpisodeID => LongString],
    /// NOTE: RET (2008)
    [(Group::Unknown(0x38), 0x61), IssuerOfServiceEpisodeID => LongString],
    [(Group::Unknown(0x38), 0x62), ServiceEpisodeDescription => LongString],
    [(Group::Unknown(0x38), 0x64), IssuerOfServiceEpisodeIDSequence => ItemSequence],
    [(Group::Unknown(0x38), 0x100), PertinentDocumentsSequence => ItemSequence],
    [(Group::Unknown(0x38), 0x101), PertinentResourcesSequence => ItemSequence],
    [(Group::Unknown(0x38), 0x102), ResourceDescription => LongString],
    [(Group::Unknown(0x38), 0x300), CurrentPatientLocation => LongString],
    [(Group::Unknown(0x38), 0x400), PatientInstitutionResidence => LongString],
    [(Group::Unknown(0x38), 0x500), PatientState => LongString],
    [(Group::Unknown(0x38), 0x502), PatientClinicalTrialParticipationSequence => ItemSequence],
    [(Group::Unknown(0x38), 0x4000), VisitComments => LongText],
    [(Group::Unknown(0x3a), 0x4), WaveformOriginality => CodeString],
    [(Group::Unknown(0x3a), 0x5), NumberOfWaveformChannels => UnsignedShort],
    [(Group::Unknown(0x3a), 0x10), NumberOfWaveformSamples => UnsignedLong],
    [(Group::Unknown(0x3a), 0x1a), SamplingFrequency => DecimalString],
    [(Group::Unknown(0x3a), 0x20), MultiplexGroupLabel => ShortString],
    [(Group::Unknown(0x3a), 0x200), ChannelDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x202), WaveformChannelNumber => IntegerString],
    [(Group::Unknown(0x3a), 0x203), ChannelLabel => ShortString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3a), 0x205), ChannelStatus => Delimited<CodeString>],
    [(Group::Unknown(0x3a), 0x208), ChannelSourceSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x209), ChannelSourceModifiersSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x20a), SourceWaveformSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x20c), ChannelDerivationDescription => LongString],
    [(Group::Unknown(0x3a), 0x210), ChannelSensitivity => DecimalString],
    [(Group::Unknown(0x3a), 0x211), ChannelSensitivityUnitsSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x212), ChannelSensitivityCorrectionFactor => DecimalString],
    [(Group::Unknown(0x3a), 0x213), ChannelBaseline => DecimalString],
    [(Group::Unknown(0x3a), 0x214), ChannelTimeSkew => DecimalString],
    [(Group::Unknown(0x3a), 0x215), ChannelSampleSkew => DecimalString],
    [(Group::Unknown(0x3a), 0x218), ChannelOffset => DecimalString],
    [(Group::Unknown(0x3a), 0x21a), WaveformBitsStored => UnsignedShort],
    [(Group::Unknown(0x3a), 0x220), FilterLowFrequency => DecimalString],
    [(Group::Unknown(0x3a), 0x221), FilterHighFrequency => DecimalString],
    [(Group::Unknown(0x3a), 0x222), NotchFilterFrequency => DecimalString],
    [(Group::Unknown(0x3a), 0x223), NotchFilterBandwidth => DecimalString],
    [(Group::Unknown(0x3a), 0x230), WaveformDataDisplayScale => FloatingPoint32],
    [(Group::Unknown(0x3a), 0x231), WaveformDisplayBackgroundCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x3a), 0x240), WaveformPresentationGroupSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x241), PresentationGroupNumber => UnsignedShort],
    [(Group::Unknown(0x3a), 0x242), ChannelDisplaySequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x244), ChannelRecommendedDisplayCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x3a), 0x245), ChannelPosition => FloatingPoint32],
    [(Group::Unknown(0x3a), 0x246), DisplayShadingFlag => CodeString],
    [(Group::Unknown(0x3a), 0x247), FractionalChannelDisplayScale => FloatingPoint32],
    [(Group::Unknown(0x3a), 0x248), AbsoluteChannelDisplayScale => FloatingPoint32],
    [(Group::Unknown(0x3a), 0x300), MultiplexedAudioChannelsDescriptionCodeSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x301), ChannelIdentificationCode => IntegerString],
    [(Group::Unknown(0x3a), 0x302), ChannelMode => CodeString],
    [(Group::Unknown(0x3a), 0x310), MultiplexGroupUID => UniqueIdentifier],
    [(Group::Unknown(0x3a), 0x311), PowerlineFrequency => DecimalString],
    [(Group::Unknown(0x3a), 0x312), ChannelImpedanceSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x313), ImpedanceValue => DecimalString],
    [(Group::Unknown(0x3a), 0x314), ImpedanceMeasurementDateTime => DateTime],
    [(Group::Unknown(0x3a), 0x315), ImpedanceMeasurementFrequency => DecimalString],
    [(Group::Unknown(0x3a), 0x316), ImpedanceMeasurementCurrentType => CodeString],
    [(Group::Unknown(0x3a), 0x317), WaveformAmplifierType => CodeString],
    [(Group::Unknown(0x3a), 0x318), FilterLowFrequencyCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x319), FilterHighFrequencyCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x320), SummarizedFilterLookupTableSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x321), NotchFilterCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x322), WaveformFilterType => CodeString],
    [(Group::Unknown(0x3a), 0x323), AnalogFilterCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x324), AnalogFilterRollOff => DecimalString],
    [(Group::Unknown(0x3a), 0x325), AnalogFilterTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x326), DigitalFilterCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x327), DigitalFilterOrder => IntegerString],
    [(Group::Unknown(0x3a), 0x328), DigitalFilterTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x329), WaveformFilterDescription => ShortText],
    [(Group::Unknown(0x3a), 0x32a), FilterLookupTableSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x32b), FilterLookupTableDescription => ShortText],
    [(Group::Unknown(0x3a), 0x32c), FrequencyEncodingCodeSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x32d), MagnitudeEncodingCodeSequence => ItemSequence],
    [(Group::Unknown(0x3a), 0x32e), FilterLookupTableData => OtherDouble],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0x1), ScheduledStationAETitle => Delimited<ApplicationEntity>],
    [(Group::Unknown(0x40), 0x2), ScheduledProcedureStepStartDate => Date],
    [(Group::Unknown(0x40), 0x3), ScheduledProcedureStepStartTime => Time],
    [(Group::Unknown(0x40), 0x4), ScheduledProcedureStepEndDate => Date],
    [(Group::Unknown(0x40), 0x5), ScheduledProcedureStepEndTime => Time],
    [(Group::Unknown(0x40), 0x6), ScheduledPerformingPhysicianName => PersonName],
    [(Group::Unknown(0x40), 0x7), ScheduledProcedureStepDescription => LongString],
    [(Group::Unknown(0x40), 0x8), ScheduledProtocolCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x9), ScheduledProcedureStepID => ShortString],
    [(Group::Unknown(0x40), 0xa), StageCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb), ScheduledPerformingPhysicianIdentificationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0x10), ScheduledStationName => Delimited<ShortString>],
    [(Group::Unknown(0x40), 0x11), ScheduledProcedureStepLocation => ShortString],
    [(Group::Unknown(0x40), 0x12), PreMedication => LongString],
    [(Group::Unknown(0x40), 0x20), ScheduledProcedureStepStatus => CodeString],
    [(Group::Unknown(0x40), 0x26), OrderPlacerIdentifierSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x27), OrderFillerIdentifierSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x31), LocalNamespaceEntityID => UnlimitedText],
    [(Group::Unknown(0x40), 0x32), UniversalEntityID => UnlimitedText],
    [(Group::Unknown(0x40), 0x33), UniversalEntityIDType => CodeString],
    [(Group::Unknown(0x40), 0x35), IdentifierTypeCode => CodeString],
    [(Group::Unknown(0x40), 0x36), AssigningFacilitySequence => ItemSequence],
    [(Group::Unknown(0x40), 0x39), AssigningJurisdictionCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x3a), AssigningAgencyOrDepartmentCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x100), ScheduledProcedureStepSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x220), ReferencedNonImageCompositeSOPInstanceSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x241), PerformedStationAETitle => ApplicationEntity],
    [(Group::Unknown(0x40), 0x242), PerformedStationName => ShortString],
    [(Group::Unknown(0x40), 0x243), PerformedLocation => ShortString],
    [(Group::Unknown(0x40), 0x244), PerformedProcedureStepStartDate => Date],
    [(Group::Unknown(0x40), 0x245), PerformedProcedureStepStartTime => Time],
    [(Group::Unknown(0x40), 0x250), PerformedProcedureStepEndDate => Date],
    [(Group::Unknown(0x40), 0x251), PerformedProcedureStepEndTime => Time],
    [(Group::Unknown(0x40), 0x252), PerformedProcedureStepStatus => CodeString],
    [(Group::Unknown(0x40), 0x253), PerformedProcedureStepID => ShortString],
    [(Group::Unknown(0x40), 0x254), PerformedProcedureStepDescription => LongString],
    [(Group::Unknown(0x40), 0x255), PerformedProcedureTypeDescription => LongString],
    [(Group::Unknown(0x40), 0x260), PerformedProtocolCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x261), PerformedProtocolType => CodeString],
    [(Group::Unknown(0x40), 0x270), ScheduledStepAttributesSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x275), RequestAttributesSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x280), CommentsOnThePerformedProcedureStep => ShortText],
    [(Group::Unknown(0x40), 0x281), PerformedProcedureStepDiscontinuationReasonCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x293), QuantitySequence => ItemSequence],
    [(Group::Unknown(0x40), 0x294), Quantity => DecimalString],
    [(Group::Unknown(0x40), 0x295), MeasuringUnitsSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x296), BillingItemSequence => ItemSequence],
    /// NOTE: RET (2017c)
    [(Group::Unknown(0x40), 0x300), TotalTimeOfFluoroscopy => UnsignedShort],
    /// NOTE: RET (2017c)
    [(Group::Unknown(0x40), 0x301), TotalNumberOfExposures => UnsignedShort],
    [(Group::Unknown(0x40), 0x302), EntranceDose => UnsignedShort],
    /// Multiplicity is 1-2
    [(Group::Unknown(0x40), 0x303), ExposedArea => Trailing<UnsignedShort>],
    [(Group::Unknown(0x40), 0x306), DistanceSourceToEntrance => DecimalString],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x40), 0x307), DistanceSourceToSupport => DecimalString],
    /// NOTE: RET (2017c)
    [(Group::Unknown(0x40), 0x30e), ExposureDoseSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x310), CommentsOnRadiationDose => ShortText],
    [(Group::Unknown(0x40), 0x312), XRayOutput => DecimalString],
    [(Group::Unknown(0x40), 0x314), HalfValueLayer => DecimalString],
    [(Group::Unknown(0x40), 0x316), OrganDose => DecimalString],
    [(Group::Unknown(0x40), 0x318), OrganExposed => CodeString],
    [(Group::Unknown(0x40), 0x320), BillingProcedureStepSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x321), FilmConsumptionSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x324), BillingSuppliesAndDevicesSequence => ItemSequence],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x40), 0x330), ReferencedProcedureStepSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x340), PerformedSeriesSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x400), CommentsOnTheScheduledProcedureStep => LongText],
    [(Group::Unknown(0x40), 0x440), ProtocolContextSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x441), ContentItemModifierSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x500), ScheduledSpecimenSequence => ItemSequence],
    /// NOTE: RET (2008)
    [(Group::Unknown(0x40), 0x50a), SpecimenAccessionNumber => LongString],
    [(Group::Unknown(0x40), 0x512), ContainerIdentifier => LongString],
    [(Group::Unknown(0x40), 0x513), IssuerOfTheContainerIdentifierSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x515), AlternateContainerIdentifierSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x518), ContainerTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x51a), ContainerDescription => LongString],
    [(Group::Unknown(0x40), 0x520), ContainerComponentSequence => ItemSequence],
    /// NOTE: RET (2008)
    [(Group::Unknown(0x40), 0x550), SpecimenSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x551), SpecimenIdentifier => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x40), 0x552), SpecimenDescriptionSequenceTrial => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x40), 0x553), SpecimenDescriptionTrial => ShortText],
    [(Group::Unknown(0x40), 0x554), SpecimenUID => UniqueIdentifier],
    [(Group::Unknown(0x40), 0x555), AcquisitionContextSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x556), AcquisitionContextDescription => ShortText],
    [(Group::Unknown(0x40), 0x59a), SpecimenTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x560), SpecimenDescriptionSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x562), IssuerOfTheSpecimenIdentifierSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x600), SpecimenShortDescription => LongString],
    [(Group::Unknown(0x40), 0x602), SpecimenDetailedDescription => UnlimitedText],
    [(Group::Unknown(0x40), 0x610), SpecimenPreparationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x612), SpecimenPreparationStepContentItemSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x620), SpecimenLocalizationContentItemSequence => ItemSequence],
    /// NOTE: RET (2008)
    [(Group::Unknown(0x40), 0x6fa), SlideIdentifier => LongString],
    [(Group::Unknown(0x40), 0x710), WholeSlideMicroscopyImageFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x71a), ImageCenterPointCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x72a), XOffsetInSlideCoordinateSystem => DecimalString],
    [(Group::Unknown(0x40), 0x73a), YOffsetInSlideCoordinateSystem => DecimalString],
    [(Group::Unknown(0x40), 0x74a), ZOffsetInSlideCoordinateSystem => DecimalString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0x8d8), PixelSpacingSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0x8da), CoordinateSystemAxisCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x8ea), MeasurementUnitsCodeSequence => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x40), 0x9f8), VitalStainCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0x1001), RequestedProcedureID => ShortString],
    [(Group::Unknown(0x40), 0x1002), ReasonForTheRequestedProcedure => LongString],
    [(Group::Unknown(0x40), 0x1003), RequestedProcedurePriority => ShortString],
    [(Group::Unknown(0x40), 0x1004), PatientTransportArrangements => LongString],
    [(Group::Unknown(0x40), 0x1005), RequestedProcedureLocation => LongString],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x40), 0x1006), PlacerOrderNumberProcedure => ShortString],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x40), 0x1007), FillerOrderNumberProcedure => ShortString],
    [(Group::Unknown(0x40), 0x1008), ConfidentialityCode => LongString],
    [(Group::Unknown(0x40), 0x1009), ReportingPriority => ShortString],
    [(Group::Unknown(0x40), 0x100a), ReasonForRequestedProcedureCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0x1010), NamesOfIntendedRecipientsOfResults => Delimited<PersonName>],
    [(Group::Unknown(0x40), 0x1011), IntendedRecipientsOfResultsIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x1012), ReasonForPerformedProcedureCodeSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0x1060), RequestedProcedureDescriptionTrial => LongString],
    [(Group::Unknown(0x40), 0x1101), PersonIdentificationCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x1102), PersonAddress => ShortText],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0x1103), PersonTelephoneNumbers => Delimited<LongString>],
    [(Group::Unknown(0x40), 0x1104), PersonTelecomInformation => LongText],
    [(Group::Unknown(0x40), 0x1400), RequestedProcedureComments => LongText],
    /// NOTE: RET (2003)
    [(Group::Unknown(0x40), 0x2001), ReasonForTheImagingServiceRequest => LongString],
    [(Group::Unknown(0x40), 0x2004), IssueDateOfImagingServiceRequest => Date],
    [(Group::Unknown(0x40), 0x2005), IssueTimeOfImagingServiceRequest => Time],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x40), 0x2006), PlacerOrderNumberImagingServiceRequestRetired => ShortString],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x40), 0x2007), FillerOrderNumberImagingServiceRequestRetired => ShortString],
    [(Group::Unknown(0x40), 0x2008), OrderEnteredBy => PersonName],
    [(Group::Unknown(0x40), 0x2009), OrderEntererLocation => ShortString],
    [(Group::Unknown(0x40), 0x2010), OrderCallbackPhoneNumber => ShortString],
    [(Group::Unknown(0x40), 0x2011), OrderCallbackTelecomInformation => LongText],
    [(Group::Unknown(0x40), 0x2016), PlacerOrderNumberImagingServiceRequest => LongString],
    [(Group::Unknown(0x40), 0x2017), FillerOrderNumberImagingServiceRequest => LongString],
    [(Group::Unknown(0x40), 0x2400), ImagingServiceRequestComments => LongText],
    [(Group::Unknown(0x40), 0x3001), ConfidentialityConstraintOnPatientDataDescription => LongString],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4001), GeneralPurposeScheduledProcedureStepStatus => CodeString],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4002), GeneralPurposePerformedProcedureStepStatus => CodeString],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4003), GeneralPurposeScheduledProcedureStepPriority => CodeString],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4004), ScheduledProcessingApplicationsCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4005), ScheduledProcedureStepStartDateTime => DateTime],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4006), MultipleCopiesFlag => CodeString],
    /// NOTE: RET (2017e)
    [(Group::Unknown(0x40), 0x4007), PerformedProcessingApplicationsCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4008), ScheduledProcedureStepExpirationDateTime => DateTime],
    [(Group::Unknown(0x40), 0x4009), HumanPerformerCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4010), ScheduledProcedureStepModificationDateTime => DateTime],
    [(Group::Unknown(0x40), 0x4011), ExpectedCompletionDateTime => DateTime],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4015), ResultingGeneralPurposePerformedProcedureStepsSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4016), ReferencedGeneralPurposeScheduledProcedureStepSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4018), ScheduledWorkitemCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4019), PerformedWorkitemCodeSequence => ItemSequence],
    /// NOTE: RET (2017b)
    [(Group::Unknown(0x40), 0x4020), InputAvailabilityFlag => CodeString],
    [(Group::Unknown(0x40), 0x4021), InputInformationSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4022), RelevantInformationSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4023), ReferencedGeneralPurposeScheduledProcedureStepTransactionUID => UniqueIdentifier],
    [(Group::Unknown(0x40), 0x4025), ScheduledStationNameCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4026), ScheduledStationClassCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4027), ScheduledStationGeographicLocationCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4028), PerformedStationNameCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4029), PerformedStationClassCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4030), PerformedStationGeographicLocationCodeSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4031), RequestedSubsequentWorkitemCodeSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x40), 0x4032), NonDICOMOutputCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4033), OutputInformationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4034), ScheduledHumanPerformersSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4035), ActualHumanPerformersSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4036), HumanPerformerOrganization => LongString],
    [(Group::Unknown(0x40), 0x4037), HumanPerformerName => PersonName],
    [(Group::Unknown(0x40), 0x4040), RawDataHandling => CodeString],
    [(Group::Unknown(0x40), 0x4041), InputReadinessState => CodeString],
    [(Group::Unknown(0x40), 0x4050), PerformedProcedureStepStartDateTime => DateTime],
    [(Group::Unknown(0x40), 0x4051), PerformedProcedureStepEndDateTime => DateTime],
    [(Group::Unknown(0x40), 0x4052), ProcedureStepCancellationDateTime => DateTime],
    [(Group::Unknown(0x40), 0x4070), OutputDestinationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4071), DICOMStorageSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4072), STOWRSStorageSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x4073), StorageURL => UniversalResource],
    [(Group::Unknown(0x40), 0x4074), XDSStorageSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x8302), EntranceDoseInmGy => DecimalString],
    [(Group::Unknown(0x40), 0x8303), EntranceDoseDerivation => CodeString],
    [(Group::Unknown(0x40), 0x9092), ParametricMapFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x9094), ReferencedImageRealWorldValueMappingSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x9096), RealWorldValueMappingSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x9098), PixelValueMappingCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x9210), LUTLabel => ShortString],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x40), 0x9211), RealWorldValueLastValueMapped => MaybeSequenced<UnknownValue>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0x9212), RealWorldValueLUTData => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x40), 0x9213), DoubleFloatRealWorldValueLastValueMapped => FloatingPoint64],
    [(Group::Unknown(0x40), 0x9214), DoubleFloatRealWorldValueFirstValueMapped => FloatingPoint64],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x40), 0x9216), RealWorldValueFirstValueMapped => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x40), 0x9220), QuantityDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x40), 0x9224), RealWorldValueIntercept => FloatingPoint64],
    [(Group::Unknown(0x40), 0x9225), RealWorldValueSlope => FloatingPoint64],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa007), FindingsFlagTrial => CodeString],
    [(Group::Unknown(0x40), 0xa010), RelationshipType => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa020), FindingsSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa021), FindingsGroupUIDTrial => UniqueIdentifier],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa022), ReferencedFindingsGroupUIDTrial => UniqueIdentifier],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa023), FindingsGroupRecordingDateTrial => Date],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa024), FindingsGroupRecordingTimeTrial => Time],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa026), FindingsSourceCategoryCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa027), VerifyingOrganization => LongString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa028), DocumentingOrganizationIdentifierCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa030), VerificationDateTime => DateTime],
    [(Group::Unknown(0x40), 0xa032), ObservationDateTime => DateTime],
    [(Group::Unknown(0x40), 0xa033), ObservationStartDateTime => DateTime],
    [(Group::Unknown(0x40), 0xa034), EffectiveStartDateTime => DateTime],
    [(Group::Unknown(0x40), 0xa035), EffectiveStopDateTime => DateTime],
    [(Group::Unknown(0x40), 0xa040), ValueType => CodeString],
    [(Group::Unknown(0x40), 0xa043), ConceptNameCodeSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa047), MeasurementPrecisionDescriptionTrial => LongString],
    [(Group::Unknown(0x40), 0xa050), ContinuityOfContent => CodeString],
    /// NOTE: RET (2009)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa057), UrgencyOrPriorityAlertsTrial => Delimited<CodeString>],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa060), SequencingIndicatorTrial => LongString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa066), DocumentIdentifierCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa067), DocumentAuthorTrial => PersonName],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa068), DocumentAuthorIdentifierCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa070), IdentifierCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa073), VerifyingObserverSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa074), ObjectBinaryIdentifierTrial => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x40), 0xa075), VerifyingObserverName => PersonName],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa076), DocumentingObserverIdentifierCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa078), AuthorObserverSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa07a), ParticipantSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa07c), CustodialOrganizationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa080), ParticipationType => CodeString],
    [(Group::Unknown(0x40), 0xa082), ParticipationDateTime => DateTime],
    [(Group::Unknown(0x40), 0xa084), ObserverType => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa085), ProcedureIdentifierCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa088), VerifyingObserverIdentificationCodeSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa089), ObjectDirectoryBinaryIdentifierTrial => MaybeSequenced<OtherByte>],
    /// NOTE: RET (2006)
    [(Group::Unknown(0x40), 0xa090), EquivalentCDADocumentSequence => ItemSequence],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x40), 0xa0b0), ReferencedWaveformChannels => Trailing<UnsignedShort>],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa110), DateOfDocumentOrVerbalTransactionTrial => Date],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa112), TimeOfDocumentCreationOrVerbalTransactionTrial => Time],
    [(Group::Unknown(0x40), 0xa120), DateTime => DateTime],
    [(Group::Unknown(0x40), 0xa121), Date => Date],
    [(Group::Unknown(0x40), 0xa122), Time => Time],
    [(Group::Unknown(0x40), 0xa123), PersonName => PersonName],
    [(Group::Unknown(0x40), 0xa124), UID => UniqueIdentifier],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa125), ReportStatusIDTrial => Delimited<CodeString>],
    [(Group::Unknown(0x40), 0xa130), TemporalRangeType => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa132), ReferencedSamplePositions => Trailing<UnsignedLong>],
    /// NOTE: RET (2019)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa136), ReferencedFrameNumbers => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa138), ReferencedTimeOffsets => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa13a), ReferencedDateTime => Delimited<DateTime>],
    [(Group::Unknown(0x40), 0xa160), TextValue => UnlimitedText],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa161), FloatingPointValue => Trailing<FloatingPoint64>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa162), RationalNumeratorValue => Trailing<SignedLong>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa163), RationalDenominatorValue => Trailing<UnsignedLong>],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa167), ObservationCategoryCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa168), ConceptCodeSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa16a), BibliographicCitationTrial => ShortText],
    /// NOTE: See Note  1
    [(Group::Unknown(0x40), 0xa170), PurposeOfReferenceCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa171), ObservationUID => UniqueIdentifier],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa172), ReferencedObservationUIDTrial => UniqueIdentifier],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa173), ReferencedObservationClassTrial => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa174), ReferencedObjectObservationClassTrial => CodeString],
    [(Group::Unknown(0x40), 0xa180), AnnotationGroupNumber => UnsignedShort],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa192), ObservationDateTrial => Date],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa193), ObservationTimeTrial => Time],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa194), MeasurementAutomationTrial => CodeString],
    [(Group::Unknown(0x40), 0xa195), ModifierCodeSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa224), IdentificationDescriptionTrial => ShortText],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa290), CoordinatesSetGeometricTypeTrial => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa296), AlgorithmCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa297), AlgorithmDescriptionTrial => ShortText],
    /// NOTE: RET (2009)
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x40), 0xa29a), PixelCoordinatesSetTrial => Trailing<SignedLong>],
    [(Group::Unknown(0x40), 0xa300), MeasuredValueSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa301), NumericValueQualifierCodeSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa307), CurrentObserverTrial => PersonName],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xa30a), NumericValue => Delimited<DecimalString>],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa313), ReferencedAccessionSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa33a), ReportStatusCommentTrial => ShortText],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa340), ProcedureContextSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa352), VerbalSourceTrial => PersonName],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa353), AddressTrial => ShortText],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa354), TelephoneNumberTrial => LongString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa358), VerbalSourceIdentifierCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa360), PredecessorDocumentsSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa370), ReferencedRequestSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa372), PerformedProcedureCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa375), CurrentRequestedProcedureEvidenceSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa380), ReportDetailSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa385), PertinentOtherEvidenceSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa390), HL7StructuredDocumentReferenceSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa402), ObservationSubjectUIDTrial => UniqueIdentifier],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa403), ObservationSubjectClassTrial => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa404), ObservationSubjectTypeCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa491), CompletionFlag => CodeString],
    [(Group::Unknown(0x40), 0xa492), CompletionFlagDescription => LongString],
    [(Group::Unknown(0x40), 0xa493), VerificationFlag => CodeString],
    [(Group::Unknown(0x40), 0xa494), ArchiveRequested => CodeString],
    [(Group::Unknown(0x40), 0xa496), PreliminaryFlag => CodeString],
    [(Group::Unknown(0x40), 0xa504), ContentTemplateSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa525), IdenticalDocumentsSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa600), ObservationSubjectContextFlagTrial => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa601), ObserverContextFlagTrial => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa603), ProcedureContextFlagTrial => CodeString],
    [(Group::Unknown(0x40), 0xa730), ContentSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa731), RelationshipSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa732), RelationshipTypeCodeSequenceTrial => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa744), LanguageCodeSequenceTrial => ItemSequence],
    [(Group::Unknown(0x40), 0xa801), TabulatedValuesSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa802), NumberOfTableRows => UnsignedLong],
    [(Group::Unknown(0x40), 0xa803), NumberOfTableColumns => UnsignedLong],
    [(Group::Unknown(0x40), 0xa804), TableRowNumber => UnsignedLong],
    [(Group::Unknown(0x40), 0xa805), TableColumnNumber => UnsignedLong],
    [(Group::Unknown(0x40), 0xa806), TableRowDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa807), TableColumnDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xa808), CellValuesSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x40), 0xa992), UniformResourceLocatorTrial => ShortText],
    [(Group::Unknown(0x40), 0xb020), WaveformAnnotationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb030), StructuredWaveformAnnotationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb031), WaveformAnnotationDisplaySelectionSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb032), ReferencedMontageIndex => UnsignedShort],
    [(Group::Unknown(0x40), 0xb033), WaveformTextualAnnotationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb034), AnnotationDateTime => DateTime],
    [(Group::Unknown(0x40), 0xb035), DisplayedWaveformSegmentSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb036), SegmentDefinitionDateTime => DateTime],
    [(Group::Unknown(0x40), 0xb037), MontageActivationSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb038), MontageActivationTimeOffset => DecimalString],
    [(Group::Unknown(0x40), 0xb039), WaveformMontageSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb03a), ReferencedMontageChannelNumber => IntegerString],
    [(Group::Unknown(0x40), 0xb03b), MontageName => LongText],
    [(Group::Unknown(0x40), 0xb03c), MontageChannelSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb03d), MontageIndex => UnsignedShort],
    [(Group::Unknown(0x40), 0xb03e), MontageChannelNumber => IntegerString],
    [(Group::Unknown(0x40), 0xb03f), MontageChannelLabel => LongString],
    [(Group::Unknown(0x40), 0xb040), MontageChannelSourceCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb041), ContributingChannelSourcesSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xb042), ChannelWeight => FloatingPoint32],
    [(Group::Unknown(0x40), 0xdb00), TemplateIdentifier => CodeString],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x40), 0xdb06), TemplateVersion => DateTime],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x40), 0xdb07), TemplateLocalVersion => DateTime],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x40), 0xdb0b), TemplateExtensionFlag => CodeString],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x40), 0xdb0c), TemplateExtensionOrganizationUID => UniqueIdentifier],
    /// NOTE: RET (2001)
    [(Group::Unknown(0x40), 0xdb0d), TemplateExtensionCreatorUID => UniqueIdentifier],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x40), 0xdb73), ReferencedContentItemIdentifier => Trailing<UnsignedLong>],
    [(Group::Unknown(0x40), 0xe001), HL7InstanceIdentifier => ShortText],
    [(Group::Unknown(0x40), 0xe004), HL7DocumentEffectiveTime => DateTime],
    [(Group::Unknown(0x40), 0xe006), HL7DocumentTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xe008), DocumentClassCodeSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xe010), RetrieveURI => UniversalResource],
    [(Group::Unknown(0x40), 0xe011), RetrieveLocationUID => UniqueIdentifier],
    [(Group::Unknown(0x40), 0xe012), DisplayURI => UniversalResource],
    [(Group::Unknown(0x40), 0xe020), TypeOfInstances => CodeString],
    [(Group::Unknown(0x40), 0xe021), DICOMRetrievalSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xe022), DICOMMediaRetrievalSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xe023), WADORetrievalSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xe024), XDSRetrievalSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xe025), WADORSRetrievalSequence => ItemSequence],
    [(Group::Unknown(0x40), 0xe030), RepositoryUniqueID => UniqueIdentifier],
    [(Group::Unknown(0x40), 0xe031), HomeCommunityID => UniqueIdentifier],
    [(Group::Unknown(0x42), 0x10), DocumentTitle => ShortText],
    [(Group::Unknown(0x42), 0x11), EncapsulatedDocument => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x42), 0x12), MIMETypeOfEncapsulatedDocument => LongString],
    [(Group::Unknown(0x42), 0x13), SourceInstanceSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x42), 0x14), ListOfMIMETypes => Delimited<LongString>],
    [(Group::Unknown(0x42), 0x15), EncapsulatedDocumentLength => UnsignedLong],
    [(Group::Unknown(0x44), 0x1), ProductPackageIdentifier => ShortText],
    [(Group::Unknown(0x44), 0x2), SubstanceAdministrationApproval => CodeString],
    [(Group::Unknown(0x44), 0x3), ApprovalStatusFurtherDescription => LongText],
    [(Group::Unknown(0x44), 0x4), ApprovalStatusDateTime => DateTime],
    [(Group::Unknown(0x44), 0x7), ProductTypeCodeSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x44), 0x8), ProductName => Delimited<LongString>],
    [(Group::Unknown(0x44), 0x9), ProductDescription => LongText],
    [(Group::Unknown(0x44), 0xa), ProductLotIdentifier => LongString],
    [(Group::Unknown(0x44), 0xb), ProductExpirationDateTime => DateTime],
    [(Group::Unknown(0x44), 0x10), SubstanceAdministrationDateTime => DateTime],
    [(Group::Unknown(0x44), 0x11), SubstanceAdministrationNotes => LongString],
    [(Group::Unknown(0x44), 0x12), SubstanceAdministrationDeviceID => LongString],
    [(Group::Unknown(0x44), 0x13), ProductParameterSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x19), SubstanceAdministrationParameterSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x100), ApprovalSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x101), AssertionCodeSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x102), AssertionUID => UniqueIdentifier],
    [(Group::Unknown(0x44), 0x103), AsserterIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x104), AssertionDateTime => DateTime],
    [(Group::Unknown(0x44), 0x105), AssertionExpirationDateTime => DateTime],
    [(Group::Unknown(0x44), 0x106), AssertionComments => UnlimitedText],
    [(Group::Unknown(0x44), 0x107), RelatedAssertionSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x108), ReferencedAssertionUID => UniqueIdentifier],
    [(Group::Unknown(0x44), 0x109), ApprovalSubjectSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x10a), OrganizationalRoleCodeSequence => ItemSequence],
    [(Group::Unknown(0x44), 0x110), RTAssertionsSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x12), LensDescription => LongString],
    [(Group::Unknown(0x46), 0x14), RightLensSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x15), LeftLensSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x16), UnspecifiedLateralityLensSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x18), CylinderSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x28), PrismSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x30), HorizontalPrismPower => FloatingPoint64],
    [(Group::Unknown(0x46), 0x32), HorizontalPrismBase => CodeString],
    [(Group::Unknown(0x46), 0x34), VerticalPrismPower => FloatingPoint64],
    [(Group::Unknown(0x46), 0x36), VerticalPrismBase => CodeString],
    [(Group::Unknown(0x46), 0x38), LensSegmentType => CodeString],
    [(Group::Unknown(0x46), 0x40), OpticalTransmittance => FloatingPoint64],
    [(Group::Unknown(0x46), 0x42), ChannelWidth => FloatingPoint64],
    [(Group::Unknown(0x46), 0x44), PupilSize => FloatingPoint64],
    [(Group::Unknown(0x46), 0x46), CornealSize => FloatingPoint64],
    [(Group::Unknown(0x46), 0x47), CornealSizeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x50), AutorefractionRightEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x52), AutorefractionLeftEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x60), DistancePupillaryDistance => FloatingPoint64],
    [(Group::Unknown(0x46), 0x62), NearPupillaryDistance => FloatingPoint64],
    [(Group::Unknown(0x46), 0x63), IntermediatePupillaryDistance => FloatingPoint64],
    [(Group::Unknown(0x46), 0x64), OtherPupillaryDistance => FloatingPoint64],
    [(Group::Unknown(0x46), 0x70), KeratometryRightEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x71), KeratometryLeftEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x74), SteepKeratometricAxisSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x75), RadiusOfCurvature => FloatingPoint64],
    [(Group::Unknown(0x46), 0x76), KeratometricPower => FloatingPoint64],
    [(Group::Unknown(0x46), 0x77), KeratometricAxis => FloatingPoint64],
    [(Group::Unknown(0x46), 0x80), FlatKeratometricAxisSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x92), BackgroundColor => CodeString],
    [(Group::Unknown(0x46), 0x94), Optotype => CodeString],
    [(Group::Unknown(0x46), 0x95), OptotypePresentation => CodeString],
    [(Group::Unknown(0x46), 0x97), SubjectiveRefractionRightEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x98), SubjectiveRefractionLeftEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x100), AddNearSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x101), AddIntermediateSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x102), AddOtherSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x104), AddPower => FloatingPoint64],
    [(Group::Unknown(0x46), 0x106), ViewingDistance => FloatingPoint64],
    [(Group::Unknown(0x46), 0x110), CorneaMeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x111), SourceOfCorneaMeasurementDataCodeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x112), SteepCornealAxisSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x113), FlatCornealAxisSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x114), CornealPower => FloatingPoint64],
    [(Group::Unknown(0x46), 0x115), CornealAxis => FloatingPoint64],
    [(Group::Unknown(0x46), 0x116), CorneaMeasurementMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x117), RefractiveIndexOfCornea => FloatingPoint32],
    [(Group::Unknown(0x46), 0x118), RefractiveIndexOfAqueousHumor => FloatingPoint32],
    [(Group::Unknown(0x46), 0x121), VisualAcuityTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x122), VisualAcuityRightEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x123), VisualAcuityLeftEyeSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x124), VisualAcuityBothEyesOpenSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x125), ViewingDistanceType => CodeString],
    [(Group::Unknown(0x46), 0x135), VisualAcuityModifiers => Repeated<SignedShort, 2>],
    [(Group::Unknown(0x46), 0x137), DecimalVisualAcuity => FloatingPoint64],
    [(Group::Unknown(0x46), 0x139), OptotypeDetailedDefinition => LongString],
    [(Group::Unknown(0x46), 0x145), ReferencedRefractiveMeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x146), SpherePower => FloatingPoint64],
    [(Group::Unknown(0x46), 0x147), CylinderPower => FloatingPoint64],
    [(Group::Unknown(0x46), 0x201), CornealTopographySurface => CodeString],
    [(Group::Unknown(0x46), 0x202), CornealVertexLocation => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x46), 0x203), PupilCentroidXCoordinate => FloatingPoint32],
    [(Group::Unknown(0x46), 0x204), PupilCentroidYCoordinate => FloatingPoint32],
    [(Group::Unknown(0x46), 0x205), EquivalentPupilRadius => FloatingPoint32],
    [(Group::Unknown(0x46), 0x207), CornealTopographyMapTypeCodeSequence => ItemSequence],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x46), 0x208), VerticesOfTheOutlineOfPupil => Delimited<IntegerString>],
    [(Group::Unknown(0x46), 0x210), CornealTopographyMappingNormalsSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x211), MaximumCornealCurvatureSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x212), MaximumCornealCurvature => FloatingPoint32],
    [(Group::Unknown(0x46), 0x213), MaximumCornealCurvatureLocation => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x46), 0x215), MinimumKeratometricSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x218), SimulatedKeratometricCylinderSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x220), AverageCornealPower => FloatingPoint32],
    [(Group::Unknown(0x46), 0x224), CornealISValue => FloatingPoint32],
    [(Group::Unknown(0x46), 0x227), AnalyzedArea => FloatingPoint32],
    [(Group::Unknown(0x46), 0x230), SurfaceRegularityIndex => FloatingPoint32],
    [(Group::Unknown(0x46), 0x232), SurfaceAsymmetryIndex => FloatingPoint32],
    [(Group::Unknown(0x46), 0x234), CornealEccentricityIndex => FloatingPoint32],
    [(Group::Unknown(0x46), 0x236), KeratoconusPredictionIndex => FloatingPoint32],
    [(Group::Unknown(0x46), 0x238), DecimalPotentialVisualAcuity => FloatingPoint32],
    [(Group::Unknown(0x46), 0x242), CornealTopographyMapQualityEvaluation => CodeString],
    [(Group::Unknown(0x46), 0x244), SourceImageCornealProcessedDataSequence => ItemSequence],
    [(Group::Unknown(0x46), 0x247), CornealPointLocation => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x46), 0x248), CornealPointEstimated => CodeString],
    [(Group::Unknown(0x46), 0x249), AxialPower => FloatingPoint32],
    [(Group::Unknown(0x46), 0x250), TangentialPower => FloatingPoint32],
    [(Group::Unknown(0x46), 0x251), RefractivePower => FloatingPoint32],
    [(Group::Unknown(0x46), 0x252), RelativeElevation => FloatingPoint32],
    [(Group::Unknown(0x46), 0x253), CornealWavefront => FloatingPoint32],
    [(Group::Unknown(0x48), 0x1), ImagedVolumeWidth => FloatingPoint32],
    [(Group::Unknown(0x48), 0x2), ImagedVolumeHeight => FloatingPoint32],
    [(Group::Unknown(0x48), 0x3), ImagedVolumeDepth => FloatingPoint32],
    [(Group::Unknown(0x48), 0x6), TotalPixelMatrixColumns => UnsignedLong],
    [(Group::Unknown(0x48), 0x7), TotalPixelMatrixRows => UnsignedLong],
    [(Group::Unknown(0x48), 0x8), TotalPixelMatrixOriginSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x10), SpecimenLabelInImage => CodeString],
    [(Group::Unknown(0x48), 0x11), FocusMethod => CodeString],
    [(Group::Unknown(0x48), 0x12), ExtendedDepthOfField => CodeString],
    [(Group::Unknown(0x48), 0x13), NumberOfFocalPlanes => UnsignedShort],
    [(Group::Unknown(0x48), 0x14), DistanceBetweenFocalPlanes => FloatingPoint32],
    [(Group::Unknown(0x48), 0x15), RecommendedAbsentPixelCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x48), 0x100), IlluminatorTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x102), ImageOrientationSlide => Delimited<DecimalString>],
    [(Group::Unknown(0x48), 0x105), OpticalPathSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x106), OpticalPathIdentifier => ShortString],
    [(Group::Unknown(0x48), 0x107), OpticalPathDescription => ShortText],
    [(Group::Unknown(0x48), 0x108), IlluminationColorCodeSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x110), SpecimenReferenceSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x111), CondenserLensPower => DecimalString],
    [(Group::Unknown(0x48), 0x112), ObjectiveLensPower => DecimalString],
    [(Group::Unknown(0x48), 0x113), ObjectiveLensNumericalAperture => DecimalString],
    [(Group::Unknown(0x48), 0x114), ConfocalMode => CodeString],
    [(Group::Unknown(0x48), 0x115), TissueLocation => CodeString],
    [(Group::Unknown(0x48), 0x116), ConfocalMicroscopyImageFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x117), ImageAcquisitionDepth => FloatingPoint64],
    [(Group::Unknown(0x48), 0x120), PaletteColorLookupTableSequence => ItemSequence],
    /// NOTE: RET (2021c)
    [(Group::Unknown(0x48), 0x200), ReferencedImageNavigationSequence => ItemSequence],
    /// NOTE: RET (2021c)
    [(Group::Unknown(0x48), 0x201), TopLeftHandCornerOfLocalizerArea => Repeated<UnsignedShort, 2>],
    /// NOTE: RET (2021c)
    [(Group::Unknown(0x48), 0x202), BottomRightHandCornerOfLocalizerArea => Repeated<UnsignedShort, 2>],
    [(Group::Unknown(0x48), 0x207), OpticalPathIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x21a), PlanePositionSlideSequence => ItemSequence],
    [(Group::Unknown(0x48), 0x21e), ColumnPositionInTotalImagePixelMatrix => SignedLong],
    [(Group::Unknown(0x48), 0x21f), RowPositionInTotalImagePixelMatrix => SignedLong],
    [(Group::Unknown(0x48), 0x301), PixelOriginInterpretation => CodeString],
    [(Group::Unknown(0x48), 0x302), NumberOfOpticalPaths => UnsignedLong],
    [(Group::Unknown(0x48), 0x303), TotalPixelMatrixFocalPlanes => UnsignedLong],
    [(Group::Unknown(0x48), 0x304), TilesOverlap => CodeString],
    [(Group::Unknown(0x50), 0x4), CalibrationImage => CodeString],
    [(Group::Unknown(0x50), 0x10), DeviceSequence => ItemSequence],
    [(Group::Unknown(0x50), 0x12), ContainerComponentTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x50), 0x13), ContainerComponentThickness => FloatingPoint64],
    [(Group::Unknown(0x50), 0x14), DeviceLength => DecimalString],
    [(Group::Unknown(0x50), 0x15), ContainerComponentWidth => FloatingPoint64],
    [(Group::Unknown(0x50), 0x16), DeviceDiameter => DecimalString],
    [(Group::Unknown(0x50), 0x17), DeviceDiameterUnits => CodeString],
    [(Group::Unknown(0x50), 0x18), DeviceVolume => DecimalString],
    [(Group::Unknown(0x50), 0x19), InterMarkerDistance => DecimalString],
    [(Group::Unknown(0x50), 0x1a), ContainerComponentMaterial => CodeString],
    [(Group::Unknown(0x50), 0x1b), ContainerComponentID => LongString],
    [(Group::Unknown(0x50), 0x1c), ContainerComponentLength => FloatingPoint64],
    [(Group::Unknown(0x50), 0x1d), ContainerComponentDiameter => FloatingPoint64],
    [(Group::Unknown(0x50), 0x1e), ContainerComponentDescription => LongString],
    [(Group::Unknown(0x50), 0x20), DeviceDescription => LongString],
    [(Group::Unknown(0x50), 0x21), LongDeviceDescription => ShortText],
    [(Group::Unknown(0x52), 0x1), ContrastBolusIngredientPercentByVolume => FloatingPoint32],
    [(Group::Unknown(0x52), 0x2), OCTFocalDistance => FloatingPoint64],
    [(Group::Unknown(0x52), 0x3), BeamSpotSize => FloatingPoint64],
    [(Group::Unknown(0x52), 0x4), EffectiveRefractiveIndex => FloatingPoint64],
    [(Group::Unknown(0x52), 0x6), OCTAcquisitionDomain => CodeString],
    [(Group::Unknown(0x52), 0x7), OCTOpticalCenterWavelength => FloatingPoint64],
    [(Group::Unknown(0x52), 0x8), AxialResolution => FloatingPoint64],
    [(Group::Unknown(0x52), 0x9), RangingDepth => FloatingPoint64],
    [(Group::Unknown(0x52), 0x11), ALineRate => FloatingPoint64],
    [(Group::Unknown(0x52), 0x12), ALinesPerFrame => UnsignedShort],
    [(Group::Unknown(0x52), 0x13), CatheterRotationalRate => FloatingPoint64],
    [(Group::Unknown(0x52), 0x14), ALinePixelSpacing => FloatingPoint64],
    [(Group::Unknown(0x52), 0x16), ModeOfPercutaneousAccessSequence => ItemSequence],
    [(Group::Unknown(0x52), 0x25), IntravascularOCTFrameTypeSequence => ItemSequence],
    [(Group::Unknown(0x52), 0x26), OCTZOffsetApplied => CodeString],
    [(Group::Unknown(0x52), 0x27), IntravascularFrameContentSequence => ItemSequence],
    [(Group::Unknown(0x52), 0x28), IntravascularLongitudinalDistance => FloatingPoint64],
    [(Group::Unknown(0x52), 0x29), IntravascularOCTFrameContentSequence => ItemSequence],
    [(Group::Unknown(0x52), 0x30), OCTZOffsetCorrection => SignedShort],
    [(Group::Unknown(0x52), 0x31), CatheterDirectionOfRotation => CodeString],
    [(Group::Unknown(0x52), 0x33), SeamLineLocation => FloatingPoint64],
    [(Group::Unknown(0x52), 0x34), FirstALineLocation => FloatingPoint64],
    [(Group::Unknown(0x52), 0x36), SeamLineIndex => UnsignedShort],
    [(Group::Unknown(0x52), 0x38), NumberOfPaddedALines => UnsignedShort],
    [(Group::Unknown(0x52), 0x39), InterpolationType => CodeString],
    [(Group::Unknown(0x52), 0x3a), RefractiveIndexApplied => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x10), EnergyWindowVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x11), NumberOfEnergyWindows => UnsignedShort],
    [(Group::Unknown(0x54), 0x12), EnergyWindowInformationSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x13), EnergyWindowRangeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x14), EnergyWindowLowerLimit => DecimalString],
    [(Group::Unknown(0x54), 0x15), EnergyWindowUpperLimit => DecimalString],
    [(Group::Unknown(0x54), 0x16), RadiopharmaceuticalInformationSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x17), ResidualSyringeCounts => IntegerString],
    [(Group::Unknown(0x54), 0x18), EnergyWindowName => ShortString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x20), DetectorVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x21), NumberOfDetectors => UnsignedShort],
    [(Group::Unknown(0x54), 0x22), DetectorInformationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x30), PhaseVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x31), NumberOfPhases => UnsignedShort],
    [(Group::Unknown(0x54), 0x32), PhaseInformationSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x33), NumberOfFramesInPhase => UnsignedShort],
    [(Group::Unknown(0x54), 0x36), PhaseDelay => IntegerString],
    [(Group::Unknown(0x54), 0x38), PauseBetweenFrames => IntegerString],
    [(Group::Unknown(0x54), 0x39), PhaseDescription => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x50), RotationVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x51), NumberOfRotations => UnsignedShort],
    [(Group::Unknown(0x54), 0x52), RotationInformationSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x53), NumberOfFramesInRotation => UnsignedShort],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x60), RRIntervalVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x61), NumberOfRRIntervals => UnsignedShort],
    [(Group::Unknown(0x54), 0x62), GatedInformationSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x63), DataInformationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x70), TimeSlotVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x71), NumberOfTimeSlots => UnsignedShort],
    [(Group::Unknown(0x54), 0x72), TimeSlotInformationSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x73), TimeSlotTime => DecimalString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x80), SliceVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x81), NumberOfSlices => UnsignedShort],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x90), AngularViewVector => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x100), TimeSliceVector => Trailing<UnsignedShort>],
    [(Group::Unknown(0x54), 0x101), NumberOfTimeSlices => UnsignedShort],
    [(Group::Unknown(0x54), 0x200), StartAngle => DecimalString],
    [(Group::Unknown(0x54), 0x202), TypeOfDetectorMotion => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x210), TriggerVector => Delimited<IntegerString>],
    [(Group::Unknown(0x54), 0x211), NumberOfTriggersInPhase => UnsignedShort],
    [(Group::Unknown(0x54), 0x220), ViewCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x222), ViewModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x300), RadionuclideCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x302), AdministrationRouteCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x304), RadiopharmaceuticalCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x306), CalibrationDataSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x308), EnergyWindowNumber => UnsignedShort],
    [(Group::Unknown(0x54), 0x400), ImageID => ShortString],
    [(Group::Unknown(0x54), 0x410), PatientOrientationCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x412), PatientOrientationModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x414), PatientGantryRelationshipCodeSequence => ItemSequence],
    [(Group::Unknown(0x54), 0x500), SliceProgressionDirection => CodeString],
    [(Group::Unknown(0x54), 0x501), ScanProgressionDirection => CodeString],
    [(Group::Unknown(0x54), 0x1000), SeriesType => Delimited<CodeString>],
    [(Group::Unknown(0x54), 0x1001), Units => CodeString],
    [(Group::Unknown(0x54), 0x1002), CountsSource => CodeString],
    [(Group::Unknown(0x54), 0x1004), ReprojectionMethod => CodeString],
    [(Group::Unknown(0x54), 0x1006), SUVType => CodeString],
    [(Group::Unknown(0x54), 0x1100), RandomsCorrectionMethod => CodeString],
    [(Group::Unknown(0x54), 0x1101), AttenuationCorrectionMethod => LongString],
    [(Group::Unknown(0x54), 0x1102), DecayCorrection => CodeString],
    [(Group::Unknown(0x54), 0x1103), ReconstructionMethod => LongString],
    [(Group::Unknown(0x54), 0x1104), DetectorLinesOfResponseUsed => LongString],
    [(Group::Unknown(0x54), 0x1105), ScatterCorrectionMethod => LongString],
    [(Group::Unknown(0x54), 0x1200), AxialAcceptance => DecimalString],
    [(Group::Unknown(0x54), 0x1201), AxialMash => Delimited<IntegerString>],
    [(Group::Unknown(0x54), 0x1202), TransverseMash => IntegerString],
    [(Group::Unknown(0x54), 0x1203), DetectorElementSize => Delimited<DecimalString>],
    [(Group::Unknown(0x54), 0x1210), CoincidenceWindowWidth => DecimalString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x1220), SecondaryCountsType => Delimited<CodeString>],
    [(Group::Unknown(0x54), 0x1300), FrameReferenceTime => DecimalString],
    [(Group::Unknown(0x54), 0x1310), PrimaryPromptsCountsAccumulated => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x1311), SecondaryCountsAccumulated => Delimited<IntegerString>],
    [(Group::Unknown(0x54), 0x1320), SliceSensitivityFactor => DecimalString],
    [(Group::Unknown(0x54), 0x1321), DecayFactor => DecimalString],
    [(Group::Unknown(0x54), 0x1322), DoseCalibrationFactor => DecimalString],
    [(Group::Unknown(0x54), 0x1323), ScatterFractionFactor => DecimalString],
    [(Group::Unknown(0x54), 0x1324), DeadTimeFactor => DecimalString],
    [(Group::Unknown(0x54), 0x1330), ImageIndex => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x54), 0x1400), CountsIncluded => Delimited<CodeString>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x54), 0x1401), DeadTimeCorrectionFlag => CodeString],
    [(Group::Unknown(0x60), 0x3000), HistogramSequence => ItemSequence],
    [(Group::Unknown(0x60), 0x3002), HistogramNumberOfBins => UnsignedShort],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x60), 0x3004), HistogramFirstBinValue => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: UnsignedShort, SignedShort
    /// Multiplicity is 1
    [(Group::Unknown(0x60), 0x3006), HistogramLastBinValue => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x60), 0x3008), HistogramBinWidth => UnsignedShort],
    [(Group::Unknown(0x60), 0x3010), HistogramExplanation => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x60), 0x3020), HistogramData => Trailing<UnsignedLong>],
    [(Group::Unknown(0x62), 0x1), SegmentationType => CodeString],
    [(Group::Unknown(0x62), 0x2), SegmentSequence => ItemSequence],
    [(Group::Unknown(0x62), 0x3), SegmentedPropertyCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x62), 0x4), SegmentNumber => UnsignedShort],
    [(Group::Unknown(0x62), 0x5), SegmentLabel => LongString],
    [(Group::Unknown(0x62), 0x6), SegmentDescription => ShortText],
    [(Group::Unknown(0x62), 0x7), SegmentationAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x62), 0x8), SegmentAlgorithmType => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x62), 0x9), SegmentAlgorithmName => Delimited<LongString>],
    [(Group::Unknown(0x62), 0xa), SegmentIdentificationSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x62), 0xb), ReferencedSegmentNumber => Trailing<UnsignedShort>],
    [(Group::Unknown(0x62), 0xc), RecommendedDisplayGrayscaleValue => UnsignedShort],
    [(Group::Unknown(0x62), 0xd), RecommendedDisplayCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x62), 0xe), MaximumFractionalValue => UnsignedShort],
    [(Group::Unknown(0x62), 0xf), SegmentedPropertyTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x62), 0x10), SegmentationFractionalType => CodeString],
    [(Group::Unknown(0x62), 0x11), SegmentedPropertyTypeModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x62), 0x12), UsedSegmentsSequence => ItemSequence],
    [(Group::Unknown(0x62), 0x13), SegmentsOverlap => CodeString],
    [(Group::Unknown(0x62), 0x20), TrackingID => UnlimitedText],
    [(Group::Unknown(0x62), 0x21), TrackingUID => UniqueIdentifier],
    [(Group::Unknown(0x64), 0x2), DeformableRegistrationSequence => ItemSequence],
    [(Group::Unknown(0x64), 0x3), SourceFrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x64), 0x5), DeformableRegistrationGridSequence => ItemSequence],
    [(Group::Unknown(0x64), 0x7), GridDimensions => Repeated<UnsignedLong, 3>],
    [(Group::Unknown(0x64), 0x8), GridResolution => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x64), 0x9), VectorGridData => OtherFloat],
    [(Group::Unknown(0x64), 0xf), PreDeformationMatrixRegistrationSequence => ItemSequence],
    [(Group::Unknown(0x64), 0x10), PostDeformationMatrixRegistrationSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x1), NumberOfSurfaces => UnsignedLong],
    [(Group::Unknown(0x66), 0x2), SurfaceSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x3), SurfaceNumber => UnsignedLong],
    [(Group::Unknown(0x66), 0x4), SurfaceComments => LongText],
    [(Group::Unknown(0x66), 0x5), SurfaceOffset => FloatingPoint32],
    [(Group::Unknown(0x66), 0x9), SurfaceProcessing => CodeString],
    [(Group::Unknown(0x66), 0xa), SurfaceProcessingRatio => FloatingPoint32],
    [(Group::Unknown(0x66), 0xb), SurfaceProcessingDescription => LongString],
    [(Group::Unknown(0x66), 0xc), RecommendedPresentationOpacity => FloatingPoint32],
    [(Group::Unknown(0x66), 0xd), RecommendedPresentationType => CodeString],
    [(Group::Unknown(0x66), 0xe), FiniteVolume => CodeString],
    [(Group::Unknown(0x66), 0x10), Manifold => CodeString],
    [(Group::Unknown(0x66), 0x11), SurfacePointsSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x12), SurfacePointsNormalsSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x13), SurfaceMeshPrimitivesSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x15), NumberOfSurfacePoints => UnsignedLong],
    [(Group::Unknown(0x66), 0x16), PointCoordinatesData => OtherFloat],
    [(Group::Unknown(0x66), 0x17), PointPositionAccuracy => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x66), 0x18), MeanPointDistance => FloatingPoint32],
    [(Group::Unknown(0x66), 0x19), MaximumPointDistance => FloatingPoint32],
    [(Group::Unknown(0x66), 0x1a), PointsBoundingBoxCoordinates => Repeated<FloatingPoint32, 6>],
    [(Group::Unknown(0x66), 0x1b), AxisOfRotation => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x66), 0x1c), CenterOfRotation => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x66), 0x1e), NumberOfVectors => UnsignedLong],
    [(Group::Unknown(0x66), 0x1f), VectorDimensionality => UnsignedShort],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x66), 0x20), VectorAccuracy => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x66), 0x21), VectorCoordinateData => OtherFloat],
    [(Group::Unknown(0x66), 0x22), DoublePointCoordinatesData => OtherDouble],
    /// NOTE: RET (2015c)
    [(Group::Unknown(0x66), 0x23), TrianglePointIndexList => OtherWord],
    /// NOTE: RET (2015c)
    [(Group::Unknown(0x66), 0x24), EdgePointIndexList => OtherWord],
    /// NOTE: RET (2015c)
    [(Group::Unknown(0x66), 0x25), VertexPointIndexList => OtherWord],
    [(Group::Unknown(0x66), 0x26), TriangleStripSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x27), TriangleFanSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x28), LineSequence => ItemSequence],
    /// NOTE: RET (2015c)
    [(Group::Unknown(0x66), 0x29), PrimitivePointIndexList => OtherWord],
    [(Group::Unknown(0x66), 0x2a), SurfaceCount => UnsignedLong],
    [(Group::Unknown(0x66), 0x2b), ReferencedSurfaceSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x2c), ReferencedSurfaceNumber => UnsignedLong],
    [(Group::Unknown(0x66), 0x2d), SegmentSurfaceGenerationAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x2e), SegmentSurfaceSourceInstanceSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x2f), AlgorithmFamilyCodeSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x30), AlgorithmNameCodeSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x31), AlgorithmVersion => LongString],
    [(Group::Unknown(0x66), 0x32), AlgorithmParameters => LongText],
    [(Group::Unknown(0x66), 0x34), FacetSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x35), SurfaceProcessingAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x36), AlgorithmName => LongString],
    [(Group::Unknown(0x66), 0x37), RecommendedPointRadius => FloatingPoint32],
    [(Group::Unknown(0x66), 0x38), RecommendedLineThickness => FloatingPoint32],
    [(Group::Unknown(0x66), 0x40), LongPrimitivePointIndexList => OtherLong],
    [(Group::Unknown(0x66), 0x41), LongTrianglePointIndexList => OtherLong],
    [(Group::Unknown(0x66), 0x42), LongEdgePointIndexList => OtherLong],
    [(Group::Unknown(0x66), 0x43), LongVertexPointIndexList => OtherLong],
    [(Group::Unknown(0x66), 0x101), TrackSetSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x102), TrackSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x103), RecommendedDisplayCIELabValueList => OtherWord],
    [(Group::Unknown(0x66), 0x104), TrackingAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x105), TrackSetNumber => UnsignedLong],
    [(Group::Unknown(0x66), 0x106), TrackSetLabel => LongString],
    [(Group::Unknown(0x66), 0x107), TrackSetDescription => UnlimitedText],
    [(Group::Unknown(0x66), 0x108), TrackSetAnatomicalTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x121), MeasurementsSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x124), TrackSetStatisticsSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x125), FloatingPointValues => OtherFloat],
    [(Group::Unknown(0x66), 0x129), TrackPointIndexList => OtherLong],
    [(Group::Unknown(0x66), 0x130), TrackStatisticsSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x132), MeasurementValuesSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x133), DiffusionAcquisitionCodeSequence => ItemSequence],
    [(Group::Unknown(0x66), 0x134), DiffusionModelCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6210), ImplantSize => LongString],
    [(Group::Unknown(0x68), 0x6221), ImplantTemplateVersion => LongString],
    [(Group::Unknown(0x68), 0x6222), ReplacedImplantTemplateSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6223), ImplantType => CodeString],
    [(Group::Unknown(0x68), 0x6224), DerivationImplantTemplateSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6225), OriginalImplantTemplateSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6226), EffectiveDateTime => DateTime],
    [(Group::Unknown(0x68), 0x6230), ImplantTargetAnatomySequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6260), InformationFromManufacturerSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6265), NotificationFromManufacturerSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6270), InformationIssueDateTime => DateTime],
    [(Group::Unknown(0x68), 0x6280), InformationSummary => ShortText],
    [(Group::Unknown(0x68), 0x62a0), ImplantRegulatoryDisapprovalCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x62a5), OverallTemplateSpatialTolerance => FloatingPoint64],
    [(Group::Unknown(0x68), 0x62c0), HPGLDocumentSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x62d0), HPGLDocumentID => UnsignedShort],
    [(Group::Unknown(0x68), 0x62d5), HPGLDocumentLabel => LongString],
    [(Group::Unknown(0x68), 0x62e0), ViewOrientationCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x62f0), ViewOrientationModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x62f2), HPGLDocumentScaling => FloatingPoint64],
    [(Group::Unknown(0x68), 0x6300), HPGLDocument => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x68), 0x6310), HPGLContourPenNumber => UnsignedShort],
    [(Group::Unknown(0x68), 0x6320), HPGLPenSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6330), HPGLPenNumber => UnsignedShort],
    [(Group::Unknown(0x68), 0x6340), HPGLPenLabel => LongString],
    [(Group::Unknown(0x68), 0x6345), HPGLPenDescription => ShortText],
    [(Group::Unknown(0x68), 0x6346), RecommendedRotationPoint => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x68), 0x6347), BoundingRectangle => Repeated<FloatingPoint64, 4>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x68), 0x6350), ImplantTemplate3DModelSurfaceNumber => Trailing<UnsignedShort>],
    [(Group::Unknown(0x68), 0x6360), SurfaceModelDescriptionSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6380), SurfaceModelLabel => LongString],
    [(Group::Unknown(0x68), 0x6390), SurfaceModelScalingFactor => FloatingPoint64],
    [(Group::Unknown(0x68), 0x63a0), MaterialsCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x63a4), CoatingMaterialsCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x63a8), ImplantTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x63ac), FixationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x63b0), MatingFeatureSetsSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x63c0), MatingFeatureSetID => UnsignedShort],
    [(Group::Unknown(0x68), 0x63d0), MatingFeatureSetLabel => LongString],
    [(Group::Unknown(0x68), 0x63e0), MatingFeatureSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x63f0), MatingFeatureID => UnsignedShort],
    [(Group::Unknown(0x68), 0x6400), MatingFeatureDegreeOfFreedomSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6410), DegreeOfFreedomID => UnsignedShort],
    [(Group::Unknown(0x68), 0x6420), DegreeOfFreedomType => CodeString],
    [(Group::Unknown(0x68), 0x6430), TwoDMatingFeatureCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6440), ReferencedHPGLDocumentID => UnsignedShort],
    [(Group::Unknown(0x68), 0x6450), TwoDMatingPoint => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x68), 0x6460), TwoDMatingAxes => Repeated<FloatingPoint64, 4>],
    [(Group::Unknown(0x68), 0x6470), TwoDDegreeOfFreedomSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6490), ThreeDDegreeOfFreedomAxis => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x68), 0x64a0), RangeOfFreedom => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x68), 0x64c0), ThreeDMatingPoint => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x68), 0x64d0), ThreeDMatingAxes => Repeated<FloatingPoint64, 9>],
    [(Group::Unknown(0x68), 0x64f0), TwoDDegreeOfFreedomAxis => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x68), 0x6500), PlanningLandmarkPointSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6510), PlanningLandmarkLineSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6520), PlanningLandmarkPlaneSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6530), PlanningLandmarkID => UnsignedShort],
    [(Group::Unknown(0x68), 0x6540), PlanningLandmarkDescription => LongString],
    [(Group::Unknown(0x68), 0x6545), PlanningLandmarkIdentificationCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6550), TwoDPointCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x6560), TwoDPointCoordinates => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x68), 0x6590), ThreeDPointCoordinates => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x68), 0x65a0), TwoDLineCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x65b0), TwoDLineCoordinates => Repeated<FloatingPoint64, 4>],
    [(Group::Unknown(0x68), 0x65d0), ThreeDLineCoordinates => Repeated<FloatingPoint64, 6>],
    [(Group::Unknown(0x68), 0x65e0), TwoDPlaneCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x65f0), TwoDPlaneIntersection => Repeated<FloatingPoint64, 4>],
    [(Group::Unknown(0x68), 0x6610), ThreeDPlaneOrigin => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x68), 0x6620), ThreeDPlaneNormal => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x68), 0x7001), ModelModification => CodeString],
    [(Group::Unknown(0x68), 0x7002), ModelMirroring => CodeString],
    [(Group::Unknown(0x68), 0x7003), ModelUsageCodeSequence => ItemSequence],
    [(Group::Unknown(0x68), 0x7004), ModelGroupUID => UniqueIdentifier],
    [(Group::Unknown(0x68), 0x7005), RelativeURIReferenceWithinEncapsulatedDocument => UniversalResource],
    [(Group::Unknown(0x6a), 0x1), AnnotationCoordinateType => CodeString],
    [(Group::Unknown(0x6a), 0x2), AnnotationGroupSequence => ItemSequence],
    [(Group::Unknown(0x6a), 0x3), AnnotationGroupUID => UniqueIdentifier],
    [(Group::Unknown(0x6a), 0x5), AnnotationGroupLabel => LongString],
    [(Group::Unknown(0x6a), 0x6), AnnotationGroupDescription => UnlimitedText],
    [(Group::Unknown(0x6a), 0x7), AnnotationGroupGenerationType => CodeString],
    [(Group::Unknown(0x6a), 0x8), AnnotationGroupAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x6a), 0x9), AnnotationPropertyCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x6a), 0xa), AnnotationPropertyTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x6a), 0xb), AnnotationPropertyTypeModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x6a), 0xc), NumberOfAnnotations => UnsignedLong],
    [(Group::Unknown(0x6a), 0xd), AnnotationAppliesToAllOpticalPaths => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x6a), 0xe), ReferencedOpticalPathIdentifier => Delimited<ShortString>],
    [(Group::Unknown(0x6a), 0xf), AnnotationAppliesToAllZPlanes => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x6a), 0x10), CommonZCoordinateValue => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x6a), 0x11), AnnotationIndexList => OtherLong],
    [(Group::Unknown(0x70), 0x1), GraphicAnnotationSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x2), GraphicLayer => CodeString],
    [(Group::Unknown(0x70), 0x3), BoundingBoxAnnotationUnits => CodeString],
    [(Group::Unknown(0x70), 0x4), AnchorPointAnnotationUnits => CodeString],
    [(Group::Unknown(0x70), 0x5), GraphicAnnotationUnits => CodeString],
    [(Group::Unknown(0x70), 0x6), UnformattedTextValue => ShortText],
    [(Group::Unknown(0x70), 0x8), TextObjectSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x9), GraphicObjectSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x10), BoundingBoxTopLeftHandCorner => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x70), 0x11), BoundingBoxBottomRightHandCorner => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x70), 0x12), BoundingBoxTextHorizontalJustification => CodeString],
    [(Group::Unknown(0x70), 0x14), AnchorPoint => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x70), 0x15), AnchorPointVisibility => CodeString],
    [(Group::Unknown(0x70), 0x20), GraphicDimensions => UnsignedShort],
    [(Group::Unknown(0x70), 0x21), NumberOfGraphicPoints => UnsignedShort],
    /// Multiplicity is 2-n
    [(Group::Unknown(0x70), 0x22), GraphicData => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x70), 0x23), GraphicType => CodeString],
    [(Group::Unknown(0x70), 0x24), GraphicFilled => CodeString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x70), 0x40), ImageRotationRetired => IntegerString],
    [(Group::Unknown(0x70), 0x41), ImageHorizontalFlip => CodeString],
    [(Group::Unknown(0x70), 0x42), ImageRotation => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x70), 0x50), DisplayedAreaTopLeftHandCornerTrial => Repeated<UnsignedShort, 2>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x70), 0x51), DisplayedAreaBottomRightHandCornerTrial => Repeated<UnsignedShort, 2>],
    [(Group::Unknown(0x70), 0x52), DisplayedAreaTopLeftHandCorner => Repeated<SignedLong, 2>],
    [(Group::Unknown(0x70), 0x53), DisplayedAreaBottomRightHandCorner => Repeated<SignedLong, 2>],
    [(Group::Unknown(0x70), 0x5a), DisplayedAreaSelectionSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x60), GraphicLayerSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x62), GraphicLayerOrder => IntegerString],
    [(Group::Unknown(0x70), 0x66), GraphicLayerRecommendedDisplayGrayscaleValue => UnsignedShort],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x70), 0x67), GraphicLayerRecommendedDisplayRGBValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x70), 0x68), GraphicLayerDescription => LongString],
    [(Group::Unknown(0x70), 0x80), ContentLabel => CodeString],
    [(Group::Unknown(0x70), 0x81), ContentDescription => LongString],
    [(Group::Unknown(0x70), 0x82), PresentationCreationDate => Date],
    [(Group::Unknown(0x70), 0x83), PresentationCreationTime => Time],
    [(Group::Unknown(0x70), 0x84), ContentCreatorName => PersonName],
    [(Group::Unknown(0x70), 0x86), ContentCreatorIdentificationCodeSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x87), AlternateContentDescriptionSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x100), PresentationSizeMode => CodeString],
    [(Group::Unknown(0x70), 0x101), PresentationPixelSpacing => Delimited<DecimalString>],
    [(Group::Unknown(0x70), 0x102), PresentationPixelAspectRatio => Delimited<IntegerString>],
    [(Group::Unknown(0x70), 0x103), PresentationPixelMagnificationRatio => FloatingPoint32],
    [(Group::Unknown(0x70), 0x207), GraphicGroupLabel => LongString],
    [(Group::Unknown(0x70), 0x208), GraphicGroupDescription => ShortText],
    [(Group::Unknown(0x70), 0x209), CompoundGraphicSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x226), CompoundGraphicInstanceID => UnsignedLong],
    [(Group::Unknown(0x70), 0x227), FontName => LongString],
    [(Group::Unknown(0x70), 0x228), FontNameType => CodeString],
    [(Group::Unknown(0x70), 0x229), CSSFontName => LongString],
    [(Group::Unknown(0x70), 0x230), RotationAngle => FloatingPoint64],
    [(Group::Unknown(0x70), 0x231), TextStyleSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x232), LineStyleSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x233), FillStyleSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x234), GraphicGroupSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x241), TextColorCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x70), 0x242), HorizontalAlignment => CodeString],
    [(Group::Unknown(0x70), 0x243), VerticalAlignment => CodeString],
    [(Group::Unknown(0x70), 0x244), ShadowStyle => CodeString],
    [(Group::Unknown(0x70), 0x245), ShadowOffsetX => FloatingPoint32],
    [(Group::Unknown(0x70), 0x246), ShadowOffsetY => FloatingPoint32],
    [(Group::Unknown(0x70), 0x247), ShadowColorCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x70), 0x248), Underlined => CodeString],
    [(Group::Unknown(0x70), 0x249), Bold => CodeString],
    [(Group::Unknown(0x70), 0x250), Italic => CodeString],
    [(Group::Unknown(0x70), 0x251), PatternOnColorCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x70), 0x252), PatternOffColorCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x70), 0x253), LineThickness => FloatingPoint32],
    [(Group::Unknown(0x70), 0x254), LineDashingStyle => CodeString],
    [(Group::Unknown(0x70), 0x255), LinePattern => UnsignedLong],
    [(Group::Unknown(0x70), 0x256), FillPattern => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x70), 0x257), FillMode => CodeString],
    [(Group::Unknown(0x70), 0x258), ShadowOpacity => FloatingPoint32],
    [(Group::Unknown(0x70), 0x261), GapLength => FloatingPoint32],
    [(Group::Unknown(0x70), 0x262), DiameterOfVisibility => FloatingPoint32],
    [(Group::Unknown(0x70), 0x273), RotationPoint => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x70), 0x274), TickAlignment => CodeString],
    [(Group::Unknown(0x70), 0x278), ShowTickLabel => CodeString],
    [(Group::Unknown(0x70), 0x279), TickLabelAlignment => CodeString],
    [(Group::Unknown(0x70), 0x282), CompoundGraphicUnits => CodeString],
    [(Group::Unknown(0x70), 0x284), PatternOnOpacity => FloatingPoint32],
    [(Group::Unknown(0x70), 0x285), PatternOffOpacity => FloatingPoint32],
    [(Group::Unknown(0x70), 0x287), MajorTicksSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x288), TickPosition => FloatingPoint32],
    [(Group::Unknown(0x70), 0x289), TickLabel => ShortString],
    [(Group::Unknown(0x70), 0x294), CompoundGraphicType => CodeString],
    [(Group::Unknown(0x70), 0x295), GraphicGroupID => UnsignedLong],
    [(Group::Unknown(0x70), 0x306), ShapeType => CodeString],
    [(Group::Unknown(0x70), 0x308), RegistrationSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x309), MatrixRegistrationSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x30a), MatrixSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x30b), FrameOfReferenceToDisplayedCoordinateSystemTransformationMatrix => Repeated<FloatingPoint64, 16>],
    [(Group::Unknown(0x70), 0x30c), FrameOfReferenceTransformationMatrixType => CodeString],
    [(Group::Unknown(0x70), 0x30d), RegistrationTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x30f), FiducialDescription => ShortText],
    [(Group::Unknown(0x70), 0x310), FiducialIdentifier => ShortString],
    [(Group::Unknown(0x70), 0x311), FiducialIdentifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x312), ContourUncertaintyRadius => FloatingPoint64],
    [(Group::Unknown(0x70), 0x314), UsedFiducialsSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x315), UsedRTStructureSetROISequence => ItemSequence],
    [(Group::Unknown(0x70), 0x318), GraphicCoordinatesDataSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x31a), FiducialUID => UniqueIdentifier],
    [(Group::Unknown(0x70), 0x31b), ReferencedFiducialUID => UniqueIdentifier],
    [(Group::Unknown(0x70), 0x31c), FiducialSetSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x31e), FiducialSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x31f), FiducialsPropertyCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x401), GraphicLayerRecommendedDisplayCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x70), 0x402), BlendingSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x403), RelativeOpacity => FloatingPoint32],
    [(Group::Unknown(0x70), 0x404), ReferencedSpatialRegistrationSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x405), BlendingPosition => CodeString],
    [(Group::Unknown(0x70), 0x1101), PresentationDisplayCollectionUID => UniqueIdentifier],
    [(Group::Unknown(0x70), 0x1102), PresentationSequenceCollectionUID => UniqueIdentifier],
    [(Group::Unknown(0x70), 0x1103), PresentationSequencePositionIndex => UnsignedShort],
    [(Group::Unknown(0x70), 0x1104), RenderedImageReferenceSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1201), VolumetricPresentationStateInputSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1202), PresentationInputType => CodeString],
    [(Group::Unknown(0x70), 0x1203), InputSequencePositionIndex => UnsignedShort],
    [(Group::Unknown(0x70), 0x1204), Crop => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x70), 0x1205), CroppingSpecificationIndex => Trailing<UnsignedShort>],
    /// NOTE: RET (2017a)
    [(Group::Unknown(0x70), 0x1206), CompositingMethod => CodeString],
    [(Group::Unknown(0x70), 0x1207), VolumetricPresentationInputNumber => UnsignedShort],
    [(Group::Unknown(0x70), 0x1208), ImageVolumeGeometry => CodeString],
    [(Group::Unknown(0x70), 0x1209), VolumetricPresentationInputSetUID => UniqueIdentifier],
    [(Group::Unknown(0x70), 0x120a), VolumetricPresentationInputSetSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x120b), GlobalCrop => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x70), 0x120c), GlobalCroppingSpecificationIndex => Trailing<UnsignedShort>],
    [(Group::Unknown(0x70), 0x120d), RenderingMethod => CodeString],
    [(Group::Unknown(0x70), 0x1301), VolumeCroppingSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1302), VolumeCroppingMethod => CodeString],
    [(Group::Unknown(0x70), 0x1303), BoundingBoxCrop => Repeated<FloatingPoint64, 6>],
    [(Group::Unknown(0x70), 0x1304), ObliqueCroppingPlaneSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1305), Plane => Repeated<FloatingPoint64, 4>],
    [(Group::Unknown(0x70), 0x1306), PlaneNormal => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1309), CroppingSpecificationNumber => UnsignedShort],
    [(Group::Unknown(0x70), 0x1501), MultiPlanarReconstructionStyle => CodeString],
    [(Group::Unknown(0x70), 0x1502), MPRThicknessType => CodeString],
    [(Group::Unknown(0x70), 0x1503), MPRSlabThickness => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1505), MPRTopLeftHandCorner => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1507), MPRViewWidthDirection => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1508), MPRViewWidth => FloatingPoint64],
    [(Group::Unknown(0x70), 0x150c), NumberOfVolumetricCurvePoints => UnsignedLong],
    [(Group::Unknown(0x70), 0x150d), VolumetricCurvePoints => OtherDouble],
    [(Group::Unknown(0x70), 0x1511), MPRViewHeightDirection => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1512), MPRViewHeight => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1602), RenderProjection => CodeString],
    [(Group::Unknown(0x70), 0x1603), ViewpointPosition => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1604), ViewpointLookAtPoint => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1605), ViewpointUpDirection => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1606), RenderFieldOfView => Repeated<FloatingPoint64, 6>],
    [(Group::Unknown(0x70), 0x1607), SamplingStepSize => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1701), ShadingStyle => CodeString],
    [(Group::Unknown(0x70), 0x1702), AmbientReflectionIntensity => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1703), LightDirection => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x70), 0x1704), DiffuseReflectionIntensity => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1705), SpecularReflectionIntensity => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1706), Shininess => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1801), PresentationStateClassificationComponentSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1802), ComponentType => CodeString],
    [(Group::Unknown(0x70), 0x1803), ComponentInputSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1804), VolumetricPresentationInputIndex => UnsignedShort],
    [(Group::Unknown(0x70), 0x1805), PresentationStateCompositorComponentSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1806), WeightingTransferFunctionSequence => ItemSequence],
    /// NOTE: RET (2024a)
    [(Group::Unknown(0x70), 0x1807), WeightingLookupTableDescriptor => Repeated<UnsignedShort, 3>],
    /// NOTE: RET (2024a)
    [(Group::Unknown(0x70), 0x1808), WeightingLookupTableData => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x70), 0x1901), VolumetricAnnotationSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1903), ReferencedStructuredContextSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1904), ReferencedContentItem => UniqueIdentifier],
    [(Group::Unknown(0x70), 0x1905), VolumetricPresentationInputAnnotationSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1907), AnnotationClipping => CodeString],
    [(Group::Unknown(0x70), 0x1a01), PresentationAnimationStyle => CodeString],
    [(Group::Unknown(0x70), 0x1a03), RecommendedAnimationRate => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1a04), AnimationCurveSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1a05), AnimationStepSize => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1a06), SwivelRange => FloatingPoint64],
    [(Group::Unknown(0x70), 0x1a07), VolumetricCurveUpDirections => OtherDouble],
    [(Group::Unknown(0x70), 0x1a08), VolumeStreamSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1a09), RGBATransferFunctionDescription => LongString],
    [(Group::Unknown(0x70), 0x1b01), AdvancedBlendingSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1b02), BlendingInputNumber => UnsignedShort],
    [(Group::Unknown(0x70), 0x1b03), BlendingDisplayInputSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1b04), BlendingDisplaySequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1b06), BlendingMode => CodeString],
    [(Group::Unknown(0x70), 0x1b07), TimeSeriesBlending => CodeString],
    [(Group::Unknown(0x70), 0x1b08), GeometryForDisplay => CodeString],
    [(Group::Unknown(0x70), 0x1b11), ThresholdSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1b12), ThresholdValueSequence => ItemSequence],
    [(Group::Unknown(0x70), 0x1b13), ThresholdType => CodeString],
    [(Group::Unknown(0x70), 0x1b14), ThresholdValue => FloatingPoint64],
    [(Group::Unknown(0x72), 0x2), HangingProtocolName => ShortString],
    [(Group::Unknown(0x72), 0x4), HangingProtocolDescription => LongString],
    [(Group::Unknown(0x72), 0x6), HangingProtocolLevel => CodeString],
    [(Group::Unknown(0x72), 0x8), HangingProtocolCreator => LongString],
    [(Group::Unknown(0x72), 0xa), HangingProtocolCreationDateTime => DateTime],
    [(Group::Unknown(0x72), 0xc), HangingProtocolDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x72), 0xe), HangingProtocolUserIdentificationCodeSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x10), HangingProtocolUserGroupName => LongString],
    [(Group::Unknown(0x72), 0x12), SourceHangingProtocolSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x14), NumberOfPriorsReferenced => UnsignedShort],
    [(Group::Unknown(0x72), 0x20), ImageSetsSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x22), ImageSetSelectorSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x24), ImageSetSelectorUsageFlag => CodeString],
    [(Group::Unknown(0x72), 0x26), SelectorAttribute => AttributeTag],
    [(Group::Unknown(0x72), 0x28), SelectorValueNumber => UnsignedShort],
    [(Group::Unknown(0x72), 0x30), TimeBasedImageSetsSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x32), ImageSetNumber => UnsignedShort],
    [(Group::Unknown(0x72), 0x34), ImageSetSelectorCategory => CodeString],
    [(Group::Unknown(0x72), 0x38), RelativeTime => Repeated<UnsignedShort, 2>],
    [(Group::Unknown(0x72), 0x3a), RelativeTimeUnits => CodeString],
    [(Group::Unknown(0x72), 0x3c), AbstractPriorValue => Repeated<SignedShort, 2>],
    [(Group::Unknown(0x72), 0x3e), AbstractPriorCodeSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x40), ImageSetLabel => LongString],
    [(Group::Unknown(0x72), 0x50), SelectorAttributeVR => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x52), SelectorSequencePointer => Trailing<AttributeTag>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x54), SelectorSequencePointerPrivateCreator => Delimited<LongString>],
    [(Group::Unknown(0x72), 0x56), SelectorAttributePrivateCreator => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x5e), SelectorAEValue => Delimited<ApplicationEntity>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x5f), SelectorASValue => Delimited<AgeString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x60), SelectorATValue => Trailing<AttributeTag>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x61), SelectorDAValue => Delimited<Date>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x62), SelectorCSValue => Delimited<CodeString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x63), SelectorDTValue => Delimited<DateTime>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x64), SelectorISValue => Delimited<IntegerString>],
    [(Group::Unknown(0x72), 0x65), SelectorOBValue => MaybeSequenced<OtherByte>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x66), SelectorLOValue => Delimited<LongString>],
    [(Group::Unknown(0x72), 0x67), SelectorOFValue => OtherFloat],
    [(Group::Unknown(0x72), 0x68), SelectorLTValue => LongText],
    [(Group::Unknown(0x72), 0x69), SelectorOWValue => OtherWord],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x6a), SelectorPNValue => Delimited<PersonName>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x6b), SelectorTMValue => Delimited<Time>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x6c), SelectorSHValue => Delimited<ShortString>],
    [(Group::Unknown(0x72), 0x6d), SelectorUNValue => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x72), 0x6e), SelectorSTValue => ShortText],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x6f), SelectorUCValue => Delimited<UnlimitedCharacters>],
    [(Group::Unknown(0x72), 0x70), SelectorUTValue => UnlimitedText],
    [(Group::Unknown(0x72), 0x71), SelectorURValue => UniversalResource],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x72), SelectorDSValue => Delimited<DecimalString>],
    [(Group::Unknown(0x72), 0x73), SelectorODValue => OtherDouble],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x74), SelectorFDValue => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x72), 0x75), SelectorOLValue => OtherLong],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x76), SelectorFLValue => Trailing<FloatingPoint32>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x78), SelectorULValue => Trailing<UnsignedLong>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x7a), SelectorUSValue => Trailing<UnsignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x7c), SelectorSLValue => Trailing<SignedLong>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x7e), SelectorSSValue => Trailing<SignedShort>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x7f), SelectorUIValue => Delimited<UniqueIdentifier>],
    [(Group::Unknown(0x72), 0x80), SelectorCodeSequenceValue => ItemSequence],
    [(Group::Unknown(0x72), 0x81), SelectorOVValue => OtherVeryLong],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x82), SelectorSVValue => Trailing<SignedVeryLong>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x83), SelectorUVValue => Trailing<UnsignedVeryLong>],
    [(Group::Unknown(0x72), 0x100), NumberOfScreens => UnsignedShort],
    [(Group::Unknown(0x72), 0x102), NominalScreenDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x104), NumberOfVerticalPixels => UnsignedShort],
    [(Group::Unknown(0x72), 0x106), NumberOfHorizontalPixels => UnsignedShort],
    [(Group::Unknown(0x72), 0x108), DisplayEnvironmentSpatialPosition => Repeated<FloatingPoint64, 4>],
    [(Group::Unknown(0x72), 0x10a), ScreenMinimumGrayscaleBitDepth => UnsignedShort],
    [(Group::Unknown(0x72), 0x10c), ScreenMinimumColorBitDepth => UnsignedShort],
    [(Group::Unknown(0x72), 0x10e), ApplicationMaximumRepaintTime => UnsignedShort],
    [(Group::Unknown(0x72), 0x200), DisplaySetsSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x202), DisplaySetNumber => UnsignedShort],
    [(Group::Unknown(0x72), 0x203), DisplaySetLabel => LongString],
    [(Group::Unknown(0x72), 0x204), DisplaySetPresentationGroup => UnsignedShort],
    [(Group::Unknown(0x72), 0x206), DisplaySetPresentationGroupDescription => LongString],
    [(Group::Unknown(0x72), 0x208), PartialDataDisplayHandling => CodeString],
    [(Group::Unknown(0x72), 0x210), SynchronizedScrollingSequence => ItemSequence],
    /// Multiplicity is 2-n
    [(Group::Unknown(0x72), 0x212), DisplaySetScrollingGroup => Trailing<UnsignedShort>],
    [(Group::Unknown(0x72), 0x214), NavigationIndicatorSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x216), NavigationDisplaySet => UnsignedShort],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x218), ReferenceDisplaySets => Trailing<UnsignedShort>],
    [(Group::Unknown(0x72), 0x300), ImageBoxesSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x302), ImageBoxNumber => UnsignedShort],
    [(Group::Unknown(0x72), 0x304), ImageBoxLayoutType => CodeString],
    [(Group::Unknown(0x72), 0x306), ImageBoxTileHorizontalDimension => UnsignedShort],
    [(Group::Unknown(0x72), 0x308), ImageBoxTileVerticalDimension => UnsignedShort],
    [(Group::Unknown(0x72), 0x310), ImageBoxScrollDirection => CodeString],
    [(Group::Unknown(0x72), 0x312), ImageBoxSmallScrollType => CodeString],
    [(Group::Unknown(0x72), 0x314), ImageBoxSmallScrollAmount => UnsignedShort],
    [(Group::Unknown(0x72), 0x316), ImageBoxLargeScrollType => CodeString],
    [(Group::Unknown(0x72), 0x318), ImageBoxLargeScrollAmount => UnsignedShort],
    [(Group::Unknown(0x72), 0x320), ImageBoxOverlapPriority => UnsignedShort],
    [(Group::Unknown(0x72), 0x330), CineRelativeToRealTime => FloatingPoint64],
    [(Group::Unknown(0x72), 0x400), FilterOperationsSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x402), FilterByCategory => CodeString],
    [(Group::Unknown(0x72), 0x404), FilterByAttributePresence => CodeString],
    [(Group::Unknown(0x72), 0x406), FilterByOperator => CodeString],
    [(Group::Unknown(0x72), 0x420), StructuredDisplayBackgroundCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x72), 0x421), EmptyImageBoxCIELabValue => Repeated<UnsignedShort, 3>],
    [(Group::Unknown(0x72), 0x422), StructuredDisplayImageBoxSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x424), StructuredDisplayTextBoxSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x427), ReferencedFirstFrameSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x430), ImageBoxSynchronizationSequence => ItemSequence],
    /// Multiplicity is 2-n
    [(Group::Unknown(0x72), 0x432), SynchronizedImageBoxList => Trailing<UnsignedShort>],
    [(Group::Unknown(0x72), 0x434), TypeOfSynchronization => CodeString],
    [(Group::Unknown(0x72), 0x500), BlendingOperationType => CodeString],
    [(Group::Unknown(0x72), 0x510), ReformattingOperationType => CodeString],
    [(Group::Unknown(0x72), 0x512), ReformattingThickness => FloatingPoint64],
    [(Group::Unknown(0x72), 0x514), ReformattingInterval => FloatingPoint64],
    [(Group::Unknown(0x72), 0x516), ReformattingOperationInitialViewDirection => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x72), 0x520), ThreeDRenderingType => Delimited<CodeString>],
    [(Group::Unknown(0x72), 0x600), SortingOperationsSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x602), SortByCategory => CodeString],
    [(Group::Unknown(0x72), 0x604), SortingDirection => CodeString],
    [(Group::Unknown(0x72), 0x700), DisplaySetPatientOrientation => Delimited<CodeString>],
    [(Group::Unknown(0x72), 0x702), VOIType => CodeString],
    [(Group::Unknown(0x72), 0x704), PseudoColorType => CodeString],
    [(Group::Unknown(0x72), 0x705), PseudoColorPaletteInstanceReferenceSequence => ItemSequence],
    [(Group::Unknown(0x72), 0x706), ShowGrayscaleInverted => CodeString],
    [(Group::Unknown(0x72), 0x710), ShowImageTrueSizeFlag => CodeString],
    [(Group::Unknown(0x72), 0x712), ShowGraphicAnnotationFlag => CodeString],
    [(Group::Unknown(0x72), 0x714), ShowPatientDemographicsFlag => CodeString],
    [(Group::Unknown(0x72), 0x716), ShowAcquisitionTechniquesFlag => CodeString],
    [(Group::Unknown(0x72), 0x717), DisplaySetHorizontalJustification => CodeString],
    [(Group::Unknown(0x72), 0x718), DisplaySetVerticalJustification => CodeString],
    [(Group::Unknown(0x74), 0x120), ContinuationStartMeterset => FloatingPoint64],
    [(Group::Unknown(0x74), 0x121), ContinuationEndMeterset => FloatingPoint64],
    [(Group::Unknown(0x74), 0x1000), ProcedureStepState => CodeString],
    [(Group::Unknown(0x74), 0x1002), ProcedureStepProgressInformationSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1004), ProcedureStepProgress => DecimalString],
    [(Group::Unknown(0x74), 0x1006), ProcedureStepProgressDescription => ShortText],
    [(Group::Unknown(0x74), 0x1007), ProcedureStepProgressParametersSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1008), ProcedureStepCommunicationsURISequence => ItemSequence],
    [(Group::Unknown(0x74), 0x100a), ContactURI => UniversalResource],
    [(Group::Unknown(0x74), 0x100c), ContactDisplayName => LongString],
    [(Group::Unknown(0x74), 0x100e), ProcedureStepDiscontinuationReasonCodeSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1020), BeamTaskSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1022), BeamTaskType => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x74), 0x1024), BeamOrderIndexTrial => IntegerString],
    [(Group::Unknown(0x74), 0x1025), AutosequenceFlag => CodeString],
    [(Group::Unknown(0x74), 0x1026), TableTopVerticalAdjustedPosition => FloatingPoint64],
    [(Group::Unknown(0x74), 0x1027), TableTopLongitudinalAdjustedPosition => FloatingPoint64],
    [(Group::Unknown(0x74), 0x1028), TableTopLateralAdjustedPosition => FloatingPoint64],
    [(Group::Unknown(0x74), 0x102a), PatientSupportAdjustedAngle => FloatingPoint64],
    [(Group::Unknown(0x74), 0x102b), TableTopEccentricAdjustedAngle => FloatingPoint64],
    [(Group::Unknown(0x74), 0x102c), TableTopPitchAdjustedAngle => FloatingPoint64],
    [(Group::Unknown(0x74), 0x102d), TableTopRollAdjustedAngle => FloatingPoint64],
    [(Group::Unknown(0x74), 0x1030), DeliveryVerificationImageSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1032), VerificationImageTiming => CodeString],
    [(Group::Unknown(0x74), 0x1034), DoubleExposureFlag => CodeString],
    [(Group::Unknown(0x74), 0x1036), DoubleExposureOrdering => CodeString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x74), 0x1038), DoubleExposureMetersetTrial => DecimalString],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x74), 0x103a), DoubleExposureFieldDeltaTrial => Delimited<DecimalString>],
    [(Group::Unknown(0x74), 0x1040), RelatedReferenceRTImageSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1042), GeneralMachineVerificationSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1044), ConventionalMachineVerificationSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1046), IonMachineVerificationSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1048), FailedAttributesSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x104a), OverriddenAttributesSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x104c), ConventionalControlPointVerificationSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x104e), IonControlPointVerificationSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1050), AttributeOccurrenceSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1052), AttributeOccurrencePointer => AttributeTag],
    [(Group::Unknown(0x74), 0x1054), AttributeItemSelector => UnsignedLong],
    [(Group::Unknown(0x74), 0x1056), AttributeOccurrencePrivateCreator => LongString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x74), 0x1057), SelectorSequencePointerItems => Delimited<IntegerString>],
    [(Group::Unknown(0x74), 0x1200), ScheduledProcedureStepPriority => CodeString],
    [(Group::Unknown(0x74), 0x1202), WorklistLabel => LongString],
    [(Group::Unknown(0x74), 0x1204), ProcedureStepLabel => LongString],
    [(Group::Unknown(0x74), 0x1210), ScheduledProcessingParametersSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1212), PerformedProcessingParametersSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1216), UnifiedProcedureStepPerformedProcedureSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x74), 0x1220), RelatedProcedureStepSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x74), 0x1222), ProcedureStepRelationshipType => LongString],
    [(Group::Unknown(0x74), 0x1224), ReplacedProcedureStepSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1230), DeletionLock => LongString],
    [(Group::Unknown(0x74), 0x1234), ReceivingAE => ApplicationEntity],
    [(Group::Unknown(0x74), 0x1236), RequestingAE => ApplicationEntity],
    [(Group::Unknown(0x74), 0x1238), ReasonForCancellation => LongText],
    [(Group::Unknown(0x74), 0x1242), SCPStatus => CodeString],
    [(Group::Unknown(0x74), 0x1244), SubscriptionListStatus => CodeString],
    [(Group::Unknown(0x74), 0x1246), UnifiedProcedureStepListStatus => CodeString],
    [(Group::Unknown(0x74), 0x1324), BeamOrderIndex => UnsignedLong],
    [(Group::Unknown(0x74), 0x1338), DoubleExposureMeterset => FloatingPoint64],
    [(Group::Unknown(0x74), 0x133a), DoubleExposureFieldDelta => Repeated<FloatingPoint64, 4>],
    [(Group::Unknown(0x74), 0x1401), BrachyTaskSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1402), ContinuationStartTotalReferenceAirKerma => DecimalString],
    [(Group::Unknown(0x74), 0x1403), ContinuationEndTotalReferenceAirKerma => DecimalString],
    [(Group::Unknown(0x74), 0x1404), ContinuationPulseNumber => IntegerString],
    [(Group::Unknown(0x74), 0x1405), ChannelDeliveryOrderSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x1406), ReferencedChannelNumber => IntegerString],
    [(Group::Unknown(0x74), 0x1407), StartCumulativeTimeWeight => DecimalString],
    [(Group::Unknown(0x74), 0x1408), EndCumulativeTimeWeight => DecimalString],
    [(Group::Unknown(0x74), 0x1409), OmittedChannelSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x140a), ReasonForChannelOmission => CodeString],
    [(Group::Unknown(0x74), 0x140b), ReasonForChannelOmissionDescription => LongString],
    [(Group::Unknown(0x74), 0x140c), ChannelDeliveryOrderIndex => IntegerString],
    [(Group::Unknown(0x74), 0x140d), ChannelDeliveryContinuationSequence => ItemSequence],
    [(Group::Unknown(0x74), 0x140e), OmittedApplicationSetupSequence => ItemSequence],
    [(Group::Unknown(0x76), 0x1), ImplantAssemblyTemplateName => LongString],
    [(Group::Unknown(0x76), 0x3), ImplantAssemblyTemplateIssuer => LongString],
    [(Group::Unknown(0x76), 0x6), ImplantAssemblyTemplateVersion => LongString],
    [(Group::Unknown(0x76), 0x8), ReplacedImplantAssemblyTemplateSequence => ItemSequence],
    [(Group::Unknown(0x76), 0xa), ImplantAssemblyTemplateType => CodeString],
    [(Group::Unknown(0x76), 0xc), OriginalImplantAssemblyTemplateSequence => ItemSequence],
    [(Group::Unknown(0x76), 0xe), DerivationImplantAssemblyTemplateSequence => ItemSequence],
    [(Group::Unknown(0x76), 0x10), ImplantAssemblyTemplateTargetAnatomySequence => ItemSequence],
    [(Group::Unknown(0x76), 0x20), ProcedureTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x76), 0x30), SurgicalTechnique => LongString],
    [(Group::Unknown(0x76), 0x32), ComponentTypesSequence => ItemSequence],
    [(Group::Unknown(0x76), 0x34), ComponentTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x76), 0x36), ExclusiveComponentType => CodeString],
    [(Group::Unknown(0x76), 0x38), MandatoryComponentType => CodeString],
    [(Group::Unknown(0x76), 0x40), ComponentSequence => ItemSequence],
    [(Group::Unknown(0x76), 0x55), ComponentID => UnsignedShort],
    [(Group::Unknown(0x76), 0x60), ComponentAssemblySequence => ItemSequence],
    [(Group::Unknown(0x76), 0x70), Component1ReferencedID => UnsignedShort],
    [(Group::Unknown(0x76), 0x80), Component1ReferencedMatingFeatureSetID => UnsignedShort],
    [(Group::Unknown(0x76), 0x90), Component1ReferencedMatingFeatureID => UnsignedShort],
    [(Group::Unknown(0x76), 0xa0), Component2ReferencedID => UnsignedShort],
    [(Group::Unknown(0x76), 0xb0), Component2ReferencedMatingFeatureSetID => UnsignedShort],
    [(Group::Unknown(0x76), 0xc0), Component2ReferencedMatingFeatureID => UnsignedShort],
    [(Group::Unknown(0x78), 0x1), ImplantTemplateGroupName => LongString],
    [(Group::Unknown(0x78), 0x10), ImplantTemplateGroupDescription => ShortText],
    [(Group::Unknown(0x78), 0x20), ImplantTemplateGroupIssuer => LongString],
    [(Group::Unknown(0x78), 0x24), ImplantTemplateGroupVersion => LongString],
    [(Group::Unknown(0x78), 0x26), ReplacedImplantTemplateGroupSequence => ItemSequence],
    [(Group::Unknown(0x78), 0x28), ImplantTemplateGroupTargetAnatomySequence => ItemSequence],
    [(Group::Unknown(0x78), 0x2a), ImplantTemplateGroupMembersSequence => ItemSequence],
    [(Group::Unknown(0x78), 0x2e), ImplantTemplateGroupMemberID => UnsignedShort],
    [(Group::Unknown(0x78), 0x50), ThreeDImplantTemplateGroupMemberMatchingPoint => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x78), 0x60), ThreeDImplantTemplateGroupMemberMatchingAxes => Repeated<FloatingPoint64, 9>],
    [(Group::Unknown(0x78), 0x70), ImplantTemplateGroupMemberMatching2DCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x78), 0x90), TwoDImplantTemplateGroupMemberMatchingPoint => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x78), 0xa0), TwoDImplantTemplateGroupMemberMatchingAxes => Repeated<FloatingPoint64, 4>],
    [(Group::Unknown(0x78), 0xb0), ImplantTemplateGroupVariationDimensionSequence => ItemSequence],
    [(Group::Unknown(0x78), 0xb2), ImplantTemplateGroupVariationDimensionName => LongString],
    [(Group::Unknown(0x78), 0xb4), ImplantTemplateGroupVariationDimensionRankSequence => ItemSequence],
    [(Group::Unknown(0x78), 0xb6), ReferencedImplantTemplateGroupMemberID => UnsignedShort],
    [(Group::Unknown(0x78), 0xb8), ImplantTemplateGroupVariationDimensionRank => UnsignedShort],
    [(Group::Unknown(0x80), 0x1), SurfaceScanAcquisitionTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x80), 0x2), SurfaceScanModeCodeSequence => ItemSequence],
    [(Group::Unknown(0x80), 0x3), RegistrationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x80), 0x4), ShotDurationTime => FloatingPoint64],
    [(Group::Unknown(0x80), 0x5), ShotOffsetTime => FloatingPoint64],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x80), 0x6), SurfacePointPresentationValueData => Trailing<UnsignedShort>],
    /// Multiplicity is 3-3n
    [(Group::Unknown(0x80), 0x7), SurfacePointColorCIELabValueData => Trailing<UnsignedShort>],
    [(Group::Unknown(0x80), 0x8), UVMappingSequence => ItemSequence],
    [(Group::Unknown(0x80), 0x9), TextureLabel => ShortString],
    [(Group::Unknown(0x80), 0x10), UValueData => OtherFloat],
    [(Group::Unknown(0x80), 0x11), VValueData => OtherFloat],
    [(Group::Unknown(0x80), 0x12), ReferencedTextureSequence => ItemSequence],
    [(Group::Unknown(0x80), 0x13), ReferencedSurfaceDataSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x1), AssessmentSummary => CodeString],
    [(Group::Unknown(0x82), 0x3), AssessmentSummaryDescription => UnlimitedText],
    [(Group::Unknown(0x82), 0x4), AssessedSOPInstanceSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x5), ReferencedComparisonSOPInstanceSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x6), NumberOfAssessmentObservations => UnsignedLong],
    [(Group::Unknown(0x82), 0x7), AssessmentObservationsSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x8), ObservationSignificance => CodeString],
    [(Group::Unknown(0x82), 0xa), ObservationDescription => UnlimitedText],
    [(Group::Unknown(0x82), 0xc), StructuredConstraintObservationSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x10), AssessedAttributeValueSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x16), AssessmentSetID => LongString],
    [(Group::Unknown(0x82), 0x17), AssessmentRequesterSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x18), SelectorAttributeName => LongString],
    [(Group::Unknown(0x82), 0x19), SelectorAttributeKeyword => LongString],
    [(Group::Unknown(0x82), 0x21), AssessmentTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x22), ObservationBasisCodeSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x23), AssessmentLabel => LongString],
    [(Group::Unknown(0x82), 0x32), ConstraintType => CodeString],
    [(Group::Unknown(0x82), 0x33), SpecificationSelectionGuidance => UnlimitedText],
    [(Group::Unknown(0x82), 0x34), ConstraintValueSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x35), RecommendedDefaultValueSequence => ItemSequence],
    [(Group::Unknown(0x82), 0x36), ConstraintViolationSignificance => CodeString],
    [(Group::Unknown(0x82), 0x37), ConstraintViolationCondition => UnlimitedText],
    [(Group::Unknown(0x82), 0x38), ModifiableConstraintFlag => CodeString],
    [(Group::Unknown(0x88), 0x130), StorageMediaFileSetID => ShortString],
    [(Group::Unknown(0x88), 0x140), StorageMediaFileSetUID => UniqueIdentifier],
    [(Group::Unknown(0x88), 0x200), IconImageSequence => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x88), 0x904), TopicTitle => LongString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x88), 0x906), TopicSubject => ShortText],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x88), 0x910), TopicAuthor => LongString],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-32
    [(Group::Unknown(0x88), 0x912), TopicKeywords => Delimited<LongString>],
    [(Group::Unknown(0x100), 0x410), SOPInstanceStatus => CodeString],
    [(Group::Unknown(0x100), 0x420), SOPAuthorizationDateTime => DateTime],
    [(Group::Unknown(0x100), 0x424), SOPAuthorizationComment => LongText],
    [(Group::Unknown(0x100), 0x426), AuthorizationEquipmentCertificationNumber => LongString],
    [(Group::Unknown(0x400), 0x5), MACIDNumber => UnsignedShort],
    [(Group::Unknown(0x400), 0x10), MACCalculationTransferSyntaxUID => UniqueIdentifier],
    [(Group::Unknown(0x400), 0x15), MACAlgorithm => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x400), 0x20), DataElementsSigned => Trailing<AttributeTag>],
    [(Group::Unknown(0x400), 0x100), DigitalSignatureUID => UniqueIdentifier],
    [(Group::Unknown(0x400), 0x105), DigitalSignatureDateTime => DateTime],
    [(Group::Unknown(0x400), 0x110), CertificateType => CodeString],
    [(Group::Unknown(0x400), 0x115), CertificateOfSigner => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x400), 0x120), Signature => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x400), 0x305), CertifiedTimestampType => CodeString],
    [(Group::Unknown(0x400), 0x310), CertifiedTimestamp => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x400), 0x401), DigitalSignaturePurposeCodeSequence => ItemSequence],
    [(Group::Unknown(0x400), 0x402), ReferencedDigitalSignatureSequence => ItemSequence],
    [(Group::Unknown(0x400), 0x403), ReferencedSOPInstanceMACSequence => ItemSequence],
    [(Group::Unknown(0x400), 0x404), MAC => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x400), 0x500), EncryptedAttributesSequence => ItemSequence],
    [(Group::Unknown(0x400), 0x510), EncryptedContentTransferSyntaxUID => UniqueIdentifier],
    [(Group::Unknown(0x400), 0x520), EncryptedContent => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x400), 0x550), ModifiedAttributesSequence => ItemSequence],
    [(Group::Unknown(0x400), 0x551), NonconformingModifiedAttributesSequence => ItemSequence],
    [(Group::Unknown(0x400), 0x552), NonconformingDataElementValue => MaybeSequenced<OtherByte>],
    [(Group::Unknown(0x400), 0x561), OriginalAttributesSequence => ItemSequence],
    [(Group::Unknown(0x400), 0x562), AttributeModificationDateTime => DateTime],
    [(Group::Unknown(0x400), 0x563), ModifyingSystem => LongString],
    [(Group::Unknown(0x400), 0x564), SourceOfPreviousValues => LongString],
    [(Group::Unknown(0x400), 0x565), ReasonForTheAttributeModification => CodeString],
    [(Group::Unknown(0x400), 0x600), InstanceOriginStatus => CodeString],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x1000), @<tag> 0x0..=0xfff0), EscapeTriplet => Repeated<UnsignedShort, 3>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x1000), @<tag> 0x1..=0xfff1), RunLengthTriplet => Repeated<UnsignedShort, 3>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x1000), @<tag> 0x2..=0xfff2), HuffmanTableSize => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x1000), @<tag> 0x3..=0xfff3), HuffmanTableTriplet => Repeated<UnsignedShort, 3>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x1000), @<tag> 0x4..=0xfff4), ShiftTableSize => UnsignedShort],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x1000), @<tag> 0x5..=0xfff5), ShiftTableTriplet => Repeated<UnsignedShort, 3>],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x1010), @<tag> 0x0..=0xffff), ZonalMap => Trailing<UnsignedShort>],
    [(Group::Unknown(0x2000), 0x10), NumberOfCopies => IntegerString],
    [(Group::Unknown(0x2000), 0x1e), PrinterConfigurationSequence => ItemSequence],
    [(Group::Unknown(0x2000), 0x20), PrintPriority => CodeString],
    [(Group::Unknown(0x2000), 0x30), MediumType => CodeString],
    [(Group::Unknown(0x2000), 0x40), FilmDestination => CodeString],
    [(Group::Unknown(0x2000), 0x50), FilmSessionLabel => LongString],
    [(Group::Unknown(0x2000), 0x60), MemoryAllocation => IntegerString],
    [(Group::Unknown(0x2000), 0x61), MaximumMemoryAllocation => IntegerString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2000), 0x62), ColorImagePrintingFlag => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2000), 0x63), CollationFlag => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2000), 0x65), AnnotationFlag => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2000), 0x67), ImageOverlayFlag => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2000), 0x69), PresentationLUTFlag => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2000), 0x6a), ImageBoxPresentationLUTFlag => CodeString],
    [(Group::Unknown(0x2000), 0xa0), MemoryBitDepth => UnsignedShort],
    [(Group::Unknown(0x2000), 0xa1), PrintingBitDepth => UnsignedShort],
    [(Group::Unknown(0x2000), 0xa2), MediaInstalledSequence => ItemSequence],
    [(Group::Unknown(0x2000), 0xa4), OtherMediaAvailableSequence => ItemSequence],
    [(Group::Unknown(0x2000), 0xa8), SupportedImageDisplayFormatsSequence => ItemSequence],
    [(Group::Unknown(0x2000), 0x500), ReferencedFilmBoxSequence => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x2000), 0x510), ReferencedStoredPrintSequence => ItemSequence],
    [(Group::Unknown(0x2010), 0x10), ImageDisplayFormat => ShortText],
    [(Group::Unknown(0x2010), 0x30), AnnotationDisplayFormatID => CodeString],
    [(Group::Unknown(0x2010), 0x40), FilmOrientation => CodeString],
    [(Group::Unknown(0x2010), 0x50), FilmSizeID => CodeString],
    [(Group::Unknown(0x2010), 0x52), PrinterResolutionID => CodeString],
    [(Group::Unknown(0x2010), 0x54), DefaultPrinterResolutionID => CodeString],
    [(Group::Unknown(0x2010), 0x60), MagnificationType => CodeString],
    [(Group::Unknown(0x2010), 0x80), SmoothingType => CodeString],
    [(Group::Unknown(0x2010), 0xa6), DefaultMagnificationType => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x2010), 0xa7), OtherMagnificationTypesAvailable => Delimited<CodeString>],
    [(Group::Unknown(0x2010), 0xa8), DefaultSmoothingType => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x2010), 0xa9), OtherSmoothingTypesAvailable => Delimited<CodeString>],
    [(Group::Unknown(0x2010), 0x100), BorderDensity => CodeString],
    [(Group::Unknown(0x2010), 0x110), EmptyImageDensity => CodeString],
    [(Group::Unknown(0x2010), 0x120), MinDensity => UnsignedShort],
    [(Group::Unknown(0x2010), 0x130), MaxDensity => UnsignedShort],
    [(Group::Unknown(0x2010), 0x140), Trim => CodeString],
    [(Group::Unknown(0x2010), 0x150), ConfigurationInformation => ShortText],
    [(Group::Unknown(0x2010), 0x152), ConfigurationInformationDescription => LongText],
    [(Group::Unknown(0x2010), 0x154), MaximumCollatedFilms => IntegerString],
    [(Group::Unknown(0x2010), 0x15e), Illumination => UnsignedShort],
    [(Group::Unknown(0x2010), 0x160), ReflectedAmbientLight => UnsignedShort],
    [(Group::Unknown(0x2010), 0x376), PrinterPixelSpacing => Delimited<DecimalString>],
    [(Group::Unknown(0x2010), 0x500), ReferencedFilmSessionSequence => ItemSequence],
    [(Group::Unknown(0x2010), 0x510), ReferencedImageBoxSequence => ItemSequence],
    [(Group::Unknown(0x2010), 0x520), ReferencedBasicAnnotationBoxSequence => ItemSequence],
    [(Group::Unknown(0x2020), 0x10), ImageBoxPosition => UnsignedShort],
    [(Group::Unknown(0x2020), 0x20), Polarity => CodeString],
    [(Group::Unknown(0x2020), 0x30), RequestedImageSize => DecimalString],
    [(Group::Unknown(0x2020), 0x40), RequestedDecimateCropBehavior => CodeString],
    [(Group::Unknown(0x2020), 0x50), RequestedResolutionID => CodeString],
    [(Group::Unknown(0x2020), 0xa0), RequestedImageSizeFlag => CodeString],
    [(Group::Unknown(0x2020), 0xa2), DecimateCropResult => CodeString],
    [(Group::Unknown(0x2020), 0x110), BasicGrayscaleImageSequence => ItemSequence],
    [(Group::Unknown(0x2020), 0x111), BasicColorImageSequence => ItemSequence],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x2020), 0x130), ReferencedImageOverlayBoxSequence => ItemSequence],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x2020), 0x140), ReferencedVOILUTBoxSequence => ItemSequence],
    [(Group::Unknown(0x2030), 0x10), AnnotationPosition => UnsignedShort],
    [(Group::Unknown(0x2030), 0x20), TextString => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x10), ReferencedOverlayPlaneSequence => ItemSequence],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-99
    [(Group::Unknown(0x2040), 0x11), ReferencedOverlayPlaneGroups => Trailing<UnsignedShort>],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x20), OverlayPixelDataSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x60), OverlayMagnificationType => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x70), OverlaySmoothingType => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x72), OverlayOrImageMagnification => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x74), MagnifyToNumberOfColumns => UnsignedShort],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x80), OverlayForegroundDensity => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2040), 0x82), OverlayBackgroundDensity => CodeString],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x2040), 0x90), OverlayMode => CodeString],
    /// NOTE: RET (1998)
    [(Group::Unknown(0x2040), 0x100), ThresholdDensity => CodeString],
    /// NOTE: RET (1993)
    [(Group::Unknown(0x2040), 0x500), ReferencedImageBoxSequenceRetired => ItemSequence],
    [(Group::Unknown(0x2050), 0x10), PresentationLUTSequence => ItemSequence],
    [(Group::Unknown(0x2050), 0x20), PresentationLUTShape => CodeString],
    [(Group::Unknown(0x2050), 0x500), ReferencedPresentationLUTSequence => ItemSequence],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x2100), 0x10), PrintJobID => ShortString],
    [(Group::Unknown(0x2100), 0x20), ExecutionStatus => CodeString],
    [(Group::Unknown(0x2100), 0x30), ExecutionStatusInfo => CodeString],
    [(Group::Unknown(0x2100), 0x40), CreationDate => Date],
    [(Group::Unknown(0x2100), 0x50), CreationTime => Time],
    [(Group::Unknown(0x2100), 0x70), Originator => ApplicationEntity],
    [(Group::Unknown(0x2100), 0x140), DestinationAE => ApplicationEntity],
    [(Group::Unknown(0x2100), 0x160), OwnerID => ShortString],
    [(Group::Unknown(0x2100), 0x170), NumberOfFilms => IntegerString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2100), 0x500), ReferencedPrintJobSequencePullStoredPrint => ItemSequence],
    [(Group::Unknown(0x2110), 0x10), PrinterStatus => CodeString],
    [(Group::Unknown(0x2110), 0x20), PrinterStatusInfo => CodeString],
    [(Group::Unknown(0x2110), 0x30), PrinterName => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2110), 0x99), PrintQueueID => ShortString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2120), 0x10), QueueStatus => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2120), 0x50), PrintJobDescriptionSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2120), 0x70), ReferencedPrintJobSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2130), 0x10), PrintManagementCapabilitiesSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2130), 0x15), PrinterCharacteristicsSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2130), 0x30), FilmBoxContentSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2130), 0x40), ImageBoxContentSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2130), 0x50), AnnotationContentSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2130), 0x60), ImageOverlayBoxContentSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x2130), 0x80), PresentationLUTContentSequence => ItemSequence],
    [(Group::Unknown(0x2130), 0xa0), ProposedStudySequence => ItemSequence],
    [(Group::Unknown(0x2130), 0xc0), OriginalImageSequence => ItemSequence],
    [(Group::Unknown(0x2200), 0x1), LabelUsingInformationExtractedFromInstances => CodeString],
    [(Group::Unknown(0x2200), 0x2), LabelText => UnlimitedText],
    [(Group::Unknown(0x2200), 0x3), LabelStyleSelection => CodeString],
    [(Group::Unknown(0x2200), 0x4), MediaDisposition => LongText],
    [(Group::Unknown(0x2200), 0x5), BarcodeValue => LongText],
    [(Group::Unknown(0x2200), 0x6), BarcodeSymbology => CodeString],
    [(Group::Unknown(0x2200), 0x7), AllowMediaSplitting => CodeString],
    [(Group::Unknown(0x2200), 0x8), IncludeNonDICOMObjects => CodeString],
    [(Group::Unknown(0x2200), 0x9), IncludeDisplayApplication => CodeString],
    [(Group::Unknown(0x2200), 0xa), PreserveCompositeInstancesAfterMediaCreation => CodeString],
    [(Group::Unknown(0x2200), 0xb), TotalNumberOfPiecesOfMediaCreated => UnsignedShort],
    [(Group::Unknown(0x2200), 0xc), RequestedMediaApplicationProfile => LongString],
    [(Group::Unknown(0x2200), 0xd), ReferencedStorageMediaSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x2200), 0xe), FailureAttributes => Trailing<AttributeTag>],
    [(Group::Unknown(0x2200), 0xf), AllowLossyCompression => CodeString],
    [(Group::Unknown(0x2200), 0x20), RequestPriority => CodeString],
    [(Group::Unknown(0x3002), 0x2), RTImageLabel => ShortString],
    [(Group::Unknown(0x3002), 0x3), RTImageName => LongString],
    [(Group::Unknown(0x3002), 0x4), RTImageDescription => ShortText],
    [(Group::Unknown(0x3002), 0xa), ReportedValuesOrigin => CodeString],
    [(Group::Unknown(0x3002), 0xc), RTImagePlane => CodeString],
    [(Group::Unknown(0x3002), 0xd), XRayImageReceptorTranslation => Delimited<DecimalString>],
    [(Group::Unknown(0x3002), 0xe), XRayImageReceptorAngle => DecimalString],
    [(Group::Unknown(0x3002), 0x10), RTImageOrientation => Delimited<DecimalString>],
    [(Group::Unknown(0x3002), 0x11), ImagePlanePixelSpacing => Delimited<DecimalString>],
    [(Group::Unknown(0x3002), 0x12), RTImagePosition => Delimited<DecimalString>],
    [(Group::Unknown(0x3002), 0x20), RadiationMachineName => ShortString],
    [(Group::Unknown(0x3002), 0x22), RadiationMachineSAD => DecimalString],
    [(Group::Unknown(0x3002), 0x24), RadiationMachineSSD => DecimalString],
    [(Group::Unknown(0x3002), 0x26), RTImageSID => DecimalString],
    [(Group::Unknown(0x3002), 0x28), SourceToReferenceObjectDistance => DecimalString],
    [(Group::Unknown(0x3002), 0x29), FractionNumber => IntegerString],
    [(Group::Unknown(0x3002), 0x30), ExposureSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x32), MetersetExposure => DecimalString],
    [(Group::Unknown(0x3002), 0x34), DiaphragmPosition => Delimited<DecimalString>],
    [(Group::Unknown(0x3002), 0x40), FluenceMapSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x41), FluenceDataSource => CodeString],
    [(Group::Unknown(0x3002), 0x42), FluenceDataScale => DecimalString],
    [(Group::Unknown(0x3002), 0x50), PrimaryFluenceModeSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x51), FluenceMode => CodeString],
    [(Group::Unknown(0x3002), 0x52), FluenceModeID => ShortString],
    [(Group::Unknown(0x3002), 0x100), SelectedFrameNumber => IntegerString],
    [(Group::Unknown(0x3002), 0x101), SelectedFrameFunctionalGroupsSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x102), RTImageFrameGeneralContentSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x103), RTImageFrameContextSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x104), RTImageScopeSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x105), BeamModifierCoordinatesPresenceFlag => CodeString],
    [(Group::Unknown(0x3002), 0x106), StartCumulativeMeterset => FloatingPoint64],
    [(Group::Unknown(0x3002), 0x107), StopCumulativeMeterset => FloatingPoint64],
    [(Group::Unknown(0x3002), 0x108), RTAcquisitionPatientPositionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x109), RTImageFrameImagingDevicePositionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x10a), RTImageFramekVRadiationAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x10b), RTImageFrameMVRadiationAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x10c), RTImageFrameRadiationAcquisitionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x10d), ImagingSourcePositionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x10e), ImageReceptorPositionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x10f), DevicePositionToEquipmentMappingMatrix => Repeated<FloatingPoint64, 16>],
    [(Group::Unknown(0x3002), 0x110), DevicePositionParameterSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x111), ImagingSourceLocationSpecificationType => CodeString],
    [(Group::Unknown(0x3002), 0x112), ImagingDeviceLocationMatrixSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x113), ImagingDeviceLocationParameterSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x114), ImagingApertureSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x115), ImagingApertureSpecificationType => CodeString],
    [(Group::Unknown(0x3002), 0x116), NumberOfAcquisitionDevices => UnsignedShort],
    [(Group::Unknown(0x3002), 0x117), AcquisitionDeviceSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x118), AcquisitionTaskSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x119), AcquisitionTaskWorkitemCodeSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x11a), AcquisitionSubtaskSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x11b), SubtaskWorkitemCodeSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x11c), AcquisitionTaskIndex => UnsignedShort],
    [(Group::Unknown(0x3002), 0x11d), AcquisitionSubtaskIndex => UnsignedShort],
    [(Group::Unknown(0x3002), 0x11e), ReferencedBaselineParametersRTRadiationInstanceSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x11f), PositionAcquisitionTemplateIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x120), PositionAcquisitionTemplateID => ShortText],
    [(Group::Unknown(0x3002), 0x121), PositionAcquisitionTemplateName => LongString],
    [(Group::Unknown(0x3002), 0x122), PositionAcquisitionTemplateCodeSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x123), PositionAcquisitionTemplateDescription => LongText],
    [(Group::Unknown(0x3002), 0x124), AcquisitionTaskApplicabilitySequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x125), ProjectionImagingAcquisitionParameterSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x126), CTImagingAcquisitionParameterSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x127), KVImagingGenerationParametersSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x128), MVImagingGenerationParametersSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x129), AcquisitionSignalType => CodeString],
    [(Group::Unknown(0x3002), 0x12a), AcquisitionMethod => CodeString],
    [(Group::Unknown(0x3002), 0x12b), ScanStartPositionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x12c), ScanStopPositionSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x12d), ImagingSourceToBeamModifierDefinitionPlaneDistance => FloatingPoint64],
    [(Group::Unknown(0x3002), 0x12e), ScanArcType => CodeString],
    [(Group::Unknown(0x3002), 0x12f), DetectorPositioningType => CodeString],
    [(Group::Unknown(0x3002), 0x130), AdditionalRTAccessoryDeviceSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x131), DeviceSpecificAcquisitionParameterSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x132), ReferencedPositionReferenceInstanceSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x133), EnergyDerivationCodeSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x134), MaximumCumulativeMetersetExposure => FloatingPoint64],
    [(Group::Unknown(0x3002), 0x135), AcquisitionInitiationSequence => ItemSequence],
    [(Group::Unknown(0x3002), 0x136), RTConeBeamImagingGeometrySequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x1), DVHType => CodeString],
    [(Group::Unknown(0x3004), 0x2), DoseUnits => CodeString],
    [(Group::Unknown(0x3004), 0x4), DoseType => CodeString],
    [(Group::Unknown(0x3004), 0x5), SpatialTransformOfDose => CodeString],
    [(Group::Unknown(0x3004), 0x6), DoseComment => LongString],
    [(Group::Unknown(0x3004), 0x8), NormalizationPoint => Delimited<DecimalString>],
    [(Group::Unknown(0x3004), 0xa), DoseSummationType => CodeString],
    /// Multiplicity is 2-n
    [(Group::Unknown(0x3004), 0xc), GridFrameOffsetVector => Delimited<DecimalString>],
    [(Group::Unknown(0x3004), 0xe), DoseGridScaling => DecimalString],
    /// NOTE: RET (2022d)
    [(Group::Unknown(0x3004), 0x10), RTDoseROISequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x12), DoseValue => DecimalString],
    /// Multiplicity is 1-3
    [(Group::Unknown(0x3004), 0x14), TissueHeterogeneityCorrection => Delimited<CodeString>],
    [(Group::Unknown(0x3004), 0x16), RecommendedIsodoseLevelSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x20), DoseUnitCodeSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x21), RTDoseInterpretedTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x22), RTDoseInterpretedTypeCodeModifierSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x23), DoseRadiobiologicalInterpretationSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x24), RTDoseIntentCodeSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x40), DVHNormalizationPoint => Delimited<DecimalString>],
    [(Group::Unknown(0x3004), 0x42), DVHNormalizationDoseValue => DecimalString],
    [(Group::Unknown(0x3004), 0x50), DVHSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x52), DVHDoseScaling => DecimalString],
    [(Group::Unknown(0x3004), 0x54), DVHVolumeUnits => CodeString],
    [(Group::Unknown(0x3004), 0x56), DVHNumberOfBins => IntegerString],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x3004), 0x58), DVHData => Delimited<DecimalString>],
    [(Group::Unknown(0x3004), 0x60), DVHReferencedROISequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x62), DVHROIContributionType => CodeString],
    [(Group::Unknown(0x3004), 0x70), DVHMinimumDose => DecimalString],
    [(Group::Unknown(0x3004), 0x72), DVHMaximumDose => DecimalString],
    [(Group::Unknown(0x3004), 0x74), DVHMeanDose => DecimalString],
    [(Group::Unknown(0x3004), 0x7f), DoseCalculationModelName => LongString],
    [(Group::Unknown(0x3004), 0x80), DoseCalculationModelSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x81), DoseCalculationAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x82), CommissioningStatus => CodeString],
    [(Group::Unknown(0x3004), 0x83), DoseCalculationModelParameterSequence => ItemSequence],
    [(Group::Unknown(0x3004), 0x84), DoseDepositionCalculationMedium => CodeString],
    [(Group::Unknown(0x3006), 0x2), StructureSetLabel => ShortString],
    [(Group::Unknown(0x3006), 0x4), StructureSetName => LongString],
    [(Group::Unknown(0x3006), 0x6), StructureSetDescription => ShortText],
    [(Group::Unknown(0x3006), 0x8), StructureSetDate => Date],
    [(Group::Unknown(0x3006), 0x9), StructureSetTime => Time],
    [(Group::Unknown(0x3006), 0x10), ReferencedFrameOfReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x12), RTReferencedStudySequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x14), RTReferencedSeriesSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x16), ContourImageSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x18), PredecessorStructureSetSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x20), StructureSetROISequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x22), ROINumber => IntegerString],
    [(Group::Unknown(0x3006), 0x24), ReferencedFrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x3006), 0x26), ROIName => LongString],
    [(Group::Unknown(0x3006), 0x28), ROIDescription => ShortText],
    [(Group::Unknown(0x3006), 0x2a), ROIDisplayColor => Delimited<IntegerString>],
    [(Group::Unknown(0x3006), 0x2c), ROIVolume => DecimalString],
    [(Group::Unknown(0x3006), 0x2d), ROIDateTime => DateTime],
    [(Group::Unknown(0x3006), 0x2e), ROIObservationDateTime => DateTime],
    [(Group::Unknown(0x3006), 0x30), RTRelatedROISequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x33), RTROIRelationship => CodeString],
    [(Group::Unknown(0x3006), 0x36), ROIGenerationAlgorithm => CodeString],
    [(Group::Unknown(0x3006), 0x37), ROIDerivationAlgorithmIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x38), ROIGenerationDescription => LongString],
    [(Group::Unknown(0x3006), 0x39), ROIContourSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x40), ContourSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x42), ContourGeometricType => CodeString],
    /// NOTE: RET (2020e)
    [(Group::Unknown(0x3006), 0x44), ContourSlabThickness => DecimalString],
    /// NOTE: RET (2020e)
    [(Group::Unknown(0x3006), 0x45), ContourOffsetVector => Delimited<DecimalString>],
    [(Group::Unknown(0x3006), 0x46), NumberOfContourPoints => IntegerString],
    [(Group::Unknown(0x3006), 0x48), ContourNumber => IntegerString],
    /// NOTE: RET (2020e)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3006), 0x49), AttachedContours => Delimited<IntegerString>],
    [(Group::Unknown(0x3006), 0x4a), SourcePixelPlanesCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x4b), SourceSeriesSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x4c), SourceSeriesInformationSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x4d), ROICreatorSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x4e), ROIInterpreterSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x4f), ROIObservationContextCodeSequence => ItemSequence],
    /// Multiplicity is 3-3n
    [(Group::Unknown(0x3006), 0x50), ContourData => Delimited<DecimalString>],
    [(Group::Unknown(0x3006), 0x80), RTROIObservationsSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0x82), ObservationNumber => IntegerString],
    [(Group::Unknown(0x3006), 0x84), ReferencedROINumber => IntegerString],
    /// NOTE: RET (2022b)
    [(Group::Unknown(0x3006), 0x85), ROIObservationLabel => ShortString],
    [(Group::Unknown(0x3006), 0x86), RTROIIdentificationCodeSequence => ItemSequence],
    /// NOTE: RET (2022b)
    [(Group::Unknown(0x3006), 0x88), ROIObservationDescription => ShortText],
    [(Group::Unknown(0x3006), 0xa0), RelatedRTROIObservationsSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0xa4), RTROIInterpretedType => CodeString],
    [(Group::Unknown(0x3006), 0xa6), ROIInterpreter => PersonName],
    [(Group::Unknown(0x3006), 0xb0), ROIPhysicalPropertiesSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0xb2), ROIPhysicalProperty => CodeString],
    [(Group::Unknown(0x3006), 0xb4), ROIPhysicalPropertyValue => DecimalString],
    [(Group::Unknown(0x3006), 0xb6), ROIElementalCompositionSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0xb7), ROIElementalCompositionAtomicNumber => UnsignedShort],
    [(Group::Unknown(0x3006), 0xb8), ROIElementalCompositionAtomicMassFraction => FloatingPoint32],
    /// NOTE: RET (2016c)
    [(Group::Unknown(0x3006), 0xb9), AdditionalRTROIIdentificationCodeSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x3006), 0xc0), FrameOfReferenceRelationshipSequence => ItemSequence],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x3006), 0xc2), RelatedFrameOfReferenceUID => UniqueIdentifier],
    /// NOTE: RET (2011)
    [(Group::Unknown(0x3006), 0xc4), FrameOfReferenceTransformationType => CodeString],
    [(Group::Unknown(0x3006), 0xc6), FrameOfReferenceTransformationMatrix => Delimited<DecimalString>],
    [(Group::Unknown(0x3006), 0xc8), FrameOfReferenceTransformationComment => LongString],
    [(Group::Unknown(0x3006), 0xc9), PatientLocationCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0xca), PatientLocationCoordinatesCodeSequence => ItemSequence],
    [(Group::Unknown(0x3006), 0xcb), PatientSupportPositionSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x10), MeasuredDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x12), MeasuredDoseDescription => ShortText],
    [(Group::Unknown(0x3008), 0x14), MeasuredDoseType => CodeString],
    [(Group::Unknown(0x3008), 0x16), MeasuredDoseValue => DecimalString],
    [(Group::Unknown(0x3008), 0x20), TreatmentSessionBeamSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x21), TreatmentSessionIonBeamSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x22), CurrentFractionNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x24), TreatmentControlPointDate => Date],
    [(Group::Unknown(0x3008), 0x25), TreatmentControlPointTime => Time],
    [(Group::Unknown(0x3008), 0x2a), TreatmentTerminationStatus => CodeString],
    /// NOTE: RET (2023a)
    [(Group::Unknown(0x3008), 0x2b), TreatmentTerminationCode => ShortString],
    [(Group::Unknown(0x3008), 0x2c), TreatmentVerificationStatus => CodeString],
    [(Group::Unknown(0x3008), 0x30), ReferencedTreatmentRecordSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x32), SpecifiedPrimaryMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x33), SpecifiedSecondaryMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x36), DeliveredPrimaryMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x37), DeliveredSecondaryMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x3a), SpecifiedTreatmentTime => DecimalString],
    [(Group::Unknown(0x3008), 0x3b), DeliveredTreatmentTime => DecimalString],
    [(Group::Unknown(0x3008), 0x40), ControlPointDeliverySequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x41), IonControlPointDeliverySequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x42), SpecifiedMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x44), DeliveredMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x45), MetersetRateSet => FloatingPoint32],
    [(Group::Unknown(0x3008), 0x46), MetersetRateDelivered => FloatingPoint32],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3008), 0x47), ScanSpotMetersetsDelivered => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x3008), 0x48), DoseRateDelivered => DecimalString],
    [(Group::Unknown(0x3008), 0x50), TreatmentSummaryCalculatedDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x52), CumulativeDoseToDoseReference => DecimalString],
    [(Group::Unknown(0x3008), 0x54), FirstTreatmentDate => Date],
    [(Group::Unknown(0x3008), 0x56), MostRecentTreatmentDate => Date],
    [(Group::Unknown(0x3008), 0x5a), NumberOfFractionsDelivered => IntegerString],
    [(Group::Unknown(0x3008), 0x60), OverrideSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x61), ParameterSequencePointer => AttributeTag],
    [(Group::Unknown(0x3008), 0x62), OverrideParameterPointer => AttributeTag],
    [(Group::Unknown(0x3008), 0x63), ParameterItemIndex => IntegerString],
    [(Group::Unknown(0x3008), 0x64), MeasuredDoseReferenceNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x65), ParameterPointer => AttributeTag],
    [(Group::Unknown(0x3008), 0x66), OverrideReason => ShortText],
    [(Group::Unknown(0x3008), 0x67), ParameterValueNumber => UnsignedShort],
    [(Group::Unknown(0x3008), 0x68), CorrectedParameterSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x6a), CorrectionValue => FloatingPoint32],
    [(Group::Unknown(0x3008), 0x70), CalculatedDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x72), CalculatedDoseReferenceNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x74), CalculatedDoseReferenceDescription => ShortText],
    [(Group::Unknown(0x3008), 0x76), CalculatedDoseReferenceDoseValue => DecimalString],
    [(Group::Unknown(0x3008), 0x78), StartMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x7a), EndMeterset => DecimalString],
    [(Group::Unknown(0x3008), 0x80), ReferencedMeasuredDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x82), ReferencedMeasuredDoseReferenceNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x90), ReferencedCalculatedDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x92), ReferencedCalculatedDoseReferenceNumber => IntegerString],
    [(Group::Unknown(0x3008), 0xa0), BeamLimitingDeviceLeafPairsSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xa1), EnhancedRTBeamLimitingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xa2), EnhancedRTBeamLimitingOpeningSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xa3), EnhancedRTBeamLimitingDeviceDefinitionFlag => CodeString],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x3008), 0xa4), ParallelRTBeamDelimiterOpeningExtents => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x3008), 0xb0), RecordedWedgeSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xc0), RecordedCompensatorSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xd0), RecordedBlockSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xd1), RecordedBlockSlabSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xe0), TreatmentSummaryMeasuredDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xf0), RecordedSnoutSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xf2), RecordedRangeShifterSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xf4), RecordedLateralSpreadingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0xf6), RecordedRangeModulatorSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x100), RecordedSourceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x105), SourceSerialNumber => LongString],
    [(Group::Unknown(0x3008), 0x110), TreatmentSessionApplicationSetupSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x116), ApplicationSetupCheck => CodeString],
    [(Group::Unknown(0x3008), 0x120), RecordedBrachyAccessoryDeviceSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x122), ReferencedBrachyAccessoryDeviceNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x130), RecordedChannelSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x132), SpecifiedChannelTotalTime => DecimalString],
    [(Group::Unknown(0x3008), 0x134), DeliveredChannelTotalTime => DecimalString],
    [(Group::Unknown(0x3008), 0x136), SpecifiedNumberOfPulses => IntegerString],
    [(Group::Unknown(0x3008), 0x138), DeliveredNumberOfPulses => IntegerString],
    [(Group::Unknown(0x3008), 0x13a), SpecifiedPulseRepetitionInterval => DecimalString],
    [(Group::Unknown(0x3008), 0x13c), DeliveredPulseRepetitionInterval => DecimalString],
    [(Group::Unknown(0x3008), 0x140), RecordedSourceApplicatorSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x142), ReferencedSourceApplicatorNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x150), RecordedChannelShieldSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x152), ReferencedChannelShieldNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x160), BrachyControlPointDeliveredSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x162), SafePositionExitDate => Date],
    [(Group::Unknown(0x3008), 0x164), SafePositionExitTime => Time],
    [(Group::Unknown(0x3008), 0x166), SafePositionReturnDate => Date],
    [(Group::Unknown(0x3008), 0x168), SafePositionReturnTime => Time],
    [(Group::Unknown(0x3008), 0x171), PulseSpecificBrachyControlPointDeliveredSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x172), PulseNumber => UnsignedShort],
    [(Group::Unknown(0x3008), 0x173), BrachyPulseControlPointDeliveredSequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x200), CurrentTreatmentStatus => CodeString],
    [(Group::Unknown(0x3008), 0x202), TreatmentStatusComment => ShortText],
    [(Group::Unknown(0x3008), 0x220), FractionGroupSummarySequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x223), ReferencedFractionNumber => IntegerString],
    [(Group::Unknown(0x3008), 0x224), FractionGroupType => CodeString],
    [(Group::Unknown(0x3008), 0x230), BeamStopperPosition => CodeString],
    [(Group::Unknown(0x3008), 0x240), FractionStatusSummarySequence => ItemSequence],
    [(Group::Unknown(0x3008), 0x250), TreatmentDate => Date],
    [(Group::Unknown(0x3008), 0x251), TreatmentTime => Time],
    [(Group::Unknown(0x300a), 0x2), RTPlanLabel => ShortString],
    [(Group::Unknown(0x300a), 0x3), RTPlanName => LongString],
    [(Group::Unknown(0x300a), 0x4), RTPlanDescription => ShortText],
    [(Group::Unknown(0x300a), 0x6), RTPlanDate => Date],
    [(Group::Unknown(0x300a), 0x7), RTPlanTime => Time],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x9), TreatmentProtocols => Delimited<LongString>],
    [(Group::Unknown(0x300a), 0xa), PlanIntent => CodeString],
    /// NOTE: RET (2021e)
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0xb), TreatmentSites => Delimited<LongString>],
    [(Group::Unknown(0x300a), 0xc), RTPlanGeometry => CodeString],
    [(Group::Unknown(0x300a), 0xe), PrescriptionDescription => ShortText],
    [(Group::Unknown(0x300a), 0x10), DoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x12), DoseReferenceNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x13), DoseReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x14), DoseReferenceStructureType => CodeString],
    [(Group::Unknown(0x300a), 0x15), NominalBeamEnergyUnit => CodeString],
    [(Group::Unknown(0x300a), 0x16), DoseReferenceDescription => LongString],
    [(Group::Unknown(0x300a), 0x18), DoseReferencePointCoordinates => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x1a), NominalPriorDose => DecimalString],
    [(Group::Unknown(0x300a), 0x20), DoseReferenceType => CodeString],
    [(Group::Unknown(0x300a), 0x21), ConstraintWeight => DecimalString],
    [(Group::Unknown(0x300a), 0x22), DeliveryWarningDose => DecimalString],
    [(Group::Unknown(0x300a), 0x23), DeliveryMaximumDose => DecimalString],
    [(Group::Unknown(0x300a), 0x25), TargetMinimumDose => DecimalString],
    [(Group::Unknown(0x300a), 0x26), TargetPrescriptionDose => DecimalString],
    [(Group::Unknown(0x300a), 0x27), TargetMaximumDose => DecimalString],
    [(Group::Unknown(0x300a), 0x28), TargetUnderdoseVolumeFraction => DecimalString],
    [(Group::Unknown(0x300a), 0x2a), OrganAtRiskFullVolumeDose => DecimalString],
    [(Group::Unknown(0x300a), 0x2b), OrganAtRiskLimitDose => DecimalString],
    [(Group::Unknown(0x300a), 0x2c), OrganAtRiskMaximumDose => DecimalString],
    [(Group::Unknown(0x300a), 0x2d), OrganAtRiskOverdoseVolumeFraction => DecimalString],
    [(Group::Unknown(0x300a), 0x40), ToleranceTableSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x42), ToleranceTableNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x43), ToleranceTableLabel => ShortString],
    [(Group::Unknown(0x300a), 0x44), GantryAngleTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x46), BeamLimitingDeviceAngleTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x48), BeamLimitingDeviceToleranceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x4a), BeamLimitingDevicePositionTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x4b), SnoutPositionTolerance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x4c), PatientSupportAngleTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x4e), TableTopEccentricAngleTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x4f), TableTopPitchAngleTolerance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x50), TableTopRollAngleTolerance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x51), TableTopVerticalPositionTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x52), TableTopLongitudinalPositionTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x53), TableTopLateralPositionTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x54), TableTopPositionAlignmentUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x55), RTPlanRelationship => CodeString],
    [(Group::Unknown(0x300a), 0x70), FractionGroupSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x71), FractionGroupNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x72), FractionGroupDescription => LongString],
    [(Group::Unknown(0x300a), 0x78), NumberOfFractionsPlanned => IntegerString],
    [(Group::Unknown(0x300a), 0x79), NumberOfFractionPatternDigitsPerDay => IntegerString],
    [(Group::Unknown(0x300a), 0x7a), RepeatFractionCycleLength => IntegerString],
    [(Group::Unknown(0x300a), 0x7b), FractionPattern => LongText],
    [(Group::Unknown(0x300a), 0x80), NumberOfBeams => IntegerString],
    /// NOTE: RET (2019c)
    [(Group::Unknown(0x300a), 0x82), BeamDoseSpecificationPoint => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x83), ReferencedDoseReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x84), BeamDose => DecimalString],
    [(Group::Unknown(0x300a), 0x86), BeamMeterset => DecimalString],
    [(Group::Unknown(0x300a), 0x88), BeamDosePointDepth => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x89), BeamDosePointEquivalentDepth => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x8a), BeamDosePointSSD => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x8b), BeamDoseMeaning => CodeString],
    [(Group::Unknown(0x300a), 0x8c), BeamDoseVerificationControlPointSequence => ItemSequence],
    /// NOTE: RET (2017c)
    [(Group::Unknown(0x300a), 0x8d), AverageBeamDosePointDepth => FloatingPoint32],
    /// NOTE: RET (2017c)
    [(Group::Unknown(0x300a), 0x8e), AverageBeamDosePointEquivalentDepth => FloatingPoint32],
    /// NOTE: RET (2017c)
    [(Group::Unknown(0x300a), 0x8f), AverageBeamDosePointSSD => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x90), BeamDoseType => CodeString],
    [(Group::Unknown(0x300a), 0x91), AlternateBeamDose => DecimalString],
    [(Group::Unknown(0x300a), 0x92), AlternateBeamDoseType => CodeString],
    [(Group::Unknown(0x300a), 0x93), DepthValueAveragingFlag => CodeString],
    [(Group::Unknown(0x300a), 0x94), BeamDosePointSourceToExternalContourDistance => DecimalString],
    [(Group::Unknown(0x300a), 0xa0), NumberOfBrachyApplicationSetups => IntegerString],
    [(Group::Unknown(0x300a), 0xa2), BrachyApplicationSetupDoseSpecificationPoint => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0xa4), BrachyApplicationSetupDose => DecimalString],
    [(Group::Unknown(0x300a), 0xb0), BeamSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0xb2), TreatmentMachineName => ShortString],
    [(Group::Unknown(0x300a), 0xb3), PrimaryDosimeterUnit => CodeString],
    [(Group::Unknown(0x300a), 0xb4), SourceAxisDistance => DecimalString],
    [(Group::Unknown(0x300a), 0xb6), BeamLimitingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0xb8), RTBeamLimitingDeviceType => CodeString],
    [(Group::Unknown(0x300a), 0xba), SourceToBeamLimitingDeviceDistance => DecimalString],
    [(Group::Unknown(0x300a), 0xbb), IsocenterToBeamLimitingDeviceDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0xbc), NumberOfLeafJawPairs => IntegerString],
    /// Multiplicity is 3-n
    [(Group::Unknown(0x300a), 0xbe), LeafPositionBoundaries => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0xc0), BeamNumber => IntegerString],
    [(Group::Unknown(0x300a), 0xc2), BeamName => LongString],
    [(Group::Unknown(0x300a), 0xc3), BeamDescription => ShortText],
    [(Group::Unknown(0x300a), 0xc4), BeamType => CodeString],
    [(Group::Unknown(0x300a), 0xc5), BeamDeliveryDurationLimit => FloatingPoint64],
    [(Group::Unknown(0x300a), 0xc6), RadiationType => CodeString],
    [(Group::Unknown(0x300a), 0xc7), HighDoseTechniqueType => CodeString],
    [(Group::Unknown(0x300a), 0xc8), ReferenceImageNumber => IntegerString],
    [(Group::Unknown(0x300a), 0xca), PlannedVerificationImageSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0xcc), ImagingDeviceSpecificAcquisitionParameters => Delimited<LongString>],
    [(Group::Unknown(0x300a), 0xce), TreatmentDeliveryType => CodeString],
    [(Group::Unknown(0x300a), 0xd0), NumberOfWedges => IntegerString],
    [(Group::Unknown(0x300a), 0xd1), WedgeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0xd2), WedgeNumber => IntegerString],
    [(Group::Unknown(0x300a), 0xd3), WedgeType => CodeString],
    [(Group::Unknown(0x300a), 0xd4), WedgeID => ShortString],
    [(Group::Unknown(0x300a), 0xd5), WedgeAngle => IntegerString],
    [(Group::Unknown(0x300a), 0xd6), WedgeFactor => DecimalString],
    [(Group::Unknown(0x300a), 0xd7), TotalWedgeTrayWaterEquivalentThickness => FloatingPoint32],
    [(Group::Unknown(0x300a), 0xd8), WedgeOrientation => DecimalString],
    [(Group::Unknown(0x300a), 0xd9), IsocenterToWedgeTrayDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0xda), SourceToWedgeTrayDistance => DecimalString],
    [(Group::Unknown(0x300a), 0xdb), WedgeThinEdgePosition => FloatingPoint32],
    [(Group::Unknown(0x300a), 0xdc), BolusID => ShortString],
    [(Group::Unknown(0x300a), 0xdd), BolusDescription => ShortText],
    [(Group::Unknown(0x300a), 0xde), EffectiveWedgeAngle => DecimalString],
    [(Group::Unknown(0x300a), 0xe0), NumberOfCompensators => IntegerString],
    [(Group::Unknown(0x300a), 0xe1), MaterialID => ShortString],
    [(Group::Unknown(0x300a), 0xe2), TotalCompensatorTrayFactor => DecimalString],
    [(Group::Unknown(0x300a), 0xe3), CompensatorSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0xe4), CompensatorNumber => IntegerString],
    [(Group::Unknown(0x300a), 0xe5), CompensatorID => ShortString],
    [(Group::Unknown(0x300a), 0xe6), SourceToCompensatorTrayDistance => DecimalString],
    [(Group::Unknown(0x300a), 0xe7), CompensatorRows => IntegerString],
    [(Group::Unknown(0x300a), 0xe8), CompensatorColumns => IntegerString],
    [(Group::Unknown(0x300a), 0xe9), CompensatorPixelSpacing => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0xea), CompensatorPosition => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0xeb), CompensatorTransmissionData => Delimited<DecimalString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0xec), CompensatorThicknessData => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0xed), NumberOfBoli => IntegerString],
    [(Group::Unknown(0x300a), 0xee), CompensatorType => CodeString],
    [(Group::Unknown(0x300a), 0xef), CompensatorTrayID => ShortString],
    [(Group::Unknown(0x300a), 0xf0), NumberOfBlocks => IntegerString],
    [(Group::Unknown(0x300a), 0xf2), TotalBlockTrayFactor => DecimalString],
    [(Group::Unknown(0x300a), 0xf3), TotalBlockTrayWaterEquivalentThickness => FloatingPoint32],
    [(Group::Unknown(0x300a), 0xf4), BlockSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0xf5), BlockTrayID => ShortString],
    [(Group::Unknown(0x300a), 0xf6), SourceToBlockTrayDistance => DecimalString],
    [(Group::Unknown(0x300a), 0xf7), IsocenterToBlockTrayDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0xf8), BlockType => CodeString],
    [(Group::Unknown(0x300a), 0xf9), AccessoryCode => LongString],
    [(Group::Unknown(0x300a), 0xfa), BlockDivergence => CodeString],
    [(Group::Unknown(0x300a), 0xfb), BlockMountingPosition => CodeString],
    [(Group::Unknown(0x300a), 0xfc), BlockNumber => IntegerString],
    [(Group::Unknown(0x300a), 0xfe), BlockName => LongString],
    [(Group::Unknown(0x300a), 0x100), BlockThickness => DecimalString],
    [(Group::Unknown(0x300a), 0x102), BlockTransmission => DecimalString],
    [(Group::Unknown(0x300a), 0x104), BlockNumberOfPoints => IntegerString],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x300a), 0x106), BlockData => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x107), ApplicatorSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x108), ApplicatorID => ShortString],
    [(Group::Unknown(0x300a), 0x109), ApplicatorType => CodeString],
    [(Group::Unknown(0x300a), 0x10a), ApplicatorDescription => LongString],
    [(Group::Unknown(0x300a), 0x10c), CumulativeDoseReferenceCoefficient => DecimalString],
    [(Group::Unknown(0x300a), 0x10e), FinalCumulativeMetersetWeight => DecimalString],
    [(Group::Unknown(0x300a), 0x110), NumberOfControlPoints => IntegerString],
    [(Group::Unknown(0x300a), 0x111), ControlPointSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x112), ControlPointIndex => IntegerString],
    [(Group::Unknown(0x300a), 0x114), NominalBeamEnergy => DecimalString],
    [(Group::Unknown(0x300a), 0x115), DoseRateSet => DecimalString],
    [(Group::Unknown(0x300a), 0x116), WedgePositionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x118), WedgePosition => CodeString],
    [(Group::Unknown(0x300a), 0x11a), BeamLimitingDevicePositionSequence => ItemSequence],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x300a), 0x11c), LeafJawPositions => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x11e), GantryAngle => DecimalString],
    [(Group::Unknown(0x300a), 0x11f), GantryRotationDirection => CodeString],
    [(Group::Unknown(0x300a), 0x120), BeamLimitingDeviceAngle => DecimalString],
    [(Group::Unknown(0x300a), 0x121), BeamLimitingDeviceRotationDirection => CodeString],
    [(Group::Unknown(0x300a), 0x122), PatientSupportAngle => DecimalString],
    [(Group::Unknown(0x300a), 0x123), PatientSupportRotationDirection => CodeString],
    [(Group::Unknown(0x300a), 0x124), TableTopEccentricAxisDistance => DecimalString],
    [(Group::Unknown(0x300a), 0x125), TableTopEccentricAngle => DecimalString],
    [(Group::Unknown(0x300a), 0x126), TableTopEccentricRotationDirection => CodeString],
    [(Group::Unknown(0x300a), 0x128), TableTopVerticalPosition => DecimalString],
    [(Group::Unknown(0x300a), 0x129), TableTopLongitudinalPosition => DecimalString],
    [(Group::Unknown(0x300a), 0x12a), TableTopLateralPosition => DecimalString],
    [(Group::Unknown(0x300a), 0x12c), IsocenterPosition => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x12e), SurfaceEntryPoint => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x130), SourceToSurfaceDistance => DecimalString],
    [(Group::Unknown(0x300a), 0x131), AverageBeamDosePointSourceToExternalContourDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x132), SourceToExternalContourDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x133), ExternalContourEntryPoint => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x300a), 0x134), CumulativeMetersetWeight => DecimalString],
    [(Group::Unknown(0x300a), 0x140), TableTopPitchAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x142), TableTopPitchRotationDirection => CodeString],
    [(Group::Unknown(0x300a), 0x144), TableTopRollAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x146), TableTopRollRotationDirection => CodeString],
    [(Group::Unknown(0x300a), 0x148), HeadFixationAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x14a), GantryPitchAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x14c), GantryPitchRotationDirection => CodeString],
    [(Group::Unknown(0x300a), 0x14e), GantryPitchAngleTolerance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x150), FixationEye => CodeString],
    [(Group::Unknown(0x300a), 0x151), ChairHeadFramePosition => DecimalString],
    [(Group::Unknown(0x300a), 0x152), HeadFixationAngleTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x153), ChairHeadFramePositionTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x154), FixationLightAzimuthalAngleTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x155), FixationLightPolarAngleTolerance => DecimalString],
    [(Group::Unknown(0x300a), 0x180), PatientSetupSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x182), PatientSetupNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x183), PatientSetupLabel => LongString],
    [(Group::Unknown(0x300a), 0x184), PatientAdditionalPosition => LongString],
    [(Group::Unknown(0x300a), 0x190), FixationDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x192), FixationDeviceType => CodeString],
    [(Group::Unknown(0x300a), 0x194), FixationDeviceLabel => ShortString],
    [(Group::Unknown(0x300a), 0x196), FixationDeviceDescription => ShortText],
    [(Group::Unknown(0x300a), 0x198), FixationDevicePosition => ShortString],
    [(Group::Unknown(0x300a), 0x199), FixationDevicePitchAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x19a), FixationDeviceRollAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x1a0), ShieldingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x1a2), ShieldingDeviceType => CodeString],
    [(Group::Unknown(0x300a), 0x1a4), ShieldingDeviceLabel => ShortString],
    [(Group::Unknown(0x300a), 0x1a6), ShieldingDeviceDescription => ShortText],
    [(Group::Unknown(0x300a), 0x1a8), ShieldingDevicePosition => ShortString],
    [(Group::Unknown(0x300a), 0x1b0), SetupTechnique => CodeString],
    [(Group::Unknown(0x300a), 0x1b2), SetupTechniqueDescription => ShortText],
    [(Group::Unknown(0x300a), 0x1b4), SetupDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x1b6), SetupDeviceType => CodeString],
    [(Group::Unknown(0x300a), 0x1b8), SetupDeviceLabel => ShortString],
    [(Group::Unknown(0x300a), 0x1ba), SetupDeviceDescription => ShortText],
    [(Group::Unknown(0x300a), 0x1bc), SetupDeviceParameter => DecimalString],
    [(Group::Unknown(0x300a), 0x1d0), SetupReferenceDescription => ShortText],
    [(Group::Unknown(0x300a), 0x1d2), TableTopVerticalSetupDisplacement => DecimalString],
    [(Group::Unknown(0x300a), 0x1d4), TableTopLongitudinalSetupDisplacement => DecimalString],
    [(Group::Unknown(0x300a), 0x1d6), TableTopLateralSetupDisplacement => DecimalString],
    [(Group::Unknown(0x300a), 0x200), BrachyTreatmentTechnique => CodeString],
    [(Group::Unknown(0x300a), 0x202), BrachyTreatmentType => CodeString],
    [(Group::Unknown(0x300a), 0x206), TreatmentMachineSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x210), SourceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x212), SourceNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x214), SourceType => CodeString],
    [(Group::Unknown(0x300a), 0x216), SourceManufacturer => LongString],
    [(Group::Unknown(0x300a), 0x218), ActiveSourceDiameter => DecimalString],
    [(Group::Unknown(0x300a), 0x21a), ActiveSourceLength => DecimalString],
    [(Group::Unknown(0x300a), 0x21b), SourceModelID => ShortString],
    [(Group::Unknown(0x300a), 0x21c), SourceDescription => LongString],
    [(Group::Unknown(0x300a), 0x222), SourceEncapsulationNominalThickness => DecimalString],
    [(Group::Unknown(0x300a), 0x224), SourceEncapsulationNominalTransmission => DecimalString],
    [(Group::Unknown(0x300a), 0x226), SourceIsotopeName => LongString],
    [(Group::Unknown(0x300a), 0x228), SourceIsotopeHalfLife => DecimalString],
    [(Group::Unknown(0x300a), 0x229), SourceStrengthUnits => CodeString],
    [(Group::Unknown(0x300a), 0x22a), ReferenceAirKermaRate => DecimalString],
    [(Group::Unknown(0x300a), 0x22b), SourceStrength => DecimalString],
    [(Group::Unknown(0x300a), 0x22c), SourceStrengthReferenceDate => Date],
    [(Group::Unknown(0x300a), 0x22e), SourceStrengthReferenceTime => Time],
    [(Group::Unknown(0x300a), 0x230), ApplicationSetupSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x232), ApplicationSetupType => CodeString],
    [(Group::Unknown(0x300a), 0x234), ApplicationSetupNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x236), ApplicationSetupName => LongString],
    [(Group::Unknown(0x300a), 0x238), ApplicationSetupManufacturer => LongString],
    [(Group::Unknown(0x300a), 0x240), TemplateNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x242), TemplateType => ShortString],
    [(Group::Unknown(0x300a), 0x244), TemplateName => LongString],
    [(Group::Unknown(0x300a), 0x250), TotalReferenceAirKerma => DecimalString],
    [(Group::Unknown(0x300a), 0x260), BrachyAccessoryDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x262), BrachyAccessoryDeviceNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x263), BrachyAccessoryDeviceID => ShortString],
    [(Group::Unknown(0x300a), 0x264), BrachyAccessoryDeviceType => CodeString],
    [(Group::Unknown(0x300a), 0x266), BrachyAccessoryDeviceName => LongString],
    [(Group::Unknown(0x300a), 0x26a), BrachyAccessoryDeviceNominalThickness => DecimalString],
    [(Group::Unknown(0x300a), 0x26c), BrachyAccessoryDeviceNominalTransmission => DecimalString],
    [(Group::Unknown(0x300a), 0x271), ChannelEffectiveLength => DecimalString],
    [(Group::Unknown(0x300a), 0x272), ChannelInnerLength => DecimalString],
    [(Group::Unknown(0x300a), 0x273), AfterloaderChannelID => ShortString],
    [(Group::Unknown(0x300a), 0x274), SourceApplicatorTipLength => DecimalString],
    [(Group::Unknown(0x300a), 0x280), ChannelSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x282), ChannelNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x284), ChannelLength => DecimalString],
    [(Group::Unknown(0x300a), 0x286), ChannelTotalTime => DecimalString],
    [(Group::Unknown(0x300a), 0x288), SourceMovementType => CodeString],
    [(Group::Unknown(0x300a), 0x28a), NumberOfPulses => IntegerString],
    [(Group::Unknown(0x300a), 0x28c), PulseRepetitionInterval => DecimalString],
    [(Group::Unknown(0x300a), 0x290), SourceApplicatorNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x291), SourceApplicatorID => ShortString],
    [(Group::Unknown(0x300a), 0x292), SourceApplicatorType => CodeString],
    [(Group::Unknown(0x300a), 0x294), SourceApplicatorName => LongString],
    [(Group::Unknown(0x300a), 0x296), SourceApplicatorLength => DecimalString],
    [(Group::Unknown(0x300a), 0x298), SourceApplicatorManufacturer => LongString],
    [(Group::Unknown(0x300a), 0x29c), SourceApplicatorWallNominalThickness => DecimalString],
    [(Group::Unknown(0x300a), 0x29e), SourceApplicatorWallNominalTransmission => DecimalString],
    [(Group::Unknown(0x300a), 0x2a0), SourceApplicatorStepSize => DecimalString],
    [(Group::Unknown(0x300a), 0x2a1), ApplicatorShapeReferencedROINumber => IntegerString],
    [(Group::Unknown(0x300a), 0x2a2), TransferTubeNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x2a4), TransferTubeLength => DecimalString],
    [(Group::Unknown(0x300a), 0x2b0), ChannelShieldSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x2b2), ChannelShieldNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x2b3), ChannelShieldID => ShortString],
    [(Group::Unknown(0x300a), 0x2b4), ChannelShieldName => LongString],
    [(Group::Unknown(0x300a), 0x2b8), ChannelShieldNominalThickness => DecimalString],
    [(Group::Unknown(0x300a), 0x2ba), ChannelShieldNominalTransmission => DecimalString],
    [(Group::Unknown(0x300a), 0x2c8), FinalCumulativeTimeWeight => DecimalString],
    [(Group::Unknown(0x300a), 0x2d0), BrachyControlPointSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x2d2), ControlPointRelativePosition => DecimalString],
    [(Group::Unknown(0x300a), 0x2d4), ControlPoint3DPosition => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x2d6), CumulativeTimeWeight => DecimalString],
    [(Group::Unknown(0x300a), 0x2e0), CompensatorDivergence => CodeString],
    [(Group::Unknown(0x300a), 0x2e1), CompensatorMountingPosition => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x2e2), SourceToCompensatorDistance => Delimited<DecimalString>],
    [(Group::Unknown(0x300a), 0x2e3), TotalCompensatorTrayWaterEquivalentThickness => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x2e4), IsocenterToCompensatorTrayDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x2e5), CompensatorColumnOffset => FloatingPoint32],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x2e6), IsocenterToCompensatorDistances => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x300a), 0x2e7), CompensatorRelativeStoppingPowerRatio => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x2e8), CompensatorMillingToolDiameter => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x2ea), IonRangeCompensatorSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x2eb), CompensatorDescription => LongText],
    [(Group::Unknown(0x300a), 0x2ec), CompensatorSurfaceRepresentationFlag => CodeString],
    [(Group::Unknown(0x300a), 0x302), RadiationMassNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x304), RadiationAtomicNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x306), RadiationChargeState => SignedShort],
    [(Group::Unknown(0x300a), 0x308), ScanMode => CodeString],
    [(Group::Unknown(0x300a), 0x309), ModulatedScanModeType => CodeString],
    [(Group::Unknown(0x300a), 0x30a), VirtualSourceAxisDistances => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x300a), 0x30c), SnoutSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x30d), SnoutPosition => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x30f), SnoutID => ShortString],
    [(Group::Unknown(0x300a), 0x312), NumberOfRangeShifters => IntegerString],
    [(Group::Unknown(0x300a), 0x314), RangeShifterSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x316), RangeShifterNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x318), RangeShifterID => ShortString],
    [(Group::Unknown(0x300a), 0x320), RangeShifterType => CodeString],
    [(Group::Unknown(0x300a), 0x322), RangeShifterDescription => LongString],
    [(Group::Unknown(0x300a), 0x330), NumberOfLateralSpreadingDevices => IntegerString],
    [(Group::Unknown(0x300a), 0x332), LateralSpreadingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x334), LateralSpreadingDeviceNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x336), LateralSpreadingDeviceID => ShortString],
    [(Group::Unknown(0x300a), 0x338), LateralSpreadingDeviceType => CodeString],
    [(Group::Unknown(0x300a), 0x33a), LateralSpreadingDeviceDescription => LongString],
    [(Group::Unknown(0x300a), 0x33c), LateralSpreadingDeviceWaterEquivalentThickness => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x340), NumberOfRangeModulators => IntegerString],
    [(Group::Unknown(0x300a), 0x342), RangeModulatorSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x344), RangeModulatorNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x346), RangeModulatorID => ShortString],
    [(Group::Unknown(0x300a), 0x348), RangeModulatorType => CodeString],
    [(Group::Unknown(0x300a), 0x34a), RangeModulatorDescription => LongString],
    [(Group::Unknown(0x300a), 0x34c), BeamCurrentModulationID => ShortString],
    [(Group::Unknown(0x300a), 0x350), PatientSupportType => CodeString],
    [(Group::Unknown(0x300a), 0x352), PatientSupportID => ShortString],
    [(Group::Unknown(0x300a), 0x354), PatientSupportAccessoryCode => LongString],
    [(Group::Unknown(0x300a), 0x355), TrayAccessoryCode => LongString],
    [(Group::Unknown(0x300a), 0x356), FixationLightAzimuthalAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x358), FixationLightPolarAngle => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x35a), MetersetRate => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x360), RangeShifterSettingsSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x362), RangeShifterSetting => LongString],
    [(Group::Unknown(0x300a), 0x364), IsocenterToRangeShifterDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x366), RangeShifterWaterEquivalentThickness => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x370), LateralSpreadingDeviceSettingsSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x372), LateralSpreadingDeviceSetting => LongString],
    [(Group::Unknown(0x300a), 0x374), IsocenterToLateralSpreadingDeviceDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x380), RangeModulatorSettingsSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x382), RangeModulatorGatingStartValue => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x384), RangeModulatorGatingStopValue => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x386), RangeModulatorGatingStartWaterEquivalentThickness => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x388), RangeModulatorGatingStopWaterEquivalentThickness => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x38a), IsocenterToRangeModulatorDistance => FloatingPoint32],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x38f), ScanSpotTimeOffset => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x300a), 0x390), ScanSpotTuneID => ShortString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x391), ScanSpotPrescribedIndices => Delimited<IntegerString>],
    [(Group::Unknown(0x300a), 0x392), NumberOfScanSpotPositions => IntegerString],
    [(Group::Unknown(0x300a), 0x393), ScanSpotReordered => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x394), ScanSpotPositionMap => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x300a), 0x395), ScanSpotReorderingAllowed => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x396), ScanSpotMetersetWeights => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x300a), 0x398), ScanningSpotSize => Repeated<FloatingPoint32, 2>],
    /// Multiplicity is 2-2n
    [(Group::Unknown(0x300a), 0x399), ScanSpotSizesDelivered => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x300a), 0x39a), NumberOfPaintings => IntegerString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x39b), ScanSpotGantryAngles => Trailing<FloatingPoint32>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x39c), ScanSpotPatientSupportAngles => Trailing<FloatingPoint32>],
    [(Group::Unknown(0x300a), 0x3a0), IonToleranceTableSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x3a2), IonBeamSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x3a4), IonBeamLimitingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x3a6), IonBlockSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x3a8), IonControlPointSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x3aa), IonWedgeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x3ac), IonWedgePositionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x401), ReferencedSetupImageSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x402), SetupImageComment => ShortText],
    [(Group::Unknown(0x300a), 0x410), MotionSynchronizationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x412), ControlPointOrientation => Repeated<FloatingPoint32, 3>],
    [(Group::Unknown(0x300a), 0x420), GeneralAccessorySequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x421), GeneralAccessoryID => ShortString],
    [(Group::Unknown(0x300a), 0x422), GeneralAccessoryDescription => ShortText],
    [(Group::Unknown(0x300a), 0x423), GeneralAccessoryType => CodeString],
    [(Group::Unknown(0x300a), 0x424), GeneralAccessoryNumber => IntegerString],
    [(Group::Unknown(0x300a), 0x425), SourceToGeneralAccessoryDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x426), IsocenterToGeneralAccessoryDistance => DecimalString],
    [(Group::Unknown(0x300a), 0x431), ApplicatorGeometrySequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x432), ApplicatorApertureShape => CodeString],
    [(Group::Unknown(0x300a), 0x433), ApplicatorOpening => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x434), ApplicatorOpeningX => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x435), ApplicatorOpeningY => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x436), SourceToApplicatorMountingPositionDistance => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x440), NumberOfBlockSlabItems => IntegerString],
    [(Group::Unknown(0x300a), 0x441), BlockSlabSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x442), BlockSlabThickness => DecimalString],
    [(Group::Unknown(0x300a), 0x443), BlockSlabNumber => UnsignedShort],
    [(Group::Unknown(0x300a), 0x450), DeviceMotionControlSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x451), DeviceMotionExecutionMode => CodeString],
    [(Group::Unknown(0x300a), 0x452), DeviceMotionObservationMode => CodeString],
    [(Group::Unknown(0x300a), 0x453), DeviceMotionParameterCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x501), DistalDepthFraction => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x502), DistalDepth => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x503), NominalRangeModulationFractions => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x300a), 0x504), NominalRangeModulatedRegionDepths => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x300a), 0x505), DepthDoseParametersSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x506), DeliveredDepthDoseParametersSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x507), DeliveredDistalDepthFraction => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x508), DeliveredDistalDepth => FloatingPoint32],
    [(Group::Unknown(0x300a), 0x509), DeliveredNominalRangeModulationFractions => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x300a), 0x510), DeliveredNominalRangeModulatedRegionDepths => Repeated<FloatingPoint32, 2>],
    [(Group::Unknown(0x300a), 0x511), DeliveredReferenceDoseDefinition => CodeString],
    [(Group::Unknown(0x300a), 0x512), ReferenceDoseDefinition => CodeString],
    [(Group::Unknown(0x300a), 0x600), RTControlPointIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x601), RadiationGenerationModeIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x602), ReferencedDefinedDeviceIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x603), RadiationDoseIdentificationIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x604), NumberOfRTControlPoints => UnsignedShort],
    [(Group::Unknown(0x300a), 0x605), ReferencedRadiationGenerationModeIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x606), TreatmentPositionIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x607), ReferencedDeviceIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x608), TreatmentPositionGroupLabel => LongString],
    [(Group::Unknown(0x300a), 0x609), TreatmentPositionGroupUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x60a), TreatmentPositionGroupSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x60b), ReferencedTreatmentPositionIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x60c), ReferencedRadiationDoseIdentificationIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x60d), RTAccessoryHolderWaterEquivalentThickness => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x60e), ReferencedRTAccessoryHolderDeviceIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x60f), RTAccessoryHolderSlotExistenceFlag => CodeString],
    [(Group::Unknown(0x300a), 0x610), RTAccessoryHolderSlotSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x611), RTAccessoryHolderSlotID => LongString],
    [(Group::Unknown(0x300a), 0x612), RTAccessoryHolderSlotDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x613), RTAccessorySlotDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x614), RTAccessoryHolderDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x615), RTAccessoryDeviceSlotID => LongString],
    [(Group::Unknown(0x300a), 0x616), RTRadiationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x617), RadiationDoseSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x618), RadiationDoseIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x619), RadiationDoseIdentificationLabel => LongString],
    [(Group::Unknown(0x300a), 0x61a), ReferenceDoseType => CodeString],
    [(Group::Unknown(0x300a), 0x61b), PrimaryDoseValueIndicator => CodeString],
    [(Group::Unknown(0x300a), 0x61c), DoseValuesSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x61d), DoseValuePurpose => Delimited<CodeString>],
    [(Group::Unknown(0x300a), 0x61e), ReferenceDosePointCoordinates => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x300a), 0x61f), RadiationDoseValuesParametersSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x620), MetersetToDoseMappingSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x621), ExpectedInVivoMeasurementValuesSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x622), ExpectedInVivoMeasurementValueIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x623), RadiationDoseInVivoMeasurementLabel => LongString],
    [(Group::Unknown(0x300a), 0x624), RadiationDoseCentralAxisDisplacement => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x300a), 0x625), RadiationDoseValue => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x626), RadiationDoseSourceToSkinDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x627), RadiationDoseMeasurementPointCoordinates => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x300a), 0x628), RadiationDoseSourceToExternalContourDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x629), RTToleranceSetSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x62a), RTToleranceSetLabel => LongString],
    [(Group::Unknown(0x300a), 0x62b), AttributeToleranceValuesSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x62c), ToleranceValue => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x62d), PatientSupportPositionToleranceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x62e), TreatmentTimeLimit => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x62f), CArmPhotonElectronControlPointSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x630), ReferencedRTRadiationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x631), ReferencedRTInstanceSequence => ItemSequence],
    /// NOTE: RET (2021c)
    [(Group::Unknown(0x300a), 0x632), ReferencedRTPatientSetupSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x634), SourceToPatientSurfaceDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x635), TreatmentMachineSpecialModeCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x636), IntendedNumberOfFractions => UnsignedShort],
    [(Group::Unknown(0x300a), 0x637), RTRadiationSetIntent => CodeString],
    [(Group::Unknown(0x300a), 0x638), RTRadiationPhysicalAndGeometricContentDetailFlag => CodeString],
    [(Group::Unknown(0x300a), 0x639), RTRecordFlag => CodeString],
    [(Group::Unknown(0x300a), 0x63a), TreatmentDeviceIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x63b), ReferencedRTPhysicianIntentSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x63c), CumulativeMeterset => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x63d), DeliveryRate => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x63e), DeliveryRateUnitSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x63f), TreatmentPositionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x640), RadiationSourceAxisDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x641), NumberOfRTBeamLimitingDevices => UnsignedShort],
    [(Group::Unknown(0x300a), 0x642), RTBeamLimitingDeviceProximalDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x643), RTBeamLimitingDeviceDistalDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x644), ParallelRTBeamDelimiterDeviceOrientationLabelCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x645), BeamModifierOrientationAngle => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x646), FixedRTBeamDelimiterDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x647), ParallelRTBeamDelimiterDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x648), NumberOfParallelRTBeamDelimiters => UnsignedShort],
    /// Multiplicity is 2-n
    [(Group::Unknown(0x300a), 0x649), ParallelRTBeamDelimiterBoundaries => Trailing<FloatingPoint64>],
    /// Multiplicity is 2-n
    [(Group::Unknown(0x300a), 0x64a), ParallelRTBeamDelimiterPositions => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x300a), 0x64b), RTBeamLimitingDeviceOffset => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x300a), 0x64c), RTBeamDelimiterGeometrySequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x64d), RTBeamLimitingDeviceDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x64e), ParallelRTBeamDelimiterOpeningMode => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x300a), 0x64f), ParallelRTBeamDelimiterLeafMountingSide => Delimited<CodeString>],
    /// NOTE: RET (2021c)
    [(Group::Unknown(0x300a), 0x650), PatientSetupUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x651), WedgeDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x652), RadiationBeamWedgeAngle => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x653), RadiationBeamWedgeThinEdgeDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x654), RadiationBeamEffectiveWedgeAngle => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x655), NumberOfWedgePositions => UnsignedShort],
    [(Group::Unknown(0x300a), 0x656), RTBeamLimitingDeviceOpeningSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x657), NumberOfRTBeamLimitingDeviceOpenings => UnsignedShort],
    [(Group::Unknown(0x300a), 0x658), RadiationDosimeterUnitSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x659), RTDeviceDistanceReferenceLocationCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x65a), RadiationDeviceConfigurationAndCommissioningKeySequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x65b), PatientSupportPositionParameterSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x65c), PatientSupportPositionSpecificationMethod => CodeString],
    [(Group::Unknown(0x300a), 0x65d), PatientSupportPositionDeviceParameterSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x65e), DeviceOrderIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x65f), PatientSupportPositionParameterOrderIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x660), PatientSupportPositionDeviceToleranceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x661), PatientSupportPositionToleranceOrderIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x662), CompensatorDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x663), CompensatorMapOrientation => CodeString],
    [(Group::Unknown(0x300a), 0x664), CompensatorProximalThicknessMap => OtherFloat],
    [(Group::Unknown(0x300a), 0x665), CompensatorDistalThicknessMap => OtherFloat],
    [(Group::Unknown(0x300a), 0x666), CompensatorBasePlaneOffset => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x667), CompensatorShapeFabricationCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x668), CompensatorShapeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x669), RadiationBeamCompensatorMillingToolDiameter => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x66a), BlockDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x66b), BlockEdgeData => OtherFloat],
    [(Group::Unknown(0x300a), 0x66c), BlockOrientation => CodeString],
    [(Group::Unknown(0x300a), 0x66d), RadiationBeamBlockThickness => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x66e), RadiationBeamBlockSlabThickness => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x66f), BlockEdgeDataSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x670), NumberOfRTAccessoryHolders => UnsignedShort],
    [(Group::Unknown(0x300a), 0x671), GeneralAccessoryDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x672), NumberOfGeneralAccessories => UnsignedShort],
    [(Group::Unknown(0x300a), 0x673), BolusDefinitionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x674), NumberOfBoluses => UnsignedShort],
    [(Group::Unknown(0x300a), 0x675), EquipmentFrameOfReferenceUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x676), EquipmentFrameOfReferenceDescription => ShortText],
    [(Group::Unknown(0x300a), 0x677), EquipmentReferencePointCoordinatesSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x678), EquipmentReferencePointCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x679), RTBeamLimitingDeviceAngle => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x67a), SourceRollAngle => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x67b), RadiationGenerationModeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x67c), RadiationGenerationModeLabel => ShortString],
    [(Group::Unknown(0x300a), 0x67d), RadiationGenerationModeDescription => ShortText],
    [(Group::Unknown(0x300a), 0x67e), RadiationGenerationModeMachineCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x67f), RadiationTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x680), NominalEnergy => DecimalString],
    [(Group::Unknown(0x300a), 0x681), MinimumNominalEnergy => DecimalString],
    [(Group::Unknown(0x300a), 0x682), MaximumNominalEnergy => DecimalString],
    [(Group::Unknown(0x300a), 0x683), RadiationFluenceModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x684), EnergyUnitCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x685), NumberOfRadiationGenerationModes => UnsignedShort],
    [(Group::Unknown(0x300a), 0x686), PatientSupportDevicesSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x687), NumberOfPatientSupportDevices => UnsignedShort],
    [(Group::Unknown(0x300a), 0x688), RTBeamModifierDefinitionDistance => FloatingPoint64],
    [(Group::Unknown(0x300a), 0x689), BeamAreaLimitSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x68a), ReferencedRTPrescriptionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x68b), DoseValueInterpretation => CodeString],
    [(Group::Unknown(0x300a), 0x700), TreatmentSessionUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x701), RTRadiationUsage => CodeString],
    [(Group::Unknown(0x300a), 0x702), ReferencedRTRadiationSetSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x703), ReferencedRTRadiationRecordSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x704), RTRadiationSetDeliveryNumber => UnsignedShort],
    [(Group::Unknown(0x300a), 0x705), ClinicalFractionNumber => UnsignedShort],
    [(Group::Unknown(0x300a), 0x706), RTTreatmentFractionCompletionStatus => CodeString],
    [(Group::Unknown(0x300a), 0x707), RTRadiationSetUsage => CodeString],
    [(Group::Unknown(0x300a), 0x708), TreatmentDeliveryContinuationFlag => CodeString],
    [(Group::Unknown(0x300a), 0x709), TreatmentRecordContentOrigin => CodeString],
    [(Group::Unknown(0x300a), 0x714), RTTreatmentTerminationStatus => CodeString],
    [(Group::Unknown(0x300a), 0x715), RTTreatmentTerminationReasonCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x716), MachineSpecificTreatmentTerminationCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x722), RTRadiationSalvageRecordControlPointSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x723), StartingMetersetValueKnownFlag => CodeString],
    [(Group::Unknown(0x300a), 0x730), TreatmentTerminationDescription => ShortText],
    [(Group::Unknown(0x300a), 0x731), TreatmentToleranceViolationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x732), TreatmentToleranceViolationCategory => CodeString],
    [(Group::Unknown(0x300a), 0x733), TreatmentToleranceViolationAttributeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x734), TreatmentToleranceViolationDescription => ShortText],
    [(Group::Unknown(0x300a), 0x735), TreatmentToleranceViolationIdentification => ShortText],
    [(Group::Unknown(0x300a), 0x736), TreatmentToleranceViolationDateTime => DateTime],
    [(Group::Unknown(0x300a), 0x73a), RecordedRTControlPointDateTime => DateTime],
    [(Group::Unknown(0x300a), 0x73b), ReferencedRadiationRTControlPointIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x73e), AlternateValueSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x73f), ConfirmationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x740), InterlockSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x741), InterlockDateTime => DateTime],
    [(Group::Unknown(0x300a), 0x742), InterlockDescription => ShortText],
    [(Group::Unknown(0x300a), 0x743), InterlockOriginatingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x744), InterlockCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x745), InterlockResolutionCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x746), InterlockResolutionUserSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x760), OverrideDateTime => DateTime],
    [(Group::Unknown(0x300a), 0x761), TreatmentToleranceViolationTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x762), TreatmentToleranceViolationCauseCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x772), MeasuredMetersetToDoseMappingSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x773), ReferencedExpectedInVivoMeasurementValueIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x774), DoseMeasurementDeviceCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x780), AdditionalParameterRecordingInstanceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x783), InterlockOriginDescription => ShortText],
    [(Group::Unknown(0x300a), 0x784), RTPatientPositionScopeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x785), ReferencedTreatmentPositionGroupUID => UniqueIdentifier],
    [(Group::Unknown(0x300a), 0x786), RadiationOrderIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x787), OmittedRadiationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x788), ReasonForOmissionCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x789), RTDeliveryStartPatientPositionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x78a), RTTreatmentPreparationPatientPositionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x78b), ReferencedRTTreatmentPreparationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x78c), ReferencedPatientSetupPhotoSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x78d), PatientTreatmentPreparationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x78e), PatientTreatmentPreparationProcedureParameterDescription => LongText],
    [(Group::Unknown(0x300a), 0x78f), PatientTreatmentPreparationDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x790), PatientTreatmentPreparationProcedureSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x791), PatientTreatmentPreparationProcedureCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x792), PatientTreatmentPreparationMethodDescription => LongText],
    [(Group::Unknown(0x300a), 0x793), PatientTreatmentPreparationProcedureParameterSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x794), PatientSetupPhotoDescription => LongText],
    [(Group::Unknown(0x300a), 0x795), PatientTreatmentPreparationProcedureIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x796), ReferencedPatientSetupProcedureIndex => UnsignedShort],
    [(Group::Unknown(0x300a), 0x797), RTRadiationTaskSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x798), RTPatientPositionDisplacementSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x799), RTPatientPositionSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x79a), DisplacementReferenceLabel => LongString],
    [(Group::Unknown(0x300a), 0x79b), DisplacementMatrix => Repeated<FloatingPoint64, 16>],
    [(Group::Unknown(0x300a), 0x79c), PatientSupportDisplacementSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x79d), DisplacementReferenceLocationCodeSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x79e), RTRadiationSetDeliveryUsage => CodeString],
    [(Group::Unknown(0x300a), 0x79f), PatientTreatmentPreparationSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x7a0), PatientToEquipmentRelationshipSequence => ItemSequence],
    [(Group::Unknown(0x300a), 0x7a1), ImagingEquipmentToTreatmentDeliveryDeviceRelationshipSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x2), ReferencedRTPlanSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x4), ReferencedBeamSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x6), ReferencedBeamNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x7), ReferencedReferenceImageNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x8), StartCumulativeMetersetWeight => DecimalString],
    [(Group::Unknown(0x300c), 0x9), EndCumulativeMetersetWeight => DecimalString],
    [(Group::Unknown(0x300c), 0xa), ReferencedBrachyApplicationSetupSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0xc), ReferencedBrachyApplicationSetupNumber => IntegerString],
    [(Group::Unknown(0x300c), 0xe), ReferencedSourceNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x20), ReferencedFractionGroupSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x22), ReferencedFractionGroupNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x40), ReferencedVerificationImageSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x42), ReferencedReferenceImageSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x50), ReferencedDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x51), ReferencedDoseReferenceNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x55), BrachyReferencedDoseReferenceSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x60), ReferencedStructureSetSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x6a), ReferencedPatientSetupNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x80), ReferencedDoseSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0xa0), ReferencedToleranceTableNumber => IntegerString],
    [(Group::Unknown(0x300c), 0xb0), ReferencedBolusSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0xc0), ReferencedWedgeNumber => IntegerString],
    [(Group::Unknown(0x300c), 0xd0), ReferencedCompensatorNumber => IntegerString],
    [(Group::Unknown(0x300c), 0xe0), ReferencedBlockNumber => IntegerString],
    [(Group::Unknown(0x300c), 0xf0), ReferencedControlPointIndex => IntegerString],
    [(Group::Unknown(0x300c), 0xf2), ReferencedControlPointSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0xf4), ReferencedStartControlPointIndex => IntegerString],
    [(Group::Unknown(0x300c), 0xf6), ReferencedStopControlPointIndex => IntegerString],
    [(Group::Unknown(0x300c), 0x100), ReferencedRangeShifterNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x102), ReferencedLateralSpreadingDeviceNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x104), ReferencedRangeModulatorNumber => IntegerString],
    [(Group::Unknown(0x300c), 0x111), OmittedBeamTaskSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x112), ReasonForOmission => CodeString],
    [(Group::Unknown(0x300c), 0x113), ReasonForOmissionDescription => LongString],
    [(Group::Unknown(0x300c), 0x114), PrescriptionOverviewSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x115), TotalPrescriptionDose => FloatingPoint32],
    [(Group::Unknown(0x300c), 0x116), PlanOverviewSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x117), PlanOverviewIndex => UnsignedShort],
    [(Group::Unknown(0x300c), 0x118), ReferencedPlanOverviewIndex => UnsignedShort],
    [(Group::Unknown(0x300c), 0x119), NumberOfFractionsIncluded => UnsignedShort],
    [(Group::Unknown(0x300c), 0x120), DoseCalibrationConditionsSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x121), AbsorbedDoseToMetersetRatio => FloatingPoint64],
    [(Group::Unknown(0x300c), 0x122), DelineatedRadiationFieldSize => Repeated<FloatingPoint64, 2>],
    [(Group::Unknown(0x300c), 0x123), DoseCalibrationConditionsVerifiedFlag => CodeString],
    [(Group::Unknown(0x300c), 0x124), CalibrationReferencePointDepth => FloatingPoint64],
    [(Group::Unknown(0x300c), 0x125), GatingBeamHoldTransitionSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x126), BeamHoldTransition => CodeString],
    [(Group::Unknown(0x300c), 0x127), BeamHoldTransitionDateTime => DateTime],
    [(Group::Unknown(0x300c), 0x128), BeamHoldOriginatingDeviceSequence => ItemSequence],
    [(Group::Unknown(0x300c), 0x129), BeamHoldTransitionTriggerSource => CodeString],
    [(Group::Unknown(0x300e), 0x2), ApprovalStatus => CodeString],
    [(Group::Unknown(0x300e), 0x4), ReviewDate => Date],
    [(Group::Unknown(0x300e), 0x5), ReviewTime => Time],
    [(Group::Unknown(0x300e), 0x8), ReviewerName => PersonName],
    [(Group::Unknown(0x3010), 0x1), RadiobiologicalDoseEffectSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x2), RadiobiologicalDoseEffectFlag => CodeString],
    [(Group::Unknown(0x3010), 0x3), EffectiveDoseCalculationMethodCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x4), EffectiveDoseCalculationMethodCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x5), EffectiveDoseCalculationMethodDescription => LongString],
    [(Group::Unknown(0x3010), 0x6), ConceptualVolumeUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x7), OriginatingSOPInstanceReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x8), ConceptualVolumeConstituentSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x9), EquivalentConceptualVolumeInstanceReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0xa), EquivalentConceptualVolumesSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0xb), ReferencedConceptualVolumeUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0xc), ConceptualVolumeCombinationExpression => UnlimitedText],
    [(Group::Unknown(0x3010), 0xd), ConceptualVolumeConstituentIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0xe), ConceptualVolumeCombinationFlag => CodeString],
    [(Group::Unknown(0x3010), 0xf), ConceptualVolumeCombinationDescription => ShortText],
    [(Group::Unknown(0x3010), 0x10), ConceptualVolumeSegmentationDefinedFlag => CodeString],
    [(Group::Unknown(0x3010), 0x11), ConceptualVolumeSegmentationReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x12), ConceptualVolumeConstituentSegmentationReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x13), ConstituentConceptualVolumeUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x14), DerivationConceptualVolumeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x15), SourceConceptualVolumeUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x16), ConceptualVolumeDerivationAlgorithmSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x17), ConceptualVolumeDescription => ShortText],
    [(Group::Unknown(0x3010), 0x18), SourceConceptualVolumeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x19), AuthorIdentificationSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x1a), ManufacturerModelVersion => LongString],
    [(Group::Unknown(0x3010), 0x1b), DeviceAlternateIdentifier => UnlimitedCharacters],
    [(Group::Unknown(0x3010), 0x1c), DeviceAlternateIdentifierType => CodeString],
    [(Group::Unknown(0x3010), 0x1d), DeviceAlternateIdentifierFormat => LongText],
    [(Group::Unknown(0x3010), 0x1e), SegmentationCreationTemplateLabel => LongString],
    [(Group::Unknown(0x3010), 0x1f), SegmentationTemplateUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x20), ReferencedSegmentReferenceIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x21), SegmentReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x22), SegmentReferenceIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x23), DirectSegmentReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x24), CombinationSegmentReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x25), ConceptualVolumeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x26), SegmentedRTAccessoryDeviceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x27), SegmentCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x28), RelatedSegmentCharacteristicsSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x29), SegmentCharacteristicsPrecedence => UnsignedShort],
    [(Group::Unknown(0x3010), 0x2a), RTSegmentAnnotationSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x2b), SegmentAnnotationCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x2c), SegmentAnnotationTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x2d), DeviceLabel => LongString],
    [(Group::Unknown(0x3010), 0x2e), DeviceTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x2f), SegmentAnnotationTypeModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x30), PatientEquipmentRelationshipCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x31), ReferencedFiducialsUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x32), PatientTreatmentOrientationSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x33), UserContentLabel => ShortString],
    [(Group::Unknown(0x3010), 0x34), UserContentLongLabel => LongString],
    [(Group::Unknown(0x3010), 0x35), EntityLabel => ShortString],
    [(Group::Unknown(0x3010), 0x36), EntityName => LongString],
    [(Group::Unknown(0x3010), 0x37), EntityDescription => ShortText],
    [(Group::Unknown(0x3010), 0x38), EntityLongLabel => LongString],
    [(Group::Unknown(0x3010), 0x39), DeviceIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x3a), RTTreatmentPhaseIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x3b), RTTreatmentPhaseUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x3c), RTPrescriptionIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x3d), RTSegmentAnnotationIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x3e), BasisRTTreatmentPhaseIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x3f), RelatedRTTreatmentPhaseIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x40), ReferencedRTTreatmentPhaseIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x41), ReferencedRTPrescriptionIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x42), ReferencedParentRTPrescriptionIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x43), ManufacturerDeviceIdentifier => ShortText],
    [(Group::Unknown(0x3010), 0x44), InstanceLevelReferencedPerformedProcedureStepSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x45), RTTreatmentPhaseIntentPresenceFlag => CodeString],
    [(Group::Unknown(0x3010), 0x46), RadiotherapyTreatmentType => CodeString],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3010), 0x47), TeletherapyRadiationType => Delimited<CodeString>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3010), 0x48), BrachytherapySourceType => Delimited<CodeString>],
    [(Group::Unknown(0x3010), 0x49), ReferencedRTTreatmentPhaseSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x4a), ReferencedDirectSegmentInstanceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x4b), IntendedRTTreatmentPhaseSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x4c), IntendedPhaseStartDate => Date],
    [(Group::Unknown(0x3010), 0x4d), IntendedPhaseEndDate => Date],
    [(Group::Unknown(0x3010), 0x4e), RTTreatmentPhaseIntervalSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x4f), TemporalRelationshipIntervalAnchor => CodeString],
    [(Group::Unknown(0x3010), 0x50), MinimumNumberOfIntervalDays => FloatingPoint64],
    [(Group::Unknown(0x3010), 0x51), MaximumNumberOfIntervalDays => FloatingPoint64],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3010), 0x52), PertinentSOPClassesInStudy => Delimited<UniqueIdentifier>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3010), 0x53), PertinentSOPClassesInSeries => Delimited<UniqueIdentifier>],
    [(Group::Unknown(0x3010), 0x54), RTPrescriptionLabel => LongString],
    [(Group::Unknown(0x3010), 0x55), RTPhysicianIntentPredecessorSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x56), RTTreatmentApproachLabel => LongString],
    [(Group::Unknown(0x3010), 0x57), RTPhysicianIntentSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x58), RTPhysicianIntentIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x59), RTTreatmentIntentType => CodeString],
    [(Group::Unknown(0x3010), 0x5a), RTPhysicianIntentNarrative => UnlimitedText],
    [(Group::Unknown(0x3010), 0x5b), RTProtocolCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x5c), ReasonForSuperseding => ShortText],
    [(Group::Unknown(0x3010), 0x5d), RTDiagnosisCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x5e), ReferencedRTPhysicianIntentIndex => UnsignedShort],
    [(Group::Unknown(0x3010), 0x5f), RTPhysicianIntentInputInstanceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x60), RTAnatomicPrescriptionSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x61), PriorTreatmentDoseDescription => UnlimitedText],
    [(Group::Unknown(0x3010), 0x62), PriorTreatmentReferenceSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x63), DosimetricObjectiveEvaluationScope => CodeString],
    [(Group::Unknown(0x3010), 0x64), TherapeuticRoleCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x65), TherapeuticRoleTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x66), ConceptualVolumeOptimizationPrecedence => UnsignedShort],
    [(Group::Unknown(0x3010), 0x67), ConceptualVolumeCategoryCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x68), ConceptualVolumeBlockingConstraint => CodeString],
    [(Group::Unknown(0x3010), 0x69), ConceptualVolumeTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x6a), ConceptualVolumeTypeModifierCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x6b), RTPrescriptionSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x6c), DosimetricObjectiveSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x6d), DosimetricObjectiveTypeCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x6e), DosimetricObjectiveUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x6f), ReferencedDosimetricObjectiveUID => UniqueIdentifier],
    [(Group::Unknown(0x3010), 0x70), DosimetricObjectiveParameterSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x71), ReferencedDosimetricObjectivesSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x73), AbsoluteDosimetricObjectiveFlag => CodeString],
    [(Group::Unknown(0x3010), 0x74), DosimetricObjectiveWeight => FloatingPoint64],
    [(Group::Unknown(0x3010), 0x75), DosimetricObjectivePurpose => CodeString],
    [(Group::Unknown(0x3010), 0x76), PlanningInputInformationSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x77), TreatmentSite => LongString],
    [(Group::Unknown(0x3010), 0x78), TreatmentSiteCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x79), FractionPatternSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x7a), TreatmentTechniqueNotes => UnlimitedText],
    [(Group::Unknown(0x3010), 0x7b), PrescriptionNotes => UnlimitedText],
    [(Group::Unknown(0x3010), 0x7c), NumberOfIntervalFractions => IntegerString],
    [(Group::Unknown(0x3010), 0x7d), NumberOfFractions => UnsignedShort],
    [(Group::Unknown(0x3010), 0x7e), IntendedDeliveryDuration => UnsignedShort],
    [(Group::Unknown(0x3010), 0x7f), FractionationNotes => UnlimitedText],
    [(Group::Unknown(0x3010), 0x80), RTTreatmentTechniqueCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x81), PrescriptionNotesSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x82), FractionBasedRelationshipSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x83), FractionBasedRelationshipIntervalAnchor => CodeString],
    [(Group::Unknown(0x3010), 0x84), MinimumHoursBetweenFractions => FloatingPoint64],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3010), 0x85), IntendedFractionStartTime => Delimited<Time>],
    [(Group::Unknown(0x3010), 0x86), IntendedStartDayOfWeek => LongText],
    [(Group::Unknown(0x3010), 0x87), WeekdayFractionPatternSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x88), DeliveryTimeStructureCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x89), TreatmentSiteModifierCodeSequence => ItemSequence],
    /// NOTE: RET (2022e)
    [(Group::Unknown(0x3010), 0x90), RoboticBaseLocationIndicator => CodeString],
    [(Group::Unknown(0x3010), 0x91), RoboticPathNodeSetCodeSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x92), RoboticNodeIdentifier => UnsignedLong],
    [(Group::Unknown(0x3010), 0x93), RTTreatmentSourceCoordinates => Repeated<FloatingPoint64, 3>],
    [(Group::Unknown(0x3010), 0x94), RadiationSourceCoordinateSystemYawAngle => FloatingPoint64],
    [(Group::Unknown(0x3010), 0x95), RadiationSourceCoordinateSystemRollAngle => FloatingPoint64],
    [(Group::Unknown(0x3010), 0x96), RadiationSourceCoordinateSystemPitchAngle => FloatingPoint64],
    [(Group::Unknown(0x3010), 0x97), RoboticPathControlPointSequence => ItemSequence],
    [(Group::Unknown(0x3010), 0x98), TomotherapeuticControlPointSequence => ItemSequence],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3010), 0x99), TomotherapeuticLeafOpenDurations => Trailing<FloatingPoint64>],
    /// Multiplicity is 1-n
    [(Group::Unknown(0x3010), 0x9a), TomotherapeuticLeafInitialClosedDurations => Trailing<FloatingPoint64>],
    [(Group::Unknown(0x3010), 0xa0), ConceptualVolumeIdentificationSequence => ItemSequence],
    /// NOTE: RET
    [(Group::Unknown(0x4000), 0x10), Arbitrary => LongText],
    /// NOTE: RET
    [(Group::Unknown(0x4000), 0x4000), TextComments => LongText],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x40), ResultsID => ShortString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x42), ResultsIDIssuer => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x50), ReferencedInterpretationSequence => ItemSequence],
    /// NOTE: RET (2009)
    [(Group::Unknown(0x4008), 0xff), ReportProductionStatusTrial => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x100), InterpretationRecordedDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x101), InterpretationRecordedTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x102), InterpretationRecorder => PersonName],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x103), ReferenceToRecordedSound => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x108), InterpretationTranscriptionDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x109), InterpretationTranscriptionTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x10a), InterpretationTranscriber => PersonName],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x10b), InterpretationText => ShortText],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x10c), InterpretationAuthor => PersonName],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x111), InterpretationApproverSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x112), InterpretationApprovalDate => Date],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x113), InterpretationApprovalTime => Time],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x114), PhysicianApprovingInterpretation => PersonName],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x115), InterpretationDiagnosisDescription => LongText],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x117), InterpretationDiagnosisCodeSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x118), ResultsDistributionListSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x119), DistributionName => PersonName],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x11a), DistributionAddress => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x200), InterpretationID => ShortString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x202), InterpretationIDIssuer => LongString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x210), InterpretationTypeID => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x212), InterpretationStatusID => CodeString],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x300), Impressions => ShortText],
    /// NOTE: RET (2004)
    [(Group::Unknown(0x4008), 0x4000), ResultsComments => ShortText],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1), LowEnergyDetectors => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x2), HighEnergyDetectors => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x4), DetectorGeometrySequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1001), ThreatROIVoxelSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1004), ThreatROIBase => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1005), ThreatROIExtents => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1006), ThreatROIBitmap => MaybeSequenced<OtherByte>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1007), RouteSegmentID => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1008), GantryType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1009), OOIOwnerType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x100a), RouteSegmentSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1010), PotentialThreatObjectID => UnsignedShort],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1011), ThreatSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1012), ThreatCategory => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1013), ThreatCategoryDescription => LongText],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1014), ATDAbilityAssessment => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1015), ATDAssessmentFlag => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1016), ATDAssessmentProbability => FloatingPoint32],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1017), Mass => FloatingPoint32],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1018), Density => FloatingPoint32],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1019), ZEffective => FloatingPoint32],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x101a), BoardingPassID => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x101b), CenterOfMass => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x101c), CenterOfPTO => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    /// Multiplicity is 6-n
    [(Group::Unknown(0x4010), 0x101d), BoundingPolygon => Trailing<FloatingPoint32>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x101e), RouteSegmentStartLocationID => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x101f), RouteSegmentEndLocationID => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1020), RouteSegmentLocationIDType => CodeString],
    /// NOTE: DICOS
    /// Multiplicity is 1-n
    [(Group::Unknown(0x4010), 0x1021), AbortReason => Delimited<CodeString>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1023), VolumeOfPTO => FloatingPoint32],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1024), AbortFlag => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1025), RouteSegmentStartTime => DateTime],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1026), RouteSegmentEndTime => DateTime],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1027), TDRType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1028), InternationalRouteSegment => CodeString],
    /// NOTE: DICOS
    /// Multiplicity is 1-n
    [(Group::Unknown(0x4010), 0x1029), ThreatDetectionAlgorithmAndVersion => Delimited<LongString>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x102a), AssignedLocation => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x102b), AlarmDecisionTime => DateTime],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1031), AlarmDecision => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1033), NumberOfTotalObjects => UnsignedShort],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1034), NumberOfAlarmObjects => UnsignedShort],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1037), PTORepresentationSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1038), ATDAssessmentSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1039), TIPType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x103a), DICOSVersion => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1041), OOIOwnerCreationTime => DateTime],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1042), OOIType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1043), OOISize => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1044), AcquisitionStatus => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1045), BasisMaterialsCodeSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1046), PhantomType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1047), OOIOwnerSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1048), ScanType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1051), ItineraryID => LongString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1052), ItineraryIDType => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1053), ItineraryIDAssigningAuthority => LongString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1054), RouteID => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1055), RouteIDAssigningAuthority => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1056), InboundArrivalType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1058), CarrierID => ShortString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1059), CarrierIDAssigningAuthority => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1060), SourceOrientation => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1061), SourcePosition => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1062), BeltHeight => FloatingPoint32],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1064), AlgorithmRoutingCodeSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1067), TransportClassification => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1068), OOITypeDescriptor => LongText],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1069), TotalProcessingTime => FloatingPoint32],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x106c), DetectorCalibrationData => MaybeSequenced<OtherByte>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x106d), AdditionalScreeningPerformed => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x106e), AdditionalInspectionSelectionCriteria => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x106f), AdditionalInspectionMethodSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1070), AITDeviceType => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1071), QRMeasurementsSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1072), TargetMaterialSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1073), SNRThreshold => FloatingPoint64],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1075), ImageScaleRepresentation => DecimalString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1076), ReferencedPTOSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1077), ReferencedTDRInstanceSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1078), PTOLocationDescription => ShortText],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x1079), AnomalyLocatorIndicatorSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x107a), AnomalyLocatorIndicator => Repeated<FloatingPoint32, 3>],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x107b), PTORegionSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x107c), InspectionSelectionCriteria => CodeString],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x107d), SecondaryInspectionMethodSequence => ItemSequence],
    /// NOTE: DICOS
    [(Group::Unknown(0x4010), 0x107e), PRCSToRCSOrientation => Delimited<DecimalString>],
    [(Group::Unknown(0x4ffe), 0x1), MACParametersSequence => ItemSequence],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x5), CurveDimensions => UnsignedShort],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x10), NumberOfPoints => UnsignedShort],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x20), TypeOfData => CodeString],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x22), CurveDescription => LongString],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x30), AxisUnits => Delimited<ShortString>],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x40), AxisLabels => Delimited<ShortString>],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x103), DataValueRepresentation => UnsignedShort],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x104), MinimumCoordinateValue => Trailing<UnsignedShort>],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x105), MaximumCoordinateValue => Trailing<UnsignedShort>],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x106), CurveRange => Delimited<ShortString>],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x110), CurveDataDescriptor => Trailing<UnsignedShort>],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x112), CoordinateStartValue => Trailing<UnsignedShort>],
    /// NOTE: RET (2004)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x114), CoordinateStepValue => Trailing<UnsignedShort>],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x1001), CurveActivationLayer => CodeString],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2000), AudioType => UnsignedShort],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2002), AudioSampleFormat => UnsignedShort],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2004), NumberOfChannels => UnsignedShort],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2006), NumberOfSamples => UnsignedLong],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2008), SampleRate => UnsignedLong],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x200a), TotalTime => UnsignedLong],
    /// NOTE: RET (2004)
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x200c), AudioSampleData => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x200e), AudioComments => LongText],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2500), CurveLabel => LongString],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2600), CurveReferencedOverlaySequence => ItemSequence],
    /// NOTE: RET (2004)
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x2610), CurveReferencedOverlayGroup => UnsignedShort],
    /// NOTE: RET (2004)
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(@<group> Group::Unknown(0x5000..=0x50ff), 0x3000), CurveData => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x5200), 0x9229), SharedFunctionalGroupsSequence => ItemSequence],
    [(Group::Unknown(0x5200), 0x9230), PerFrameFunctionalGroupsSequence => ItemSequence],
    [(Group::Unknown(0x5400), 0x100), WaveformSequence => ItemSequence],
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(Group::Unknown(0x5400), 0x110), ChannelMinimumValue => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(Group::Unknown(0x5400), 0x112), ChannelMaximumValue => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x5400), 0x1004), WaveformBitsAllocated => UnsignedShort],
    [(Group::Unknown(0x5400), 0x1006), WaveformSampleInterpretation => CodeString],
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(Group::Unknown(0x5400), 0x100a), WaveformPaddingValue => MaybeSequenced<UnknownValue>],
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(Group::Unknown(0x5400), 0x1010), WaveformData => MaybeSequenced<UnknownValue>],
    [(Group::Unknown(0x5600), 0x10), FirstOrderPhaseCorrectionAngle => OtherFloat],
    [(Group::Unknown(0x5600), 0x20), SpectroscopyData => OtherFloat],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x10), OverlayRows => UnsignedShort],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x11), OverlayColumns => UnsignedShort],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x12), OverlayPlanes => UnsignedShort],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x15), NumberOfFramesInOverlay => IntegerString],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x22), OverlayDescription => LongString],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x40), OverlayType => CodeString],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x45), OverlaySubtype => LongString],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x50), OverlayOrigin => Repeated<SignedShort, 2>],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x51), ImageFrameOrigin => UnsignedShort],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x52), OverlayPlaneOrigin => UnsignedShort],
    /// NOTE: RET
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x60), OverlayCompressionCode => CodeString],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x61), OverlayCompressionOriginator => ShortString],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x62), OverlayCompressionLabel => ShortString],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x63), OverlayCompressionDescription => CodeString],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x66), OverlayCompressionStepPointers => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x68), OverlayRepeatInterval => UnsignedShort],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x69), OverlayBitsGrouped => UnsignedShort],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x100), OverlayBitsAllocated => UnsignedShort],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x102), OverlayBitPosition => UnsignedShort],
    /// NOTE: RET
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x110), OverlayFormat => CodeString],
    /// NOTE: RET
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x200), OverlayLocation => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x800), OverlayCodeLabel => Delimited<CodeString>],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x802), OverlayNumberOfTables => UnsignedShort],
    /// NOTE: RET (2007)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x803), OverlayCodeTableLocation => Trailing<AttributeTag>],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x804), OverlayBitsForCodeWord => UnsignedShort],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1001), OverlayActivationLayer => CodeString],
    /// NOTE: RET (1996)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1100), OverlayDescriptorGray => UnsignedShort],
    /// NOTE: RET (1996)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1101), OverlayDescriptorRed => UnsignedShort],
    /// NOTE: RET (1996)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1102), OverlayDescriptorGreen => UnsignedShort],
    /// NOTE: RET (1996)
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1103), OverlayDescriptorBlue => UnsignedShort],
    /// NOTE: RET (1996)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1200), OverlaysGray => Trailing<UnsignedShort>],
    /// NOTE: RET (1996)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1201), OverlaysRed => Trailing<UnsignedShort>],
    /// NOTE: RET (1996)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1202), OverlaysGreen => Trailing<UnsignedShort>],
    /// NOTE: RET (1996)
    /// Multiplicity is 1-n
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1203), OverlaysBlue => Trailing<UnsignedShort>],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1301), ROIArea => IntegerString],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1302), ROIMean => DecimalString],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1303), ROIStandardDeviation => DecimalString],
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x1500), OverlayLabel => LongString],
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x3000), OverlayData => MaybeSequenced<UnknownValue>],
    /// NOTE: RET
    [(@<group> Group::Unknown(0x6000..=0x60ff), 0x4000), OverlayComments => LongText],
    [(Group::Unknown(0x7fe0), 0x1), ExtendedOffsetTable => OtherVeryLong],
    [(Group::Unknown(0x7fe0), 0x2), ExtendedOffsetTableLengths => OtherVeryLong],
    [(Group::Unknown(0x7fe0), 0x3), EncapsulatedPixelDataValueTotalLength => UnsignedVeryLong],
    [(Group::Unknown(0x7fe0), 0x8), FloatPixelData => OtherFloat],
    [(Group::Unknown(0x7fe0), 0x9), DoubleFloatPixelData => OtherDouble],
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(Group::Unknown(0x7fe0), 0x10), PixelData => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x7fe0), 0x20), CoefficientsSDVN => OtherWord],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x7fe0), 0x30), CoefficientsSDHN => OtherWord],
    /// NOTE: RET (2007)
    [(Group::Unknown(0x7fe0), 0x40), CoefficientsSDDN => OtherWord],
    /// NOTE: RET (2007)
    /// Multiple reprs specified: OtherByte, OtherWord
    /// Multiplicity is 1
    [(@<group> Group::Unknown(0x7f00..=0x7fff), 0x10), VariablePixelData => MaybeSequenced<UnknownValue>],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x7f00..=0x7fff), 0x11), VariableNextDataGroup => UnsignedShort],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x7f00..=0x7fff), 0x20), VariableCoefficientsSDVN => OtherWord],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x7f00..=0x7fff), 0x30), VariableCoefficientsSDHN => OtherWord],
    /// NOTE: RET (2007)
    [(@<group> Group::Unknown(0x7f00..=0x7fff), 0x40), VariableCoefficientsSDDN => OtherWord],
    [(Group::Unknown(0xfffa), 0xfffa), DigitalSignaturesSequence => ItemSequence],
    [(Group::Unknown(0xfffc), 0xfffc), DataSetTrailingPadding => MaybeSequenced<OtherByte>],
}
