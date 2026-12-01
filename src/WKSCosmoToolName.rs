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
pub struct WKSCosmoToolNameSheet {
    sheet: Sheet,
}
impl WKSCosmoToolNameSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("WKSCosmoToolName")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WKSCosmoToolName", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WKSCosmoToolNameRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WKSCosmoToolNameRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WKSCosmoToolNameSheet {
    type Row = WKSCosmoToolNameRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Unknown1: row.columns[2].into_string().cloned()?,
            Unknown2: row.columns[1].into_i8().copied()?,
            Unknown3: row.columns[3].into_i8().copied()?,
            Unknown4: row.columns[4].into_i8().copied()?,
            Unknown5: row.columns[5].into_i8().copied()?,
            Unknown6: row.columns[6].into_i8().copied()?,
            Unknown7: row.columns[7].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a WKSCosmoToolNameSheet {
    type Item = (u32, Vec<(u16, WKSCosmoToolNameRow)>);
    type IntoIter = StructuredSheetIterator<'a, WKSCosmoToolNameSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WKSCosmoToolNameSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for WKSCosmoToolNameSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WKSCosmoToolNameRow {
    pub Name: SeString,
    pub Unknown1: SeString,
    pub Unknown2: i8,
    pub Unknown3: i8,
    pub Unknown4: i8,
    pub Unknown5: i8,
    pub Unknown6: i8,
    pub Unknown7: i8,
}
