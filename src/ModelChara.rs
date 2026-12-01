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
pub struct ModelCharaSheet {
    sheet: Sheet,
}
impl ModelCharaSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 23usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool7,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::UInt8,
        ColumnDataType::Float32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ModelChara")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ModelChara", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ModelCharaRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ModelCharaRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ModelCharaSheet {
    type Row = ModelCharaRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Radius: row.columns[19].into_f32().copied()?,
            Unknown1: row.columns[20].into_f32().copied()?,
            Unknown15: row.columns[22].into_f32().copied()?,
            Model: row.columns[1].into_u16().copied()?,
            SEPack: row.columns[4].into_u16().copied()?,
            Type: row.columns[0].into_u8().copied()?,
            Base: row.columns[2].into_u8().copied()?,
            Variant: row.columns[3].into_u8().copied()?,
            AnimationVariant: row.columns[5].into_u8().copied()?,
            Unknown3: row.columns[8].into_u8().copied()?,
            Unknown4: row.columns[15].into_u8().copied()?,
            Unknown5: row.columns[17].into_u8().copied()?,
            Unknown14: row.columns[18].into_u8().copied()?,
            Unknown_70: row.columns[21].into_u8().copied()?,
            Unknown6: row.columns[9].into_i8().copied()?,
            Unknown7: row.columns[6].into_bool().copied()?,
            PapVariation: row.columns[7].into_bool().copied()?,
            Unknown8: row.columns[10].into_bool().copied()?,
            Unknown9: row.columns[11].into_bool().copied()?,
            Unknown10: row.columns[12].into_bool().copied()?,
            Unknown11: row.columns[13].into_bool().copied()?,
            Unknown12: row.columns[14].into_bool().copied()?,
            Unknown13: row.columns[16].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ModelCharaSheet {
    type Item = (u32, Vec<(u16, ModelCharaRow)>);
    type IntoIter = StructuredSheetIterator<'a, ModelCharaSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ModelCharaSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ModelCharaRow {
    pub Radius: f32,
    pub Unknown1: f32,
    pub Unknown15: f32,
    pub Model: u16,
    pub SEPack: u16,
    pub Type: u8,
    pub Base: u8,
    pub Variant: u8,
    pub AnimationVariant: u8,
    pub Unknown3: u8,
    pub Unknown4: u8,
    pub Unknown5: u8,
    pub Unknown14: u8,
    pub Unknown_70: u8,
    pub Unknown6: i8,
    pub Unknown7: bool,
    pub PapVariation: bool,
    pub Unknown8: bool,
    pub Unknown9: bool,
    pub Unknown10: bool,
    pub Unknown11: bool,
    pub Unknown12: bool,
    pub Unknown13: bool,
}
