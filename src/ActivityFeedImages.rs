//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone, Default)]
pub struct ActivityFeedImagesSheet {
    sheet: Sheet,
}
impl ActivityFeedImagesSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 5usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ActivityFeedImages")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ActivityFeedImages", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ActivityFeedImagesRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ActivityFeedImagesRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ActivityFeedImagesSheet {
    type Row = ActivityFeedImagesRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ExpansionImage: row.columns[0].into_string().cloned()?,
            ActivityFeedJA: row.columns[1].into_string().cloned()?,
            ActivityFeedEN: row.columns[2].into_string().cloned()?,
            ActivityFeedDE: row.columns[3].into_string().cloned()?,
            ActivityFeedFR: row.columns[4].into_string().cloned()?,
        })
    }
}
impl<'a> IntoIterator for &'a ActivityFeedImagesSheet {
    type Item = (u32, Vec<(u16, ActivityFeedImagesRow)>);
    type IntoIter = StructuredSheetIterator<'a, ActivityFeedImagesSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ActivityFeedImagesSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityFeedImagesRow {
    pub ExpansionImage: SeString,
    pub ActivityFeedJA: SeString,
    pub ActivityFeedEN: SeString,
    pub ActivityFeedDE: SeString,
    pub ActivityFeedFR: SeString,
}
