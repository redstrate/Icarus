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
pub struct GatheringLeveRouteSheet {
    sheet: Sheet,
}
impl GatheringLeveRouteSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 24usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GatheringLeveRoute")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GatheringLeveRoute", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GatheringLeveRouteRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GatheringLeveRouteRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GatheringLeveRouteSheet {
    type Row = GatheringLeveRouteRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            GatheringPoint: [
                row.columns[0].into_i32().copied()?,
                row.columns[2].into_i32().copied()?,
                row.columns[4].into_i32().copied()?,
                row.columns[6].into_i32().copied()?,
                row.columns[8].into_i32().copied()?,
                row.columns[10].into_i32().copied()?,
                row.columns[12].into_i32().copied()?,
                row.columns[14].into_i32().copied()?,
                row.columns[16].into_i32().copied()?,
                row.columns[18].into_i32().copied()?,
                row.columns[20].into_i32().copied()?,
                row.columns[22].into_i32().copied()?,
            ],
            PopRange: [
                row.columns[1].into_i32().copied()?,
                row.columns[3].into_i32().copied()?,
                row.columns[5].into_i32().copied()?,
                row.columns[7].into_i32().copied()?,
                row.columns[9].into_i32().copied()?,
                row.columns[11].into_i32().copied()?,
                row.columns[13].into_i32().copied()?,
                row.columns[15].into_i32().copied()?,
                row.columns[17].into_i32().copied()?,
                row.columns[19].into_i32().copied()?,
                row.columns[21].into_i32().copied()?,
                row.columns[23].into_i32().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a GatheringLeveRouteSheet {
    type Item = (u32, Vec<(u16, GatheringLeveRouteRow)>);
    type IntoIter = StructuredSheetIterator<'a, GatheringLeveRouteSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GatheringLeveRouteSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GatheringLeveRouteRow {
    pub GatheringPoint: [i32; 12],
    pub PopRange: [i32; 12],
}
