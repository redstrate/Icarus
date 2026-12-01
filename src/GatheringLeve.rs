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
pub struct GatheringLeveSheet {
    sheet: Sheet,
}
impl GatheringLeveSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 131072u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 19usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GatheringLeve")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GatheringLeve", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GatheringLeveRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GatheringLeveRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GatheringLeveSheet {
    type Row = GatheringLeveRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Route: [
                row.columns[0].into_i32().copied()?,
                row.columns[1].into_i32().copied()?,
                row.columns[2].into_i32().copied()?,
                row.columns[3].into_i32().copied()?,
            ],
            RequiredItem: [
                row.columns[4].into_i32().copied()?,
                row.columns[6].into_i32().copied()?,
                row.columns[8].into_i32().copied()?,
                row.columns[10].into_i32().copied()?,
            ],
            Rule: row.columns[13].into_i32().copied()?,
            BNpcEntry: row.columns[17].into_i32().copied()?,
            Objective: [
                row.columns[15].into_u16().copied()?,
                row.columns[16].into_u16().copied()?,
            ],
            RequiredItemQuantity: [
                row.columns[5].into_u8().copied()?,
                row.columns[7].into_u8().copied()?,
                row.columns[9].into_u8().copied()?,
                row.columns[11].into_u8().copied()?,
            ],
            ItemNumber: row.columns[12].into_u8().copied()?,
            Varient: row.columns[14].into_u8().copied()?,
            UseSecondaryTool: row.columns[18].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GatheringLeveSheet {
    type Item = (u32, Vec<(u16, GatheringLeveRow)>);
    type IntoIter = StructuredSheetIterator<'a, GatheringLeveSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GatheringLeveSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GatheringLeveRow {
    pub Route: [i32; 4],
    pub RequiredItem: [i32; 4],
    pub Rule: i32,
    pub BNpcEntry: i32,
    pub Objective: [u16; 2],
    pub RequiredItemQuantity: [u8; 4],
    pub ItemNumber: u8,
    pub Varient: u8,
    pub UseSecondaryTool: bool,
}
