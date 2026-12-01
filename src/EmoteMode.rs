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
pub struct EmoteModeSheet {
    sheet: Sheet,
}
impl EmoteModeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 8usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool4,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("EmoteMode")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "EmoteMode", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<EmoteModeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<EmoteModeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for EmoteModeSheet {
    type Row = EmoteModeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            StartEmote: row.columns[0].into_u16().copied()?,
            EndEmote: row.columns[1].into_u16().copied()?,
            ConditionMode: row.columns[6].into_u8().copied()?,
            Move: row.columns[2].into_bool().copied()?,
            Camera: row.columns[3].into_bool().copied()?,
            EndOnRotate: row.columns[4].into_bool().copied()?,
            EndOnEmote: row.columns[5].into_bool().copied()?,
            Unknown0: row.columns[7].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a EmoteModeSheet {
    type Item = (u32, Vec<(u16, EmoteModeRow)>);
    type IntoIter = StructuredSheetIterator<'a, EmoteModeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, EmoteModeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for EmoteModeSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.StartEmote.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EmoteModeRow {
    pub StartEmote: u16,
    pub EndEmote: u16,
    pub ConditionMode: u8,
    pub Move: bool,
    pub Camera: bool,
    pub EndOnRotate: bool,
    pub EndOnEmote: bool,
    pub Unknown0: bool,
}
