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
pub struct ArrayEventHandlerSheet {
    sheet: Sheet,
}
impl ArrayEventHandlerSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 851968u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 16usize] = [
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ArrayEventHandler")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ArrayEventHandler", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ArrayEventHandlerRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ArrayEventHandlerRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ArrayEventHandlerSheet {
    type Row = ArrayEventHandlerRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Data: [
                row.columns[0].into_u32().copied()?,
                row.columns[1].into_u32().copied()?,
                row.columns[2].into_u32().copied()?,
                row.columns[3].into_u32().copied()?,
                row.columns[4].into_u32().copied()?,
                row.columns[5].into_u32().copied()?,
                row.columns[6].into_u32().copied()?,
                row.columns[7].into_u32().copied()?,
                row.columns[8].into_u32().copied()?,
                row.columns[9].into_u32().copied()?,
                row.columns[10].into_u32().copied()?,
                row.columns[11].into_u32().copied()?,
                row.columns[12].into_u32().copied()?,
                row.columns[13].into_u32().copied()?,
                row.columns[14].into_u32().copied()?,
                row.columns[15].into_u32().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a ArrayEventHandlerSheet {
    type Item = (u32, Vec<(u16, ArrayEventHandlerRow)>);
    type IntoIter = StructuredSheetIterator<'a, ArrayEventHandlerSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ArrayEventHandlerSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ArrayEventHandlerRow {
    pub Data: [u32; 16],
}
