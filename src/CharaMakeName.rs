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
pub struct CharaMakeNameSheet {
    sheet: Sheet,
}
impl CharaMakeNameSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 50usize] = [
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
        let exh = resolver.read_excel_sheet_header("CharaMakeName")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CharaMakeName", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CharaMakeNameRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CharaMakeNameRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CharaMakeNameSheet {
    type Row = CharaMakeNameRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            HyurMidlanderMale: row.columns[0].into_string().cloned()?,
            HyurMidlanderFemale: row.columns[1].into_string().cloned()?,
            HyurMidlanderLastName: row.columns[2].into_string().cloned()?,
            HyurHighlanderMale: row.columns[3].into_string().cloned()?,
            HyurHighlanderFemale: row.columns[4].into_string().cloned()?,
            HyurHighlanderLastName: row.columns[5].into_string().cloned()?,
            ElezenMale: row.columns[6].into_string().cloned()?,
            ElezenFemale: row.columns[7].into_string().cloned()?,
            ElezenWildwoodLastName: row.columns[8].into_string().cloned()?,
            ElezenDuskwightLastName: row.columns[9].into_string().cloned()?,
            MiqoteSunMale: row.columns[10].into_string().cloned()?,
            MiqoteSunFemale: row.columns[11].into_string().cloned()?,
            MiqoteSunMaleLastName: row.columns[12].into_string().cloned()?,
            MiqoteSunFemaleLastName: row.columns[13].into_string().cloned()?,
            MiqoteMoonMale: row.columns[14].into_string().cloned()?,
            MiqoteMoonFemale: row.columns[15].into_string().cloned()?,
            MiqoteMoonLastname: row.columns[16].into_string().cloned()?,
            LalafellPlainsfolkFirstNameStart: row.columns[17].into_string().cloned()?,
            LalafellPlainsfolkLastNameStart: row.columns[18].into_string().cloned()?,
            LalafellPlainsfolkEndOfNames: row.columns[19].into_string().cloned()?,
            LalafellDunesfolkMale: row.columns[20].into_string().cloned()?,
            LalafellDunesfolkMaleLastName: row.columns[21].into_string().cloned()?,
            LalafellDunesfolkFemale: row.columns[22].into_string().cloned()?,
            LalafellDunesfolkFemaleLastName: row.columns[23].into_string().cloned()?,
            RoegadynSeaWolfMale: row.columns[24].into_string().cloned()?,
            RoegadynSeaWolfMaleLastName: row.columns[25].into_string().cloned()?,
            RoegadynSeaWolfFemale: row.columns[26].into_string().cloned()?,
            RoegadynSeaWolfFemaleLastName: row.columns[27].into_string().cloned()?,
            RoegadynHellsguardFirstName: row.columns[28].into_string().cloned()?,
            RoegadynHellsguardMaleLastName: row.columns[29].into_string().cloned()?,
            RoegadynHellsguardFemaleLastName: row.columns[30].into_string().cloned()?,
            AuRaRaenMale: row.columns[31].into_string().cloned()?,
            AuRaRaenFemale: row.columns[32].into_string().cloned()?,
            AuRaRaenLastName: row.columns[33].into_string().cloned()?,
            AuRaXaelaMale: row.columns[34].into_string().cloned()?,
            AuRaXaelaFemale: row.columns[35].into_string().cloned()?,
            AuRaXaelaLastName: row.columns[36].into_string().cloned()?,
            HrothgarHellionsFirstName: row.columns[37].into_string().cloned()?,
            HrothgarHellionsLastName: row.columns[38].into_string().cloned()?,
            HrothgarLostFirstName: row.columns[39].into_string().cloned()?,
            HrothgarLostLastName: row.columns[40].into_string().cloned()?,
            Unknown0: row.columns[41].into_string().cloned()?,
            Unknown1: row.columns[42].into_string().cloned()?,
            Unknown2: row.columns[43].into_string().cloned()?,
            VieraFirstName: row.columns[44].into_string().cloned()?,
            VieraRavaLastName: row.columns[45].into_string().cloned()?,
            VieraVeenaLastName: row.columns[46].into_string().cloned()?,
            Unknown_70_1: row.columns[47].into_string().cloned()?,
            Unknown_70_2: row.columns[48].into_string().cloned()?,
            Unknown_70_3: row.columns[49].into_string().cloned()?,
        })
    }
}
impl<'a> IntoIterator for &'a CharaMakeNameSheet {
    type Item = (u32, Vec<(u16, CharaMakeNameRow)>);
    type IntoIter = StructuredSheetIterator<'a, CharaMakeNameSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CharaMakeNameSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CharaMakeNameRow {
    pub HyurMidlanderMale: SeString,
    pub HyurMidlanderFemale: SeString,
    pub HyurMidlanderLastName: SeString,
    pub HyurHighlanderMale: SeString,
    pub HyurHighlanderFemale: SeString,
    pub HyurHighlanderLastName: SeString,
    pub ElezenMale: SeString,
    pub ElezenFemale: SeString,
    pub ElezenWildwoodLastName: SeString,
    pub ElezenDuskwightLastName: SeString,
    pub MiqoteSunMale: SeString,
    pub MiqoteSunFemale: SeString,
    pub MiqoteSunMaleLastName: SeString,
    pub MiqoteSunFemaleLastName: SeString,
    pub MiqoteMoonMale: SeString,
    pub MiqoteMoonFemale: SeString,
    pub MiqoteMoonLastname: SeString,
    pub LalafellPlainsfolkFirstNameStart: SeString,
    pub LalafellPlainsfolkLastNameStart: SeString,
    pub LalafellPlainsfolkEndOfNames: SeString,
    pub LalafellDunesfolkMale: SeString,
    pub LalafellDunesfolkMaleLastName: SeString,
    pub LalafellDunesfolkFemale: SeString,
    pub LalafellDunesfolkFemaleLastName: SeString,
    pub RoegadynSeaWolfMale: SeString,
    pub RoegadynSeaWolfMaleLastName: SeString,
    pub RoegadynSeaWolfFemale: SeString,
    pub RoegadynSeaWolfFemaleLastName: SeString,
    pub RoegadynHellsguardFirstName: SeString,
    pub RoegadynHellsguardMaleLastName: SeString,
    pub RoegadynHellsguardFemaleLastName: SeString,
    pub AuRaRaenMale: SeString,
    pub AuRaRaenFemale: SeString,
    pub AuRaRaenLastName: SeString,
    pub AuRaXaelaMale: SeString,
    pub AuRaXaelaFemale: SeString,
    pub AuRaXaelaLastName: SeString,
    pub HrothgarHellionsFirstName: SeString,
    pub HrothgarHellionsLastName: SeString,
    pub HrothgarLostFirstName: SeString,
    pub HrothgarLostLastName: SeString,
    pub Unknown0: SeString,
    pub Unknown1: SeString,
    pub Unknown2: SeString,
    pub VieraFirstName: SeString,
    pub VieraRavaLastName: SeString,
    pub VieraVeenaLastName: SeString,
    pub Unknown_70_1: SeString,
    pub Unknown_70_2: SeString,
    pub Unknown_70_3: SeString,
}
