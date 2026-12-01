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
pub struct ShellFixedFromCommandSheet {
    sheet: Sheet,
}
impl ShellFixedFromCommandSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 38usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt64,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ShellFixedFromCommand")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ShellFixedFromCommand", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ShellFixedFromCommandRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<ShellFixedFromCommandRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ShellFixedFromCommandSheet {
    type Row = ShellFixedFromCommandRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[8].into_u64().copied()?,
            Unknown1: row.columns[9].into_u64().copied()?,
            Unknown2: row.columns[10].into_u64().copied()?,
            Unknown3: row.columns[11].into_u64().copied()?,
            Unknown4: row.columns[12].into_u64().copied()?,
            Unknown5: row.columns[2].into_u32().copied()?,
            Unknown6: row.columns[3].into_u32().copied()?,
            Unknown7: row.columns[6].into_u32().copied()?,
            Unknown22: [
                row.columns[22].into_i32().copied()?,
                row.columns[24].into_i32().copied()?,
                row.columns[26].into_i32().copied()?,
                row.columns[28].into_i32().copied()?,
                row.columns[30].into_i32().copied()?,
                row.columns[32].into_i32().copied()?,
                row.columns[34].into_i32().copied()?,
                row.columns[36].into_i32().copied()?,
                row.columns[23].into_i32().copied()?,
                row.columns[25].into_i32().copied()?,
                row.columns[27].into_i32().copied()?,
                row.columns[29].into_i32().copied()?,
                row.columns[31].into_i32().copied()?,
                row.columns[33].into_i32().copied()?,
                row.columns[35].into_i32().copied()?,
                row.columns[37].into_i32().copied()?,
            ],
            Unknown8: row.columns[7].into_u8().copied()?,
            Unknown9: row.columns[13].into_u8().copied()?,
            Unknown10: row.columns[14].into_u8().copied()?,
            Unknown11: row.columns[15].into_u8().copied()?,
            Unknown12: row.columns[16].into_u8().copied()?,
            Unknown13: row.columns[17].into_u8().copied()?,
            Unknown14: row.columns[18].into_u8().copied()?,
            Unknown15: row.columns[19].into_u8().copied()?,
            Unknown16: row.columns[20].into_u8().copied()?,
            Unknown17: row.columns[21].into_u8().copied()?,
            Unknown18: row.columns[0].into_bool().copied()?,
            Unknown19: row.columns[1].into_bool().copied()?,
            Unknown20: row.columns[4].into_bool().copied()?,
            Unknown21: row.columns[5].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ShellFixedFromCommandSheet {
    type Item = (u32, Vec<(u16, ShellFixedFromCommandRow)>);
    type IntoIter = StructuredSheetIterator<'a, ShellFixedFromCommandSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ShellFixedFromCommandSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ShellFixedFromCommandRow {
    pub Unknown0: u64,
    pub Unknown1: u64,
    pub Unknown2: u64,
    pub Unknown3: u64,
    pub Unknown4: u64,
    pub Unknown5: u32,
    pub Unknown6: u32,
    pub Unknown7: u32,
    pub Unknown22: [i32; 16],
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: u8,
    pub Unknown14: u8,
    pub Unknown15: u8,
    pub Unknown16: u8,
    pub Unknown17: u8,
    pub Unknown18: bool,
    pub Unknown19: bool,
    pub Unknown20: bool,
    pub Unknown21: bool,
}
