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
pub struct WKSScoreListSheet {
    sheet: Sheet,
}
impl WKSScoreListSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("WKSScoreList")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WKSScoreList", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WKSScoreListRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WKSScoreListRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WKSScoreListSheet {
    type Row = WKSScoreListRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ScoreItemId: row.columns[6].into_u32().copied()?,
            Achievement50k: row.columns[2].into_u16().copied()?,
            Achievement150k: row.columns[3].into_u16().copied()?,
            Achievement500k: row.columns[4].into_u16().copied()?,
            MasteryAchievement: row.columns[5].into_u16().copied()?,
            Unknown3: row.columns[1].into_u8().copied()?,
            ClassJob: row.columns[0].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WKSScoreListSheet {
    type Item = (u32, Vec<(u16, WKSScoreListRow)>);
    type IntoIter = StructuredSheetIterator<'a, WKSScoreListSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WKSScoreListSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WKSScoreListRow {
    pub ScoreItemId: u32,
    pub Achievement50k: u16,
    pub Achievement150k: u16,
    pub Achievement500k: u16,
    pub MasteryAchievement: u16,
    pub Unknown3: u8,
    pub ClassJob: i8,
}
