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
pub struct TransformationSheet {
    sheet: Sheet,
}
impl TransformationSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 40usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Bool,
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::UInt16,
        ColumnDataType::Bool,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Transformation")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Transformation", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TransformationRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<TransformationRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TransformationSheet {
    type Row = TransformationRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Speed: row.columns[24].into_f32().copied()?,
            Scale: row.columns[25].into_f32().copied()?,
            Action6: row.columns[33].into_u32().copied()?,
            BNpcCustomize: row.columns[3].into_i32().copied()?,
            NpcEquip: row.columns[4].into_i32().copied()?,
            BNpcName: row.columns[2].into_u16().copied()?,
            Action: [
                row.columns[6].into_u16().copied()?,
                row.columns[8].into_u16().copied()?,
                row.columns[10].into_u16().copied()?,
                row.columns[12].into_u16().copied()?,
                row.columns[14].into_u16().copied()?,
                row.columns[16].into_u16().copied()?,
                row.columns[18].into_u16().copied()?,
            ],
            RemoveAction: row.columns[19].into_u16().copied()?,
            StartVFX: row.columns[31].into_u16().copied()?,
            EndVFX: row.columns[32].into_u16().copied()?,
            Action7: row.columns[36].into_u16().copied()?,
            Model: row.columns[1].into_i16().copied()?,
            Unknown0: row.columns[0].into_u8().copied()?,
            Unknown1: row.columns[22].into_u8().copied()?,
            RPParameter: row.columns[37].into_u8().copied()?,
            Unknown3: row.columns[34].into_i8().copied()?,
            Unknown4: row.columns[35].into_i8().copied()?,
            ExHotbarEnableConfig: [
                row.columns[5].into_bool().copied()?,
                row.columns[7].into_bool().copied()?,
                row.columns[9].into_bool().copied()?,
                row.columns[11].into_bool().copied()?,
                row.columns[13].into_bool().copied()?,
                row.columns[15].into_bool().copied()?,
                row.columns[17].into_bool().copied()?,
            ],
            Unknown11: row.columns[20].into_bool().copied()?,
            Unknown12: row.columns[21].into_bool().copied()?,
            Unknown13: row.columns[23].into_bool().copied()?,
            IsPvP: row.columns[26].into_bool().copied()?,
            IsEvent: row.columns[27].into_bool().copied()?,
            PlayerCamera: row.columns[28].into_bool().copied()?,
            Unknown14: row.columns[29].into_bool().copied()?,
            Unknown15: row.columns[30].into_bool().copied()?,
            Unknown16: row.columns[38].into_bool().copied()?,
            Unknown17: row.columns[39].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TransformationSheet {
    type Item = (u32, Vec<(u16, TransformationRow)>);
    type IntoIter = StructuredSheetIterator<'a, TransformationSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TransformationSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TransformationRow {
    pub Speed: f32,
    pub Scale: f32,
    pub Action6: u32,
    pub BNpcCustomize: i32,
    pub NpcEquip: i32,
    pub BNpcName: u16,
    pub Action: [u16; 7],
    pub RemoveAction: u16,
    pub StartVFX: u16,
    pub EndVFX: u16,
    pub Action7: u16,
    pub Model: i16,
    pub Unknown0: u8,
    pub Unknown1: u8,
    pub RPParameter: u8,
    pub Unknown3: i8,
    pub Unknown4: i8,
    pub ExHotbarEnableConfig: [bool; 7],
    pub Unknown11: bool,
    pub Unknown12: bool,
    pub Unknown13: bool,
    pub IsPvP: bool,
    pub IsEvent: bool,
    pub PlayerCamera: bool,
    pub Unknown14: bool,
    pub Unknown15: bool,
    pub Unknown16: bool,
    pub Unknown17: bool,
}
