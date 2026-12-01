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
pub struct TerritoryIntendedUseSheet {
    sheet: Sheet,
}
impl TerritoryIntendedUseSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 43usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("TerritoryIntendedUse")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "TerritoryIntendedUse", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TerritoryIntendedUseRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<TerritoryIntendedUseRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TerritoryIntendedUseSheet {
    type Row = TerritoryIntendedUseRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[19].into_u16().copied()?,
            GayaSoundId: row.columns[20].into_u8().copied()?,
            ChatRule: row.columns[33].into_u8().copied()?,
            Unknown3: row.columns[36].into_u8().copied()?,
            EnableCrafting: row.columns[0].into_bool().copied()?,
            EnableGathering: row.columns[1].into_bool().copied()?,
            EnableRepairs: row.columns[2].into_bool().copied()?,
            EnableClassJobChange: row.columns[3].into_bool().copied()?,
            EnableClassJobChangeCombatJobCheck: row.columns[4].into_bool().copied()?,
            EnableJobChangeToLimitedJob: row.columns[5].into_bool().copied()?,
            EnableCompanion: row.columns[6].into_bool().copied()?,
            EnablePets: row.columns[7].into_bool().copied()?,
            EnableRidePillion: row.columns[8].into_bool().copied()?,
            DisableLogoutTimer: row.columns[9].into_bool().copied()?,
            EnableTeleport: row.columns[10].into_bool().copied()?,
            EnableReturn: row.columns[11].into_bool().copied()?,
            EnableMinions: row.columns[12].into_bool().copied()?,
            EnableOrnaments: row.columns[13].into_bool().copied()?,
            EnableRevive: row.columns[14].into_bool().copied()?,
            EnableRecommendedDuties: row.columns[15].into_bool().copied()?,
            Unknown20: row.columns[16].into_bool().copied()?,
            DisableMapDiscovery: row.columns[17].into_bool().copied()?,
            DisableFieldMarkers: row.columns[18].into_bool().copied()?,
            Unknown23: row.columns[21].into_bool().copied()?,
            EnableActions: row.columns[22].into_bool().copied()?,
            EnableConsumableItems: row.columns[23].into_bool().copied()?,
            Unknown26: row.columns[24].into_bool().copied()?,
            EnableTripleTriadMatches: row.columns[25].into_bool().copied()?,
            EnableTripleTriadMatchesAnywhere: row.columns[26].into_bool().copied()?,
            Unknown29: row.columns[27].into_bool().copied()?,
            Unknown30: row.columns[28].into_bool().copied()?,
            EnableIdleCamLineOfSightCheck: row.columns[29].into_bool().copied()?,
            CanPauseTimeWeather: row.columns[30].into_bool().copied()?,
            Unknown33: row.columns[31].into_bool().copied()?,
            EnablePvPQuickChat: row.columns[32].into_bool().copied()?,
            Unknown35: row.columns[34].into_bool().copied()?,
            EnablePerform: row.columns[35].into_bool().copied()?,
            CanApplyGlamourPlatesAnywhere: row.columns[37].into_bool().copied()?,
            Unknown38: row.columns[38].into_bool().copied()?,
            EnableFieldMarkerPresets: row.columns[39].into_bool().copied()?,
            IgnoreCombatFlagForMarkers: row.columns[40].into_bool().copied()?,
            Unknown41: row.columns[41].into_bool().copied()?,
            Unknown42: row.columns[42].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TerritoryIntendedUseSheet {
    type Item = (u32, Vec<(u16, TerritoryIntendedUseRow)>);
    type IntoIter = StructuredSheetIterator<'a, TerritoryIntendedUseSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TerritoryIntendedUseSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TerritoryIntendedUseRow {
    pub Unknown0: u16,
    ///"Ambient noise of people talking in a crowd. Values: 0 = None, 1 = sound/strm/GAYA_LestArea_01.scd, 2 = sound/strm/GAYA_Village_01.scd"
    pub GayaSoundId: u8,
    pub ChatRule: u8,
    pub Unknown3: u8,
    pub EnableCrafting: bool,
    pub EnableGathering: bool,
    pub EnableRepairs: bool,
    pub EnableClassJobChange: bool,
    ///"When true, requires that the target ClassJob is a combat job"
    pub EnableClassJobChangeCombatJobCheck: bool,
    pub EnableJobChangeToLimitedJob: bool,
    ///"Enables summoning Chocobo Companion"
    pub EnableCompanion: bool,
    ///"Enables summoning Summoner/Scholar pets"
    pub EnablePets: bool,
    pub EnableRidePillion: bool,
    pub DisableLogoutTimer: bool,
    pub EnableTeleport: bool,
    pub EnableReturn: bool,
    pub EnableMinions: bool,
    pub EnableOrnaments: bool,
    ///"Can return to the starting point when dead. Do not confuse with Raise."
    pub EnableRevive: bool,
    ///"Opens the Recommended Duties window upon login or area change"
    pub EnableRecommendedDuties: bool,
    pub Unknown20: bool,
    pub DisableMapDiscovery: bool,
    pub DisableFieldMarkers: bool,
    pub Unknown23: bool,
    pub EnableActions: bool,
    pub EnableConsumableItems: bool,
    pub Unknown26: bool,
    pub EnableTripleTriadMatches: bool,
    pub EnableTripleTriadMatchesAnywhere: bool,
    pub Unknown29: bool,
    pub Unknown30: bool,
    ///"Only entities in line of sight will be shown."
    pub EnableIdleCamLineOfSightCheck: bool,
    pub CanPauseTimeWeather: bool,
    pub Unknown33: bool,
    pub EnablePvPQuickChat: bool,
    pub Unknown35: bool,
    pub EnablePerform: bool,
    pub CanApplyGlamourPlatesAnywhere: bool,
    ///"Related to idle timer"
    pub Unknown38: bool,
    pub EnableFieldMarkerPresets: bool,
    pub IgnoreCombatFlagForMarkers: bool,
    ///"Related to blocking Say/Yell/Shout of a muted player in Eureka/Bozja/OccultCrescent"
    pub Unknown41: bool,
    pub Unknown42: bool,
}
