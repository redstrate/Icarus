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
pub struct OmikujiSheet {
    sheet: Sheet,
}
impl OmikujiSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Omikuji")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Omikuji", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<OmikujiRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<OmikujiRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for OmikujiSheet {
    type Row = OmikujiRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Fortune: row.columns[5].into_string().cloned()?,
            Description: row.columns[6].into_string().cloned()?,
            GuidanceAdventure: row.columns[0].into_i32().copied()?,
            GuidanceRelationships: row.columns[1].into_i32().copied()?,
            GuidanceProsperity: row.columns[2].into_i32().copied()?,
            GuidanceConflict: row.columns[3].into_i32().copied()?,
            GuidanceFavor: row.columns[4].into_i32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a OmikujiSheet {
    type Item = (u32, Vec<(u16, OmikujiRow)>);
    type IntoIter = StructuredSheetIterator<'a, OmikujiSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, OmikujiSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for OmikujiSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Fortune.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct OmikujiRow {
    pub Fortune: SeString,
    pub Description: SeString,
    pub GuidanceAdventure: i32,
    pub GuidanceRelationships: i32,
    pub GuidanceProsperity: i32,
    pub GuidanceConflict: i32,
    pub GuidanceFavor: i32,
}
