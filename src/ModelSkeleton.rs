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
pub struct ModelSkeletonSheet {
    sheet: Sheet,
}
impl ModelSkeletonSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 17usize] = [
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Float32,
        ColumnDataType::Float32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ModelSkeleton")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ModelSkeleton", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ModelSkeletonRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ModelSkeletonRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ModelSkeletonSheet {
    type Row = ModelSkeletonRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Radius: row.columns[0].into_f32().copied()?,
            Height: row.columns[1].into_f32().copied()?,
            VFXScale: row.columns[2].into_f32().copied()?,
            FloatHeight: row.columns[11].into_f32().copied()?,
            FloatDown: row.columns[12].into_f32().copied()?,
            Unknown0: row.columns[3].into_u16().copied()?,
            Unknown1: row.columns[4].into_u16().copied()?,
            Unknown2: row.columns[5].into_u16().copied()?,
            Unknown3: row.columns[6].into_u16().copied()?,
            Unknown4: row.columns[7].into_u16().copied()?,
            Unknown5: row.columns[8].into_u16().copied()?,
            Unknown6: row.columns[9].into_u16().copied()?,
            Unknown7: row.columns[10].into_u16().copied()?,
            FloatUp: row.columns[13].into_u16().copied()?,
            Unknown8: row.columns[14].into_u8().copied()?,
            LoopFlySE: row.columns[16].into_u8().copied()?,
            MotionBlendType: row.columns[15].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ModelSkeletonSheet {
    type Item = (u32, Vec<(u16, ModelSkeletonRow)>);
    type IntoIter = StructuredSheetIterator<'a, ModelSkeletonSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ModelSkeletonSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ModelSkeletonRow {
    pub Radius: f32,
    pub Height: f32,
    pub VFXScale: f32,
    pub FloatHeight: f32,
    pub FloatDown: f32,
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub Unknown2: u16,
    pub Unknown3: u16,
    pub Unknown4: u16,
    pub Unknown5: u16,
    pub Unknown6: u16,
    pub Unknown7: u16,
    pub FloatUp: u16,
    pub Unknown8: u8,
    pub LoopFlySE: u8,
    pub MotionBlendType: bool,
}
