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
pub struct ContentTourismConstructSheet {
    sheet: Sheet,
}
impl ContentTourismConstructSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ContentTourismConstruct")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "ContentTourismConstruct", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ContentTourismConstructRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<ContentTourismConstructRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ContentTourismConstructSheet {
    type Row = ContentTourismConstructRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[1].into_u32().copied()?,
            Unknown1: row.columns[2].into_u32().copied()?,
            Unknown2: row.columns[3].into_u32().copied()?,
            Unknown3: row.columns[4].into_u32().copied()?,
            Unknown4: row.columns[5].into_u32().copied()?,
            Unknown5: row.columns[6].into_u32().copied()?,
            Unknown6: row.columns[7].into_u32().copied()?,
            Unknown7: row.columns[8].into_u32().copied()?,
            Unknown8: row.columns[9].into_u32().copied()?,
            Unknown9: row.columns[10].into_u32().copied()?,
            Unknown10: row.columns[11].into_u32().copied()?,
            Unknown11: row.columns[12].into_u32().copied()?,
            Unknown12: row.columns[13].into_u32().copied()?,
            Unknown13: row.columns[0].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ContentTourismConstructSheet {
    type Item = (u32, Vec<(u16, ContentTourismConstructRow)>);
    type IntoIter = StructuredSheetIterator<'a, ContentTourismConstructSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ContentTourismConstructSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ContentTourismConstructRow {
    pub Unknown0: u32,
    pub Unknown1: u32,
    pub Unknown2: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub Unknown5: u32,
    pub Unknown6: u32,
    pub Unknown7: u32,
    pub Unknown8: u32,
    pub Unknown9: u32,
    pub Unknown10: u32,
    pub Unknown11: u32,
    pub Unknown12: u32,
    pub Unknown13: u8,
}
