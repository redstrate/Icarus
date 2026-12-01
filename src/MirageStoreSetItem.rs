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
pub struct MirageStoreSetItemSheet {
    sheet: Sheet,
}
impl MirageStoreSetItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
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
        let exh = resolver.read_excel_sheet_header("MirageStoreSetItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MirageStoreSetItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MirageStoreSetItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MirageStoreSetItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MirageStoreSetItemSheet {
    type Row = MirageStoreSetItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            MainHand: row.columns[0].into_u32().copied()?,
            OffHand: row.columns[1].into_u32().copied()?,
            Head: row.columns[2].into_u32().copied()?,
            Body: row.columns[3].into_u32().copied()?,
            Hands: row.columns[4].into_u32().copied()?,
            Legs: row.columns[5].into_u32().copied()?,
            Feet: row.columns[6].into_u32().copied()?,
            Earrings: row.columns[7].into_u32().copied()?,
            Necklace: row.columns[8].into_u32().copied()?,
            Bracelets: row.columns[9].into_u32().copied()?,
            Ring: row.columns[10].into_u32().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MirageStoreSetItemSheet {
    type Item = (u32, Vec<(u16, MirageStoreSetItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, MirageStoreSetItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MirageStoreSetItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MirageStoreSetItemRow {
    pub MainHand: u32,
    pub OffHand: u32,
    pub Head: u32,
    pub Body: u32,
    pub Hands: u32,
    pub Legs: u32,
    pub Feet: u32,
    pub Earrings: u32,
    pub Necklace: u32,
    pub Bracelets: u32,
    pub Ring: u32,
}
