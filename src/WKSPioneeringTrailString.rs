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
pub struct WKSPioneeringTrailStringSheet {
    sheet: Sheet,
}
impl WKSPioneeringTrailStringSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 3usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("WKSPioneeringTrailString")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "WKSPioneeringTrailString", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WKSPioneeringTrailStringRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<WKSPioneeringTrailStringRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WKSPioneeringTrailStringSheet {
    type Row = WKSPioneeringTrailStringRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            DevelopmentLogText: row.columns[0].into_string().cloned()?,
            DevelopmentLogName: row.columns[1].into_string().cloned()?,
            DevelopmentLogDescription: row.columns[2].into_string().cloned()?,
        })
    }
}
impl<'a> IntoIterator for &'a WKSPioneeringTrailStringSheet {
    type Item = (u32, Vec<(u16, WKSPioneeringTrailStringRow)>);
    type IntoIter = StructuredSheetIterator<'a, WKSPioneeringTrailStringSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WKSPioneeringTrailStringSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for WKSPioneeringTrailStringSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.DevelopmentLogName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WKSPioneeringTrailStringRow {
    pub DevelopmentLogText: SeString,
    pub DevelopmentLogName: SeString,
    pub DevelopmentLogDescription: SeString,
}
