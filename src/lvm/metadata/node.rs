use crate::lvm::metadata::MetadataValue;
use std::collections::HashMap;

#[derive(PartialEq, Clone, Debug)]
pub struct MetadataNode {
    pub section: Option<HashMap<String, MetadataNode>>,
    pub array: Option<Vec<MetadataValue>>,
}

impl MetadataNode {
    pub fn empty() -> Self {
        Self {
            section: None,
            array: None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        self.array.as_ref()?.first()?.as_str()
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.array.as_ref()?.first()?.as_i64()
    }

    pub fn as_f64(&self) -> Option<f64> {
        self.array.as_ref()?.first()?.as_f64()
    }

    pub fn as_array(&self) -> Option<&[MetadataValue]> {
        Some(self.array.as_ref()?.as_slice())
    }

    pub fn as_section(&self) -> Option<&HashMap<String, MetadataNode>> {
        self.section.as_ref()
    }
}

impl From<&str> for MetadataNode {
    fn from(value: &str) -> Self {
        Self {
            section: None,
            array: Some(vec![value.into()]),
        }
    }
}

impl From<i64> for MetadataNode {
    fn from(value: i64) -> Self {
        Self {
            section: None,
            array: Some(vec![value.into()]),
        }
    }
}

impl From<f64> for MetadataNode {
    fn from(value: f64) -> Self {
        Self {
            section: None,
            array: Some(vec![value.into()]),
        }
    }
}

impl From<Vec<MetadataValue>> for MetadataNode {
    fn from(value: Vec<MetadataValue>) -> Self {
        Self {
            section: None,
            array: Some(value),
        }
    }
}

impl From<HashMap<String, MetadataNode>> for MetadataNode {
    fn from(value: HashMap<String, MetadataNode>) -> Self {
        Self {
            section: Some(value),
            array: None,
        }
    }
}

impl<const N: usize> From<[(String, MetadataNode); N]> for MetadataNode {
    fn from(value: [(String, MetadataNode); N]) -> Self {
        Self {
            section: Some(value.into()),
            array: None,
        }
    }
}
