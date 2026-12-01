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
pub struct MoveTimelineSheet {
    sheet: Sheet,
}
impl MoveTimelineSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MoveTimeline")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MoveTimeline", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MoveTimelineRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MoveTimelineRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MoveTimelineSheet {
    type Row = MoveTimelineRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Idle: row.columns[0].into_u16().copied()?,
            MoveForward: row.columns[1].into_u16().copied()?,
            MoveBack: row.columns[2].into_u16().copied()?,
            MoveLeft: row.columns[3].into_u16().copied()?,
            MoveRight: row.columns[4].into_u16().copied()?,
            MoveUp: row.columns[5].into_u16().copied()?,
            MoveDown: row.columns[6].into_u16().copied()?,
            MoveTurnLeft: row.columns[7].into_u16().copied()?,
            MoveTurnRight: row.columns[8].into_u16().copied()?,
            Extra: row.columns[9].into_u16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MoveTimelineSheet {
    type Item = (u32, Vec<(u16, MoveTimelineRow)>);
    type IntoIter = StructuredSheetIterator<'a, MoveTimelineSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MoveTimelineSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for MoveTimelineSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Idle.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MoveTimelineRow {
    pub Idle: u16,
    pub MoveForward: u16,
    pub MoveBack: u16,
    pub MoveLeft: u16,
    pub MoveRight: u16,
    pub MoveUp: u16,
    pub MoveDown: u16,
    pub MoveTurnLeft: u16,
    pub MoveTurnRight: u16,
    pub Extra: u16,
}
