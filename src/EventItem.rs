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
pub struct EventItemSheet {
    sheet: Sheet,
}
impl EventItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 2000000u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 18usize] = [
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool0,
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("EventItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "EventItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<EventItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<EventItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for EventItemSheet {
    type Row = EventItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row.columns[0].into_string().cloned()?,
            Plural: row.columns[2].into_string().cloned()?,
            Name: row.columns[9].into_string().cloned()?,
            Adjective: row.columns[1].into_i8().copied()?,
            PossessivePronoun: row.columns[3].into_i8().copied()?,
            StartsWithVowel: row.columns[4].into_i8().copied()?,
            Countability: row.columns[5].into_i8().copied()?,
            Pronoun: row.columns[6].into_i8().copied()?,
            Article: row.columns[7].into_i8().copied()?,
            Unknown1: row.columns[8].into_bool().copied()?,
            Quest: row.columns[14].into_u32().copied()?,
            Icon: row.columns[10].into_u16().copied()?,
            Action: row.columns[11].into_u16().copied()?,
            StackSize: row.columns[12].into_u8().copied()?,
            Category: row.columns[13].into_u8().copied()?,
            CastTime: row.columns[15].into_u8().copied()?,
            CastTimeline: row.columns[16].into_u8().copied()?,
            Timeline: row.columns[17].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a EventItemSheet {
    type Item = (u32, Vec<(u16, EventItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, EventItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, EventItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for EventItemSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Singular.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EventItemRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Name: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub Unknown1: bool,
    pub Quest: u32,
    pub Icon: u16,
    pub Action: u16,
    pub StackSize: u8,
    pub Category: u8,
    pub CastTime: u8,
    pub CastTimeline: u8,
    pub Timeline: u8,
}
