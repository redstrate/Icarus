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
pub struct LeveSheet {
    sheet: Sheet,
}
impl LeveSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 31usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::Float32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Leve")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Leve", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<LeveRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<LeveRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for LeveSheet {
    type Row = LeveRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Description: row.columns[1].into_string().cloned()?,
            ExpFactor: row.columns[20].into_f32().copied()?,
            ExpReward: row.columns[21].into_u32().copied()?,
            GilReward: row.columns[22].into_u32().copied()?,
            LeveRewardItem: row.columns[23].into_u16().copied()?,
            JournalGenre: row.columns[14].into_u32().copied()?,
            LevelLevemete: row.columns[26].into_u32().copied()?,
            LevelStart: row.columns[29].into_u32().copied()?,
            LeveClient: row.columns[2].into_i32().copied()?,
            LeveAssignmentType: row.columns[4].into_i32().copied()?,
            Town: row.columns[5].into_i32().copied()?,
            PlaceNameStart: row.columns[9].into_i32().copied()?,
            PlaceNameIssued: row.columns[10].into_i32().copied()?,
            PlaceNameStartZone: row.columns[15].into_i32().copied()?,
            IconCityState: row.columns[16].into_i32().copied()?,
            DataId: row.columns[17].into_i32().copied()?,
            IconIssuer: row.columns[27].into_i32().copied()?,
            ClassJobLevel: row.columns[6].into_u16().copied()?,
            FishingSpot: row.columns[11].into_u16().copied()?,
            BGM: row.columns[30].into_u16().copied()?,
            Unknown1: row.columns[3].into_u8().copied()?,
            TimeLimit: row.columns[7].into_u8().copied()?,
            AllowanceCost: row.columns[8].into_u8().copied()?,
            SpearfishingNotebook: row.columns[12].into_u8().copied()?,
            ClassJobCategory: row.columns[13].into_u8().copied()?,
            MaxDifficulty: row.columns[19].into_u8().copied()?,
            LeveVfx: row.columns[24].into_u8().copied()?,
            LeveVfxFrame: row.columns[25].into_u8().copied()?,
            CanCancel: row.columns[18].into_bool().copied()?,
            LockedLeve: row.columns[28].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a LeveSheet {
    type Item = (u32, Vec<(u16, LeveRow)>);
    type IntoIter = StructuredSheetIterator<'a, LeveSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, LeveSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for LeveSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LeveRow {
    pub Name: SeString,
    pub Description: SeString,
    pub ExpFactor: f32,
    pub ExpReward: u32,
    pub GilReward: u32,
    pub LeveRewardItem: u16,
    pub JournalGenre: u32,
    pub LevelLevemete: u32,
    pub LevelStart: u32,
    pub LeveClient: i32,
    pub LeveAssignmentType: i32,
    pub Town: i32,
    pub PlaceNameStart: i32,
    pub PlaceNameIssued: i32,
    pub PlaceNameStartZone: i32,
    pub IconCityState: i32,
    pub DataId: i32,
    pub IconIssuer: i32,
    pub ClassJobLevel: u16,
    pub FishingSpot: u16,
    pub BGM: u16,
    pub Unknown1: u8,
    pub TimeLimit: u8,
    pub AllowanceCost: u8,
    pub SpearfishingNotebook: u8,
    pub ClassJobCategory: u8,
    pub MaxDifficulty: u8,
    pub LeveVfx: u8,
    pub LeveVfxFrame: u8,
    pub CanCancel: bool,
    pub LockedLeve: bool,
}
