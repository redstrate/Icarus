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
pub struct SpearfishingNotebookSheet {
    sheet: Sheet,
}
impl SpearfishingNotebookSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::Int32,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("SpearfishingNotebook")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "SpearfishingNotebook", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SpearfishingNotebookRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<SpearfishingNotebookRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SpearfishingNotebookSheet {
    type Row = SpearfishingNotebookRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            TerritoryType: row.columns[2].into_i32().copied()?,
            Radius: row.columns[5].into_u16().copied()?,
            PlaceName: row.columns[7].into_u16().copied()?,
            GatheringPointBase: row.columns[9].into_u16().copied()?,
            Unknown0: row.columns[10].into_u16().copied()?,
            Unknown1: row.columns[11].into_u16().copied()?,
            X: row.columns[3].into_i16().copied()?,
            Y: row.columns[4].into_i16().copied()?,
            GatheringLevel: row.columns[0].into_u8().copied()?,
            Unknown2: row.columns[6].into_u8().copied()?,
            Unknown3: row.columns[8].into_u8().copied()?,
            IsShadowNode: row.columns[1].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SpearfishingNotebookSheet {
    type Item = (u32, Vec<(u16, SpearfishingNotebookRow)>);
    type IntoIter = StructuredSheetIterator<'a, SpearfishingNotebookSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SpearfishingNotebookSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for SpearfishingNotebookSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.PlaceName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SpearfishingNotebookRow {
    pub TerritoryType: i32,
    pub Radius: u16,
    pub PlaceName: u16,
    pub GatheringPointBase: u16,
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub X: i16,
    pub Y: i16,
    pub GatheringLevel: u8,
    pub Unknown2: u8,
    pub Unknown3: u8,
    pub IsShadowNode: bool,
}
