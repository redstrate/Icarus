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
pub struct FittingShopItemSetSheet {
    sheet: Sheet,
}
impl FittingShopItemSetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 1000000u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("FittingShopItemSet")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "FittingShopItemSet", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<FittingShopItemSetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<FittingShopItemSetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for FittingShopItemSetSheet {
    type Row = FittingShopItemSetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Item: [
                row.columns[0].into_i32().copied()?,
                row.columns[1].into_i32().copied()?,
                row.columns[2].into_i32().copied()?,
                row.columns[3].into_i32().copied()?,
                row.columns[4].into_i32().copied()?,
                row.columns[5].into_i32().copied()?,
            ],
            Name: row.columns[6].into_string().cloned()?,
        })
    }
}
impl<'a> IntoIterator for &'a FittingShopItemSetSheet {
    type Item = (u32, Vec<(u16, FittingShopItemSetRow)>);
    type IntoIter = StructuredSheetIterator<'a, FittingShopItemSetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, FittingShopItemSetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for FittingShopItemSetSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FittingShopItemSetRow {
    pub Item: [i32; 6],
    pub Name: SeString,
}
