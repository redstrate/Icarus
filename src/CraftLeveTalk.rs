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
pub struct CraftLeveTalkSheet {
    sheet: Sheet,
}
impl CraftLeveTalkSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 42usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::String,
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
        let exh = resolver.read_excel_sheet_header("CraftLeveTalk")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CraftLeveTalk", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CraftLeveTalkRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CraftLeveTalkRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CraftLeveTalkSheet {
    type Row = CraftLeveTalkRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[12].into_u32().copied()?,
            Unknown1: row.columns[30].into_i32().copied()?,
            Unknown2: row.columns[6].into_u8().copied()?,
            Unknown3: row.columns[18].into_i8().copied()?,
            Unknown4: row.columns[24].into_i8().copied()?,
            Unknown5: row.columns[0].into_bool().copied()?,
            Unknown6: row.columns[13].into_u32().copied()?,
            Unknown7: row.columns[31].into_i32().copied()?,
            Unknown8: row.columns[7].into_u8().copied()?,
            Unknown9: row.columns[19].into_i8().copied()?,
            Unknown10: row.columns[25].into_i8().copied()?,
            Unknown11: row.columns[1].into_bool().copied()?,
            Unknown12: row.columns[14].into_u32().copied()?,
            Unknown13: row.columns[32].into_i32().copied()?,
            Unknown14: row.columns[8].into_u8().copied()?,
            Unknown15: row.columns[20].into_i8().copied()?,
            Unknown16: row.columns[26].into_i8().copied()?,
            Unknown17: row.columns[2].into_bool().copied()?,
            Unknown18: row.columns[15].into_u32().copied()?,
            Unknown19: row.columns[33].into_i32().copied()?,
            Unknown20: row.columns[9].into_u8().copied()?,
            Unknown21: row.columns[21].into_i8().copied()?,
            Unknown22: row.columns[27].into_i8().copied()?,
            Unknown23: row.columns[3].into_bool().copied()?,
            Unknown24: row.columns[16].into_u32().copied()?,
            Unknown25: row.columns[34].into_i32().copied()?,
            Unknown26: row.columns[10].into_u8().copied()?,
            Unknown27: row.columns[22].into_i8().copied()?,
            Unknown28: row.columns[28].into_i8().copied()?,
            Unknown29: row.columns[4].into_bool().copied()?,
            Unknown30: row.columns[17].into_u32().copied()?,
            Unknown31: row.columns[35].into_i32().copied()?,
            Unknown32: row.columns[11].into_u8().copied()?,
            Unknown33: row.columns[23].into_i8().copied()?,
            Unknown34: row.columns[29].into_i8().copied()?,
            Unknown35: row.columns[5].into_bool().copied()?,
            Talk: [
                row.columns[36].into_string().cloned()?,
                row.columns[37].into_string().cloned()?,
                row.columns[38].into_string().cloned()?,
                row.columns[39].into_string().cloned()?,
                row.columns[40].into_string().cloned()?,
                row.columns[41].into_string().cloned()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a CraftLeveTalkSheet {
    type Item = (u32, Vec<(u16, CraftLeveTalkRow)>);
    type IntoIter = StructuredSheetIterator<'a, CraftLeveTalkSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CraftLeveTalkSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CraftLeveTalkRow {
    pub Unknown0: u32,
    pub Unknown1: i32,
    pub Unknown2: u8,
    pub Unknown3: i8,
    pub Unknown4: i8,
    pub Unknown5: bool,
    pub Unknown6: u32,
    pub Unknown7: i32,
    pub Unknown8: u8,
    pub Unknown9: i8,
    pub Unknown10: i8,
    pub Unknown11: bool,
    pub Unknown12: u32,
    pub Unknown13: i32,
    pub Unknown14: u8,
    pub Unknown15: i8,
    pub Unknown16: i8,
    pub Unknown17: bool,
    pub Unknown18: u32,
    pub Unknown19: i32,
    pub Unknown20: u8,
    pub Unknown21: i8,
    pub Unknown22: i8,
    pub Unknown23: bool,
    pub Unknown24: u32,
    pub Unknown25: i32,
    pub Unknown26: u8,
    pub Unknown27: i8,
    pub Unknown28: i8,
    pub Unknown29: bool,
    pub Unknown30: u32,
    pub Unknown31: i32,
    pub Unknown32: u8,
    pub Unknown33: i8,
    pub Unknown34: i8,
    pub Unknown35: bool,
    pub Talk: [SeString; 6],
}
