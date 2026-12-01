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
pub struct CreditSheet {
    sheet: Sheet,
}
impl CreditSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Credit")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Credit", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CreditRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CreditRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CreditSheet {
    type Row = CreditRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Roles1: row.columns[1].into_u16().copied()?,
            JapaneseCast1: row.columns[2].into_u16().copied()?,
            EnglishCast1: row.columns[3].into_u16().copied()?,
            FrenchCast1: row.columns[4].into_u16().copied()?,
            GermanCast1: row.columns[5].into_u16().copied()?,
            Roles2: row.columns[6].into_u16().copied()?,
            JapaneseCast2: row.columns[7].into_u16().copied()?,
            EnglishCast2: row.columns[8].into_u16().copied()?,
            FrenchCast2: row.columns[9].into_u16().copied()?,
            GermanCast2: row.columns[10].into_u16().copied()?,
            Unknown0: row.columns[0].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CreditSheet {
    type Item = (u32, Vec<(u16, CreditRow)>);
    type IntoIter = StructuredSheetIterator<'a, CreditSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CreditSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CreditRow {
    pub Roles1: u16,
    pub JapaneseCast1: u16,
    pub EnglishCast1: u16,
    pub FrenchCast1: u16,
    pub GermanCast1: u16,
    pub Roles2: u16,
    pub JapaneseCast2: u16,
    pub EnglishCast2: u16,
    pub FrenchCast2: u16,
    pub GermanCast2: u16,
    pub Unknown0: u8,
}
