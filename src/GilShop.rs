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
pub struct GilShopSheet {
    sheet: Sheet,
}
impl GilShopSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 262144u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GilShop")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GilShop", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GilShopRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GilShopRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GilShopSheet {
    type Row = GilShopRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Icon: row.columns[1].into_u32().copied()?,
            Quest: row.columns[2].into_u32().copied()?,
            AcceptTalk: row.columns[3].into_i32().copied()?,
            FailTalk: row.columns[4].into_i32().copied()?,
            FestivalId: row.columns[6].into_u16().copied()?,
            FestivalPhase: row.columns[7].into_u16().copied()?,
            Unknown2: row.columns[5].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GilShopSheet {
    type Item = (u32, Vec<(u16, GilShopRow)>);
    type IntoIter = StructuredSheetIterator<'a, GilShopSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GilShopSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GilShopSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GilShopRow {
    pub Name: SeString,
    pub Icon: u32,
    pub Quest: u32,
    pub AcceptTalk: i32,
    pub FailTalk: i32,
    pub FestivalId: u16,
    pub FestivalPhase: u16,
    pub Unknown2: bool,
}
