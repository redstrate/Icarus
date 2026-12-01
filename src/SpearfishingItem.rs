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
pub struct SpearfishingItemSheet {
    sheet: Sheet,
}
impl SpearfishingItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 9usize] = [
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool1,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("SpearfishingItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "SpearfishingItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SpearfishingItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<SpearfishingItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SpearfishingItemSheet {
    type Row = SpearfishingItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Description: row.columns[0].into_string().cloned()?,
            Item: row.columns[1].into_i32().copied()?,
            GatheringItemLevel: row.columns[2].into_u16().copied()?,
            Unknown2: row.columns[3].into_u16().copied()?,
            SpearfishingNotebook: row.columns[6].into_u16().copied()?,
            GatheringSubCategory: row.columns[7].into_u16().copied()?,
            FishingRecordType: row.columns[5].into_u8().copied()?,
            IsHidden: row.columns[4].into_bool().copied()?,
            IsInLog: row.columns[8].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SpearfishingItemSheet {
    type Item = (u32, Vec<(u16, SpearfishingItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, SpearfishingItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SpearfishingItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for SpearfishingItemSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Item.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SpearfishingItemRow {
    pub Description: SeString,
    pub Item: i32,
    pub GatheringItemLevel: u16,
    pub Unknown2: u16,
    pub SpearfishingNotebook: u16,
    pub GatheringSubCategory: u16,
    pub FishingRecordType: u8,
    pub IsHidden: bool,
    pub IsInLog: bool,
}
