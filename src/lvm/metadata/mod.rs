mod area;
mod area_header;
mod error;
mod location;
mod node;
mod parse;
mod value;

#[allow(unused_imports)]
pub use self::{
    area::MetadataArea, error::MetadataError, error::MetadataSyntaxError, value::MetadataValue,
};
use crate::lvm::metadata::node::MetadataNode;
use itertools::Itertools;
use std::collections::HashMap;
use winnow::error::EmptyError;
use winnow::Parser;

#[derive(PartialEq, Clone, Debug)]
pub struct Metadata {
    root: HashMap<String, MetadataNode>,
}

impl Metadata {
    pub fn parse<Buffer: AsRef<[u8]>>(buffer: Buffer) -> Result<Self, MetadataSyntaxError<Buffer>> {
        match parse::metadata::<_, EmptyError>.parse(buffer.as_ref()) {
            Err(_) => Err(MetadataSyntaxError { buffer }),
            Ok(metadata) => Ok(metadata),
        }
    }

    pub fn volume_group_name(&self) -> Result<&String, MetadataError> {
        self.volume_group().map(|(name, _)| name)
    }

    pub fn uuid(&self) -> Result<&str, MetadataError> {
        self.volume_group_metadata()
            .and_then(|metadata| metadata.get("uuid").ok_or(MetadataError::InvalidUuid))
            .and_then(|uuid| uuid.as_str().ok_or(MetadataError::InvalidUuid))
    }

    pub fn sequence_number(&self) -> Result<i64, MetadataError> {
        self.volume_group_metadata()
            .and_then(|metadata| {
                metadata
                    .get("seqno")
                    .ok_or(MetadataError::InvalidSequenceNumber)
            })
            .and_then(|sequence_number| {
                sequence_number
                    .as_i64()
                    .ok_or(MetadataError::InvalidSequenceNumber)
            })
    }

    fn volume_group(&self) -> Result<(&String, &HashMap<String, MetadataNode>), MetadataError> {
        self.root
            .iter()
            .filter_map(|(key, value)| value.as_section().map(|metadata| (key, metadata)))
            .exactly_one()
            .map_err(|_| MetadataError::InvalidVolumeGroup)
    }

    fn volume_group_metadata(&self) -> Result<&HashMap<String, MetadataNode>, MetadataError> {
        self.volume_group().map(|(_, metadata)| metadata)
    }
}
