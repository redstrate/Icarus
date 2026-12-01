//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Clone, Debug, PartialEq)]
pub struct DefaultTalkParamsElement {
    pub ActionTimelinePose: u16,
    pub Unknown0: u16,
    pub Unknown1: u8,
    pub Unknown2: u8,
    pub Unknown3: u8,
    pub Unknown4: bool,
}
#[derive(Debug, Clone, Default)]
pub struct DefaultTalkSheet {
    sheet: Sheet,
}
impl DefaultTalkSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 589824u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 23usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DefaultTalk")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DefaultTalk", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DefaultTalkRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DefaultTalkRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DefaultTalkSheet {
    type Row = DefaultTalkRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            DefaultTalkParams: [
                DefaultTalkParamsElement {
                    ActionTimelinePose: row.columns[5].into_u16().copied()?,
                    Unknown0: row.columns[11].into_u16().copied()?,
                    Unknown1: row.columns[2].into_u8().copied()?,
                    Unknown2: row.columns[8].into_u8().copied()?,
                    Unknown3: row.columns[14].into_u8().copied()?,
                    Unknown4: row.columns[17].into_bool().copied()?,
                },
                DefaultTalkParamsElement {
                    ActionTimelinePose: row.columns[6].into_u16().copied()?,
                    Unknown0: row.columns[12].into_u16().copied()?,
                    Unknown1: row.columns[3].into_u8().copied()?,
                    Unknown2: row.columns[9].into_u8().copied()?,
                    Unknown3: row.columns[15].into_u8().copied()?,
                    Unknown4: row.columns[18].into_bool().copied()?,
                },
                DefaultTalkParamsElement {
                    ActionTimelinePose: row.columns[7].into_u16().copied()?,
                    Unknown0: row.columns[13].into_u16().copied()?,
                    Unknown1: row.columns[4].into_u8().copied()?,
                    Unknown2: row.columns[10].into_u8().copied()?,
                    Unknown3: row.columns[16].into_u8().copied()?,
                    Unknown4: row.columns[19].into_bool().copied()?,
                },
            ],
            Text: [
                row.columns[20].into_string().cloned()?,
                row.columns[21].into_string().cloned()?,
                row.columns[22].into_string().cloned()?,
            ],
            Unknown0: row.columns[0].into_u32().copied()?,
            Unknown1: row.columns[1].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DefaultTalkSheet {
    type Item = (u32, Vec<(u16, DefaultTalkRow)>);
    type IntoIter = StructuredSheetIterator<'a, DefaultTalkSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DefaultTalkSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DefaultTalkRow {
    pub DefaultTalkParams: [DefaultTalkParamsElement; 3],
    pub Text: [SeString; 3],
    pub Unknown0: u32,
    pub Unknown1: u8,
}
