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
pub struct TerritoryTypeSheet {
    sheet: Sheet,
}
impl TerritoryTypeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 1u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 46usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("TerritoryType")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "TerritoryType", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TerritoryTypeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<TerritoryTypeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TerritoryTypeSheet {
    type Row = TerritoryTypeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Bg: row.columns[1].into_string().cloned()?,
            ArrayEventHandler: row.columns[22].into_u32().copied()?,
            PlaceNameRegionIcon: row.columns[20].into_i32().copied()?,
            PlaceNameIcon: row.columns[21].into_i32().copied()?,
            Aetheryte: row.columns[24].into_i32().copied()?,
            FixedTime: row.columns[25].into_i32().copied()?,
            PlaceNameRegion: row.columns[3].into_u16().copied()?,
            PlaceNameZone: row.columns[4].into_u16().copied()?,
            PlaceName: row.columns[5].into_u16().copied()?,
            Map: row.columns[6].into_u16().copied()?,
            ContentFinderCondition: row.columns[10].into_u16().copied()?,
            BGM: row.columns[19].into_u16().copied()?,
            QuestBattle: row.columns[23].into_u16().copied()?,
            Resident: row.columns[26].into_u16().copied()?,
            NotoriousMonsterTerritory: row.columns[43].into_u16().copied()?,
            BattalionMode: row.columns[2].into_u8().copied()?,
            LoadingImage: row.columns[7].into_u8().copied()?,
            ExclusiveType: row.columns[8].into_u8().copied()?,
            TerritoryIntendedUse: row.columns[9].into_u8().copied()?,
            WeatherRate: row.columns[12].into_u8().copied()?,
            Unknown1: row.columns[14].into_u8().copied()?,
            ExVersion: row.columns[29].into_u8().copied()?,
            Unknown2: row.columns[30].into_u8().copied()?,
            ZoneSharedGroup: row.columns[31].into_u8().copied()?,
            AetherCurrentCompFlgSet: row.columns[32].into_u8().copied()?,
            MountSpeed: row.columns[33].into_u8().copied()?,
            IndividualWeather: row.columns[36].into_u8().copied()?,
            AchievementIndex: row.columns[27].into_i8().copied()?,
            Unknown6: row.columns[11].into_bool().copied()?,
            Unknown7: row.columns[13].into_bool().copied()?,
            PCSearch: row.columns[15].into_bool().copied()?,
            Stealth: row.columns[16].into_bool().copied()?,
            Mount: row.columns[17].into_bool().copied()?,
            Unknown8: row.columns[18].into_bool().copied()?,
            IsPvpZone: row.columns[28].into_bool().copied()?,
            Unknown9: row.columns[34].into_bool().copied()?,
            IsInUse: row.columns[35].into_bool().copied()?,
            Unknown11: row.columns[37].into_bool().copied()?,
            Unknown12: row.columns[38].into_bool().copied()?,
            Unknown13: row.columns[39].into_bool().copied()?,
            Unknown14: row.columns[40].into_bool().copied()?,
            Unknown15: row.columns[41].into_bool().copied()?,
            Unknown16: row.columns[42].into_bool().copied()?,
            Unknown17: row.columns[44].into_bool().copied()?,
            Unknown18: row.columns[45].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TerritoryTypeSheet {
    type Item = (u32, Vec<(u16, TerritoryTypeRow)>);
    type IntoIter = StructuredSheetIterator<'a, TerritoryTypeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TerritoryTypeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for TerritoryTypeSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TerritoryTypeRow {
    pub Name: SeString,
    pub Bg: SeString,
    pub ArrayEventHandler: u32,
    pub PlaceNameRegionIcon: i32,
    pub PlaceNameIcon: i32,
    pub Aetheryte: i32,
    pub FixedTime: i32,
    pub PlaceNameRegion: u16,
    pub PlaceNameZone: u16,
    pub PlaceName: u16,
    pub Map: u16,
    pub ContentFinderCondition: u16,
    pub BGM: u16,
    pub QuestBattle: u16,
    pub Resident: u16,
    pub NotoriousMonsterTerritory: u16,
    pub BattalionMode: u8,
    pub LoadingImage: u8,
    pub ExclusiveType: u8,
    pub TerritoryIntendedUse: u8,
    pub WeatherRate: u8,
    pub Unknown1: u8,
    pub ExVersion: u8,
    pub Unknown2: u8,
    pub ZoneSharedGroup: u8,
    pub AetherCurrentCompFlgSet: u8,
    pub MountSpeed: u8,
    pub IndividualWeather: u8,
    pub AchievementIndex: i8,
    pub Unknown6: bool,
    pub Unknown7: bool,
    pub PCSearch: bool,
    pub Stealth: bool,
    pub Mount: bool,
    pub Unknown8: bool,
    pub IsPvpZone: bool,
    pub Unknown9: bool,
    pub IsInUse: bool,
    pub Unknown11: bool,
    pub Unknown12: bool,
    pub Unknown13: bool,
    pub Unknown14: bool,
    pub Unknown15: bool,
    pub Unknown16: bool,
    pub Unknown17: bool,
    pub Unknown18: bool,
}
