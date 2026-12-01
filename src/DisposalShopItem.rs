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
pub struct DisposalShopItemSheet {
    sheet: Sheet,
}
impl DisposalShopItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 3473408u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 6usize] = [
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DisposalShopItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DisposalShopItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DisposalShopItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DisposalShopItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DisposalShopItemSheet {
    type Row = DisposalShopItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            QuantityReceived: row.columns[4].into_u32().copied()?,
            ItemDisposed: row.columns[0].into_i32().copied()?,
            ItemReceived: row.columns[2].into_i32().copied()?,
            Unknown0: row.columns[5].into_u16().copied()?,
            DisposedHq: row.columns[1].into_bool().copied()?,
            Unknown2: row.columns[3].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DisposalShopItemSheet {
    type Item = (u32, Vec<(u16, DisposalShopItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, DisposalShopItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DisposalShopItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for DisposalShopItemSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ItemDisposed.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DisposalShopItemRow {
    pub QuantityReceived: u32,
    pub ItemDisposed: i32,
    pub ItemReceived: i32,
    pub Unknown0: u16,
    pub DisposedHq: bool,
    pub Unknown2: bool,
}
