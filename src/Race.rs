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
pub struct RaceSheet {
    sheet: Sheet,
}
impl RaceSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Race")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Race", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RaceRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RaceRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RaceSheet {
    type Row = RaceRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Masculine: row.columns[0].into_string().cloned()?,
            Feminine: row.columns[1].into_string().cloned()?,
            RSEMBody: row.columns[2].into_i32().copied()?,
            RSEFBody: row.columns[6].into_i32().copied()?,
            RSEMHands: row.columns[3].into_i32().copied()?,
            RSEFHands: row.columns[7].into_i32().copied()?,
            RSEMLegs: row.columns[4].into_i32().copied()?,
            RSEFLegs: row.columns[8].into_i32().copied()?,
            RSEMFeet: row.columns[5].into_i32().copied()?,
            RSEFFeet: row.columns[9].into_i32().copied()?,
            Unknown0: row.columns[10].into_u8().copied()?,
            ExPac: row.columns[11].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RaceSheet {
    type Item = (u32, Vec<(u16, RaceRow)>);
    type IntoIter = StructuredSheetIterator<'a, RaceSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RaceSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for RaceSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Feminine.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RaceRow {
    pub Masculine: SeString,
    pub Feminine: SeString,
    pub RSEMBody: i32,
    pub RSEFBody: i32,
    pub RSEMHands: i32,
    pub RSEFHands: i32,
    pub RSEMLegs: i32,
    pub RSEFLegs: i32,
    pub RSEMFeet: i32,
    pub RSEFFeet: i32,
    pub Unknown0: u8,
    pub ExPac: u8,
}
