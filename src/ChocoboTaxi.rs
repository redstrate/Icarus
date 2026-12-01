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
pub struct ChocoboTaxiSheet {
    sheet: Sheet,
}
impl ChocoboTaxiSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 5usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ChocoboTaxi")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ChocoboTaxi", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ChocoboTaxiRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ChocoboTaxiRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ChocoboTaxiSheet {
    type Row = ChocoboTaxiRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Location: row.columns[0].into_u32().copied()?,
            Fare: row.columns[2].into_u16().copied()?,
            Unknown0: row.columns[3].into_u16().copied()?,
            TimeRequired: row.columns[1].into_u8().copied()?,
            Unknown1: row.columns[4].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ChocoboTaxiSheet {
    type Item = (u32, Vec<(u16, ChocoboTaxiRow)>);
    type IntoIter = StructuredSheetIterator<'a, ChocoboTaxiSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ChocoboTaxiSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ChocoboTaxiSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Location.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ChocoboTaxiRow {
    pub Location: u32,
    pub Fare: u16,
    pub Unknown0: u16,
    ///"In minutes."
    pub TimeRequired: u8,
    pub Unknown1: bool,
}
