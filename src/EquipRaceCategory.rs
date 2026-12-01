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
pub struct EquipRaceCategorySheet {
    sheet: Sheet,
}
impl EquipRaceCategorySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("EquipRaceCategory")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "EquipRaceCategory", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<EquipRaceCategoryRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<EquipRaceCategoryRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for EquipRaceCategorySheet {
    type Row = EquipRaceCategoryRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Hyur: row.columns[0].into_bool().copied()?,
            Elezen: row.columns[1].into_bool().copied()?,
            Lalafell: row.columns[2].into_bool().copied()?,
            Miqote: row.columns[3].into_bool().copied()?,
            Roegadyn: row.columns[4].into_bool().copied()?,
            AuRa: row.columns[5].into_bool().copied()?,
            Hrothgar: row.columns[6].into_bool().copied()?,
            Viera: row.columns[7].into_bool().copied()?,
            Male: row.columns[8].into_bool().copied()?,
            Female: row.columns[9].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a EquipRaceCategorySheet {
    type Item = (u32, Vec<(u16, EquipRaceCategoryRow)>);
    type IntoIter = StructuredSheetIterator<'a, EquipRaceCategorySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, EquipRaceCategorySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EquipRaceCategoryRow {
    pub Hyur: bool,
    pub Elezen: bool,
    pub Lalafell: bool,
    pub Miqote: bool,
    pub Roegadyn: bool,
    pub AuRa: bool,
    pub Hrothgar: bool,
    pub Viera: bool,
    pub Male: bool,
    pub Female: bool,
}
