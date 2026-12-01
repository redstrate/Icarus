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
pub struct MiniGameTurnBreakEnemySheet {
    sheet: Sheet,
}
impl MiniGameTurnBreakEnemySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 35usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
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
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MiniGameTurnBreakEnemy")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MiniGameTurnBreakEnemy", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MiniGameTurnBreakEnemyRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<MiniGameTurnBreakEnemyRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MiniGameTurnBreakEnemySheet {
    type Row = MiniGameTurnBreakEnemyRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[28].into_i32().copied()?,
            Unknown1: row.columns[20].into_u8().copied()?,
            Unknown2: row.columns[24].into_u8().copied()?,
            Unknown3: row.columns[12].into_bool().copied()?,
            Unknown4: row.columns[16].into_bool().copied()?,
            Unknown5: row.columns[29].into_i32().copied()?,
            Unknown6: row.columns[21].into_u8().copied()?,
            Unknown7: row.columns[25].into_u8().copied()?,
            Unknown8: row.columns[13].into_bool().copied()?,
            Unknown9: row.columns[17].into_bool().copied()?,
            Unknown10: row.columns[30].into_i32().copied()?,
            Unknown11: row.columns[22].into_u8().copied()?,
            Unknown12: row.columns[26].into_u8().copied()?,
            Unknown13: row.columns[14].into_bool().copied()?,
            Unknown14: row.columns[18].into_bool().copied()?,
            Unknown15: row.columns[31].into_i32().copied()?,
            Unknown16: row.columns[23].into_u8().copied()?,
            Unknown17: row.columns[27].into_u8().copied()?,
            Unknown18: row.columns[15].into_bool().copied()?,
            Unknown19: row.columns[19].into_bool().copied()?,
            Unknown20: row.columns[3].into_i32().copied()?,
            Unknown21: row.columns[7].into_i32().copied()?,
            Unknown22: row.columns[0].into_u8().copied()?,
            Unknown23: row.columns[1].into_u8().copied()?,
            Unknown24: row.columns[2].into_u8().copied()?,
            Unknown25: row.columns[5].into_u8().copied()?,
            Unknown26: row.columns[6].into_u8().copied()?,
            Unknown27: row.columns[8].into_u8().copied()?,
            Unknown28: row.columns[9].into_u8().copied()?,
            Unknown29: row.columns[10].into_u8().copied()?,
            Unknown30: row.columns[11].into_u8().copied()?,
            Unknown31: row.columns[32].into_u8().copied()?,
            Unknown32: row.columns[33].into_u8().copied()?,
            Unknown33: row.columns[34].into_u8().copied()?,
            Unknown34: row.columns[4].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MiniGameTurnBreakEnemySheet {
    type Item = (u32, Vec<(u16, MiniGameTurnBreakEnemyRow)>);
    type IntoIter = StructuredSheetIterator<'a, MiniGameTurnBreakEnemySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MiniGameTurnBreakEnemySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MiniGameTurnBreakEnemyRow {
    pub Unknown0: i32,
    pub Unknown1: u8,
    pub Unknown2: u8,
    pub Unknown3: bool,
    pub Unknown4: bool,
    pub Unknown5: i32,
    pub Unknown6: u8,
    pub Unknown7: u8,
    pub Unknown8: bool,
    pub Unknown9: bool,
    pub Unknown10: i32,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: bool,
    pub Unknown14: bool,
    pub Unknown15: i32,
    pub Unknown16: u8,
    pub Unknown17: u8,
    pub Unknown18: bool,
    pub Unknown19: bool,
    pub Unknown20: i32,
    pub Unknown21: i32,
    pub Unknown22: u8,
    pub Unknown23: u8,
    pub Unknown24: u8,
    pub Unknown25: u8,
    pub Unknown26: u8,
    pub Unknown27: u8,
    pub Unknown28: u8,
    pub Unknown29: u8,
    pub Unknown30: u8,
    pub Unknown31: u8,
    pub Unknown32: u8,
    pub Unknown33: u8,
    pub Unknown34: bool,
}
