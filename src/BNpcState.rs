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
pub struct BNpcStateSheet {
    sheet: Sheet,
}
impl BNpcStateSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::Bool,
        ColumnDataType::Float32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BNpcState")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BNpcState", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BNpcStateRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BNpcStateRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BNpcStateSheet {
    type Row = BNpcStateRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Scale: row.columns[11].into_f32().copied()?,
            LoopTimeline: row.columns[13].into_i32().copied()?,
            Idle: row.columns[4].into_u16().copied()?,
            Slot: row.columns[0].into_u8().copied()?,
            ModelState: row.columns[3].into_u8().copied()?,
            Attribute0: row.columns[5].into_u8().copied()?,
            Attribute1: row.columns[7].into_u8().copied()?,
            Attribute2: row.columns[9].into_u8().copied()?,
            ModelScale: row.columns[12].into_u8().copied()?,
            AnimationStates: [
                row.columns[1].into_i8().copied()?,
                row.columns[2].into_i8().copied()?,
            ],
            AttributeFlag0: row.columns[6].into_bool().copied()?,
            AttributeFlag1: row.columns[8].into_bool().copied()?,
            AttributeFlag2: row.columns[10].into_bool().copied()?,
            Unknown3: row.columns[14].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BNpcStateSheet {
    type Item = (u32, Vec<(u16, BNpcStateRow)>);
    type IntoIter = StructuredSheetIterator<'a, BNpcStateSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BNpcStateSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BNpcStateRow {
    pub Scale: f32,
    pub LoopTimeline: i32,
    pub Idle: u16,
    pub Slot: u8,
    pub ModelState: u8,
    pub Attribute0: u8,
    pub Attribute1: u8,
    pub Attribute2: u8,
    pub ModelScale: u8,
    pub AnimationStates: [i8; 2],
    pub AttributeFlag0: bool,
    pub AttributeFlag1: bool,
    pub AttributeFlag2: bool,
    pub Unknown3: bool,
}
