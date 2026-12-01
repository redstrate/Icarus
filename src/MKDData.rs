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
pub struct MKDDataSheet {
    sheet: Sheet,
}
impl MKDDataSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MKDData")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MKDData", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MKDDataRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MKDDataRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MKDDataSheet {
    type Row = MKDDataRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ZoneName: row.columns[2].into_u32().copied()?,
            CurrencyItem: [
                row.columns[3].into_u32().copied()?,
                row.columns[6].into_u32().copied()?,
            ],
            CipherItem: row.columns[9].into_u32().copied()?,
            Unknown10: row.columns[12].into_u32().copied()?,
            CurrencyName: [
                row.columns[4].into_u32().copied()?,
                row.columns[7].into_u32().copied()?,
            ],
            CipherName: row.columns[10].into_i32().copied()?,
            Unknown8: row.columns[13].into_i32().copied()?,
            Unknown11: row.columns[5].into_i32().copied()?,
            Unknown12: row.columns[8].into_i32().copied()?,
            Quest: row.columns[11].into_i32().copied()?,
            Unknown13: row.columns[14].into_i32().copied()?,
            Unknown14: row.columns[0].into_u8().copied()?,
            Unknown9: row.columns[1].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MKDDataSheet {
    type Item = (u32, Vec<(u16, MKDDataRow)>);
    type IntoIter = StructuredSheetIterator<'a, MKDDataSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MKDDataSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MKDDataRow {
    pub ZoneName: u32,
    pub CurrencyItem: [u32; 2],
    pub CipherItem: u32,
    pub Unknown10: u32,
    pub CurrencyName: [u32; 2],
    pub CipherName: i32,
    ///"Minimum Knowledge Level?"
    pub Unknown8: i32,
    pub Unknown11: i32,
    pub Unknown12: i32,
    pub Quest: i32,
    pub Unknown13: i32,
    pub Unknown14: u8,
    pub Unknown9: u8,
}
