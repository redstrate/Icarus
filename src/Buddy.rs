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
pub struct BuddySheet {
    sheet: Sheet,
}
impl BuddySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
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
        let exh = resolver.read_excel_sheet_header("Buddy")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Buddy", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BuddyRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BuddyRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BuddySheet {
    type Row = BuddyRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            SoundEffect4: row.columns[4].into_string().cloned()?,
            SoundEffect3: row.columns[5].into_string().cloned()?,
            SoundEffect2: row.columns[6].into_string().cloned()?,
            SoundEffect1: row.columns[7].into_string().cloned()?,
            QuestRequirement2: row.columns[1].into_i32().copied()?,
            QuestRequirement1: row.columns[2].into_i32().copied()?,
            BaseEquip: row.columns[3].into_i32().copied()?,
            Base: row.columns[0].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BuddySheet {
    type Item = (u32, Vec<(u16, BuddyRow)>);
    type IntoIter = StructuredSheetIterator<'a, BuddySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BuddySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BuddyRow {
    pub SoundEffect4: SeString,
    pub SoundEffect3: SeString,
    pub SoundEffect2: SeString,
    pub SoundEffect1: SeString,
    pub QuestRequirement2: i32,
    pub QuestRequirement1: i32,
    pub BaseEquip: i32,
    pub Base: u8,
}
