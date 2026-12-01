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
pub struct RecipeLevelTableSheet {
    sheet: Sheet,
}
impl RecipeLevelTableSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("RecipeLevelTable")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "RecipeLevelTable", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RecipeLevelTableRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RecipeLevelTableRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RecipeLevelTableSheet {
    type Row = RecipeLevelTableRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Quality: row.columns[4].into_u32().copied()?,
            SuggestedCraftsmanship: row.columns[2].into_u16().copied()?,
            Difficulty: row.columns[3].into_u16().copied()?,
            Durability: row.columns[9].into_u16().copied()?,
            ConditionsFlag: row.columns[10].into_u16().copied()?,
            ClassJobLevel: row.columns[0].into_u8().copied()?,
            Stars: row.columns[1].into_u8().copied()?,
            ProgressDivider: row.columns[5].into_u8().copied()?,
            QualityDivider: row.columns[6].into_u8().copied()?,
            ProgressModifier: row.columns[7].into_u8().copied()?,
            QualityModifier: row.columns[8].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RecipeLevelTableSheet {
    type Item = (u32, Vec<(u16, RecipeLevelTableRow)>);
    type IntoIter = StructuredSheetIterator<'a, RecipeLevelTableSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RecipeLevelTableSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeLevelTableRow {
    pub Quality: u32,
    pub SuggestedCraftsmanship: u16,
    pub Difficulty: u16,
    pub Durability: u16,
    pub ConditionsFlag: u16,
    pub ClassJobLevel: u8,
    pub Stars: u8,
    pub ProgressDivider: u8,
    pub QualityDivider: u8,
    pub ProgressModifier: u8,
    pub QualityModifier: u8,
}
