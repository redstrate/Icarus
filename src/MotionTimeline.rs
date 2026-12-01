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
pub struct MotionTimelineSheet {
    sheet: Sheet,
}
impl MotionTimelineSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool3,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MotionTimeline")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MotionTimeline", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MotionTimelineRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MotionTimelineRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MotionTimelineSheet {
    type Row = MotionTimelineRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Filename: row.columns[0].into_string().cloned()?,
            BlendGroup: row.columns[1].into_u8().copied()?,
            Unknown_70_1: row.columns[5].into_u8().copied()?,
            Unknown_70_2: row.columns[6].into_u8().copied()?,
            IsLoop: row.columns[2].into_bool().copied()?,
            IsBlinkEnable: row.columns[3].into_bool().copied()?,
            IsLipEnable: row.columns[4].into_bool().copied()?,
            Unknown0: row.columns[7].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MotionTimelineSheet {
    type Item = (u32, Vec<(u16, MotionTimelineRow)>);
    type IntoIter = StructuredSheetIterator<'a, MotionTimelineSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MotionTimelineSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MotionTimelineRow {
    pub Filename: SeString,
    pub BlendGroup: u8,
    pub Unknown_70_1: u8,
    pub Unknown_70_2: u8,
    pub IsLoop: bool,
    pub IsBlinkEnable: bool,
    pub IsLipEnable: bool,
    pub Unknown0: bool,
}
