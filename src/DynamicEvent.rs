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
pub struct DynamicEventSheet {
    sheet: Sheet,
}
impl DynamicEventSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 19usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DynamicEvent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DynamicEvent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DynamicEventRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DynamicEventRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DynamicEventSheet {
    type Row = DynamicEventRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[11].into_string().cloned()?,
            Description: row.columns[12].into_string().cloned()?,
            LGBEventObject: row.columns[5].into_u32().copied()?,
            LGBMapRange: row.columns[6].into_u32().copied()?,
            Quest: row.columns[7].into_u32().copied()?,
            Announce: row.columns[10].into_u32().copied()?,
            IconObjective0: row.columns[16].into_u32().copied()?,
            IconObjective1: row.columns[17].into_u32().copied()?,
            Unknown6: row.columns[13].into_i16().copied()?,
            Unknown7: row.columns[14].into_i16().copied()?,
            Unknown2: row.columns[15].into_i16().copied()?,
            EventType: row.columns[0].into_u8().copied()?,
            EnemyType: row.columns[1].into_u8().copied()?,
            MaxParticipants: row.columns[2].into_u8().copied()?,
            Duration: row.columns[3].into_u8().copied()?,
            Unknown5: row.columns[8].into_u8().copied()?,
            SingleBattle: row.columns[9].into_u8().copied()?,
            Unknown9: row.columns[18].into_u8().copied()?,
            Unknown8: row.columns[4].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DynamicEventSheet {
    type Item = (u32, Vec<(u16, DynamicEventRow)>);
    type IntoIter = StructuredSheetIterator<'a, DynamicEventSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DynamicEventSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for DynamicEventSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DynamicEventRow {
    pub Name: SeString,
    pub Description: SeString,
    pub LGBEventObject: u32,
    pub LGBMapRange: u32,
    pub Quest: u32,
    pub Announce: u32,
    pub IconObjective0: u32,
    pub IconObjective1: u32,
    pub Unknown6: i16,
    pub Unknown7: i16,
    pub Unknown2: i16,
    pub EventType: u8,
    pub EnemyType: u8,
    pub MaxParticipants: u8,
    ///"In minutes."
    pub Duration: u8,
    pub Unknown5: u8,
    pub SingleBattle: u8,
    pub Unknown9: u8,
    pub Unknown8: bool,
}
