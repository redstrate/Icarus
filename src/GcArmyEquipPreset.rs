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
pub struct GcArmyEquipPresetSheet {
    sheet: Sheet,
}
impl GcArmyEquipPresetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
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
        let exh = resolver.read_excel_sheet_header("GcArmyEquipPreset")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GcArmyEquipPreset", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GcArmyEquipPresetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GcArmyEquipPresetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GcArmyEquipPresetSheet {
    type Row = GcArmyEquipPresetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            MainHand: row.columns[0].into_i32().copied()?,
            OffHand: row.columns[1].into_i32().copied()?,
            Head: row.columns[2].into_i32().copied()?,
            Body: row.columns[3].into_i32().copied()?,
            Gloves: row.columns[4].into_i32().copied()?,
            Legs: row.columns[5].into_i32().copied()?,
            Feet: row.columns[6].into_i32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GcArmyEquipPresetSheet {
    type Item = (u32, Vec<(u16, GcArmyEquipPresetRow)>);
    type IntoIter = StructuredSheetIterator<'a, GcArmyEquipPresetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GcArmyEquipPresetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GcArmyEquipPresetRow {
    pub MainHand: i32,
    pub OffHand: i32,
    pub Head: i32,
    pub Body: i32,
    pub Gloves: i32,
    pub Legs: i32,
    pub Feet: i32,
}
