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
pub struct MiniGameRASheet {
    sheet: Sheet,
}
impl MiniGameRASheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 1u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 22usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MiniGameRA")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MiniGameRA", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MiniGameRARow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MiniGameRARow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MiniGameRASheet {
    type Row = MiniGameRARow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[7].into_u32().copied()?,
            Unknown1: row.columns[0].into_i32().copied()?,
            Icon: row.columns[1].into_i32().copied()?,
            Image: row.columns[2].into_i32().copied()?,
            BGM: row.columns[3].into_i32().copied()?,
            Unknown2: row.columns[4].into_i32().copied()?,
            Unknown3: row.columns[11].into_u16().copied()?,
            Unknown4: row.columns[12].into_u16().copied()?,
            Unknown5: row.columns[13].into_u16().copied()?,
            Unknown6: row.columns[14].into_i16().copied()?,
            Unknown7: row.columns[15].into_i16().copied()?,
            Unknown8: row.columns[16].into_i16().copied()?,
            Unknown9: row.columns[17].into_i16().copied()?,
            Unknown10: row.columns[18].into_u8().copied()?,
            Unknown11: row.columns[19].into_u8().copied()?,
            Unknown12: row.columns[20].into_u8().copied()?,
            Unknown13: row.columns[21].into_u8().copied()?,
            Unknown14: row.columns[5].into_bool().copied()?,
            Unknown15: row.columns[6].into_bool().copied()?,
            Unknown16: row.columns[8].into_bool().copied()?,
            Unknown17: row.columns[9].into_bool().copied()?,
            Unknown18: row.columns[10].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MiniGameRASheet {
    type Item = (u32, Vec<(u16, MiniGameRARow)>);
    type IntoIter = StructuredSheetIterator<'a, MiniGameRASheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MiniGameRASheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MiniGameRARow {
    pub Unknown0: u32,
    pub Unknown1: i32,
    pub Icon: i32,
    pub Image: i32,
    pub BGM: i32,
    pub Unknown2: i32,
    pub Unknown3: u16,
    pub Unknown4: u16,
    pub Unknown5: u16,
    pub Unknown6: i16,
    pub Unknown7: i16,
    pub Unknown8: i16,
    pub Unknown9: i16,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: u8,
    pub Unknown14: bool,
    pub Unknown15: bool,
    pub Unknown16: bool,
    pub Unknown17: bool,
    pub Unknown18: bool,
}
