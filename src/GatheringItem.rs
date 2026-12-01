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
pub struct GatheringItemSheet {
    sheet: Sheet,
}
impl GatheringItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GatheringItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GatheringItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GatheringItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GatheringItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GatheringItemSheet {
    type Row = GatheringItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            RequiredQuest: row.columns[5].into_u32().copied()?,
            SublimeVariant: row.columns[7].into_u32().copied()?,
            Item: row.columns[0].into_i32().copied()?,
            GatheringItemLevel: row.columns[1].into_u16().copied()?,
            PerceptionReq: row.columns[4].into_u16().copied()?,
            Unknown2: row.columns[9].into_u16().copied()?,
            Unknown3: row.columns[8].into_u8().copied()?,
            Unknown4: row.columns[2].into_bool().copied()?,
            Unknown5: row.columns[3].into_bool().copied()?,
            IsHidden: row.columns[6].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GatheringItemSheet {
    type Item = (u32, Vec<(u16, GatheringItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, GatheringItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GatheringItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GatheringItemSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Item.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GatheringItemRow {
    pub RequiredQuest: u32,
    pub SublimeVariant: u32,
    pub Item: i32,
    pub GatheringItemLevel: u16,
    pub PerceptionReq: u16,
    pub Unknown2: u16,
    pub Unknown3: u8,
    pub Unknown4: bool,
    pub Unknown5: bool,
    pub IsHidden: bool,
}
