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
pub struct DisposalShopSheet {
    sheet: Sheet,
}
impl DisposalShopSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 3473408u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 19usize] = [
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DisposalShop")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DisposalShop", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DisposalShopRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DisposalShopRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DisposalShopSheet {
    type Row = DisposalShopRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ShopName: row.columns[0].into_string().cloned()?,
            Unknown0: row.columns[1].into_i32().copied()?,
            Unknown1: row.columns[9].into_u16().copied()?,
            Unknown2: row.columns[2].into_i32().copied()?,
            Unknown3: row.columns[10].into_u16().copied()?,
            Unknown4: row.columns[3].into_i32().copied()?,
            Unknown5: row.columns[11].into_u16().copied()?,
            Unknown6: row.columns[4].into_i32().copied()?,
            Unknown7: row.columns[12].into_u16().copied()?,
            Unknown8: row.columns[5].into_i32().copied()?,
            Unknown9: row.columns[13].into_u16().copied()?,
            Unknown10: row.columns[6].into_i32().copied()?,
            Unknown11: row.columns[14].into_u16().copied()?,
            Unknown12: row.columns[7].into_i32().copied()?,
            Unknown13: row.columns[15].into_u16().copied()?,
            Unknown14: row.columns[8].into_i32().copied()?,
            Unknown15: row.columns[16].into_u16().copied()?,
            Unknown16: row.columns[17].into_bool().copied()?,
            Unknown17: row.columns[18].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DisposalShopSheet {
    type Item = (u32, Vec<(u16, DisposalShopRow)>);
    type IntoIter = StructuredSheetIterator<'a, DisposalShopSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DisposalShopSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for DisposalShopSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ShopName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DisposalShopRow {
    pub ShopName: SeString,
    pub Unknown0: i32,
    pub Unknown1: u16,
    pub Unknown2: i32,
    pub Unknown3: u16,
    pub Unknown4: i32,
    pub Unknown5: u16,
    pub Unknown6: i32,
    pub Unknown7: u16,
    pub Unknown8: i32,
    pub Unknown9: u16,
    pub Unknown10: i32,
    pub Unknown11: u16,
    pub Unknown12: i32,
    pub Unknown13: u16,
    pub Unknown14: i32,
    pub Unknown15: u16,
    pub Unknown16: bool,
    pub Unknown17: bool,
}
