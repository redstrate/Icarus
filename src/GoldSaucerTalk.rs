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
pub struct GoldSaucerTalkSheet {
    sheet: Sheet,
}
impl GoldSaucerTalkSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 28usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool1,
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
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GoldSaucerTalk")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GoldSaucerTalk", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GoldSaucerTalkRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GoldSaucerTalkRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GoldSaucerTalkSheet {
    type Row = GoldSaucerTalkRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Message: row.columns[17].into_string().cloned()?,
            ChoicesText: [
                row.columns[18].into_string().cloned()?,
                row.columns[19].into_string().cloned()?,
                row.columns[20].into_string().cloned()?,
                row.columns[21].into_string().cloned()?,
                row.columns[22].into_string().cloned()?,
                row.columns[23].into_string().cloned()?,
                row.columns[24].into_string().cloned()?,
                row.columns[25].into_string().cloned()?,
                row.columns[26].into_string().cloned()?,
                row.columns[27].into_string().cloned()?,
            ],
            NextTalk: row.columns[3].into_u16().copied()?,
            ActionTimeline: row.columns[5].into_u16().copied()?,
            ChoicesTalk: [
                row.columns[7].into_u16().copied()?,
                row.columns[8].into_u16().copied()?,
                row.columns[9].into_u16().copied()?,
                row.columns[10].into_u16().copied()?,
                row.columns[11].into_u16().copied()?,
                row.columns[12].into_u16().copied()?,
                row.columns[13].into_u16().copied()?,
                row.columns[14].into_u16().copied()?,
                row.columns[15].into_u16().copied()?,
                row.columns[16].into_u16().copied()?,
            ],
            Unknown23: row.columns[0].into_u8().copied()?,
            Unknown24: row.columns[1].into_u8().copied()?,
            Unknown25: row.columns[4].into_u8().copied()?,
            Unknown26: row.columns[2].into_bool().copied()?,
            Unknown27: row.columns[6].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GoldSaucerTalkSheet {
    type Item = (u32, Vec<(u16, GoldSaucerTalkRow)>);
    type IntoIter = StructuredSheetIterator<'a, GoldSaucerTalkSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GoldSaucerTalkSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GoldSaucerTalkSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Message.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GoldSaucerTalkRow {
    pub Message: SeString,
    pub ChoicesText: [SeString; 10],
    ///"The next GoldSaucerTalk message."
    pub NextTalk: u16,
    pub ActionTimeline: u16,
    ///"The next GoldSaucerTalk for the ChoicesText of the same index."
    pub ChoicesTalk: [u16; 10],
    pub Unknown23: u8,
    pub Unknown24: u8,
    pub Unknown25: u8,
    pub Unknown26: bool,
    pub Unknown27: bool,
}
