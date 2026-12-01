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
pub struct ChocoboRaceAbilitySheet {
    sheet: Sheet,
}
impl ChocoboRaceAbilitySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 5usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt32,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ChocoboRaceAbility")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ChocoboRaceAbility", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ChocoboRaceAbilityRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ChocoboRaceAbilityRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ChocoboRaceAbilitySheet {
    type Row = ChocoboRaceAbilityRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Description: row.columns[1].into_string().cloned()?,
            Icon: row.columns[2].into_u32().copied()?,
            Value: row.columns[4].into_u8().copied()?,
            ChocoboRaceAbilityType: row.columns[3].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ChocoboRaceAbilitySheet {
    type Item = (u32, Vec<(u16, ChocoboRaceAbilityRow)>);
    type IntoIter = StructuredSheetIterator<'a, ChocoboRaceAbilitySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ChocoboRaceAbilitySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ChocoboRaceAbilitySheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ChocoboRaceAbilityRow {
    pub Name: SeString,
    pub Description: SeString,
    pub Icon: u32,
    pub Value: u8,
    pub ChocoboRaceAbilityType: i8,
}
