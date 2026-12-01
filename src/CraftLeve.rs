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
pub struct CraftLeveSheet {
    sheet: Sheet,
}
impl CraftLeveSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 917504u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CraftLeve")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CraftLeve", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CraftLeveRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CraftLeveRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CraftLeveSheet {
    type Row = CraftLeveRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Leve: row.columns[0].into_i32().copied()?,
            CraftLeveTalk: row.columns[1].into_i32().copied()?,
            Item: [
                row.columns[3].into_i32().copied()?,
                row.columns[5].into_i32().copied()?,
                row.columns[7].into_i32().copied()?,
                row.columns[9].into_i32().copied()?,
            ],
            ItemCount: [
                row.columns[4].into_u16().copied()?,
                row.columns[6].into_u16().copied()?,
                row.columns[8].into_u16().copied()?,
                row.columns[10].into_u16().copied()?,
            ],
            Repeats: row.columns[2].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CraftLeveSheet {
    type Item = (u32, Vec<(u16, CraftLeveRow)>);
    type IntoIter = StructuredSheetIterator<'a, CraftLeveSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CraftLeveSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CraftLeveSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Leve.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CraftLeveRow {
    pub Leve: i32,
    pub CraftLeveTalk: i32,
    pub Item: [i32; 4],
    pub ItemCount: [u16; 4],
    pub Repeats: u8,
}
