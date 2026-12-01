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
pub struct AOZContentBriefingBNpcSheet {
    sheet: Sheet,
}
impl AOZContentBriefingBNpcSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 25usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("AOZContentBriefingBNpc")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "AOZContentBriefingBNpc", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AOZContentBriefingBNpcRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<AOZContentBriefingBNpcRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AOZContentBriefingBNpcSheet {
    type Row = AOZContentBriefingBNpcRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            BNpcName: row.columns[0].into_u32().copied()?,
            TargetSmall: row.columns[1].into_u32().copied()?,
            TargetLarge: row.columns[2].into_u32().copied()?,
            Endurance: row.columns[4].into_u8().copied()?,
            Fire: row.columns[5].into_u8().copied()?,
            Ice: row.columns[6].into_u8().copied()?,
            Wind: row.columns[7].into_u8().copied()?,
            Earth: row.columns[8].into_u8().copied()?,
            Thunder: row.columns[9].into_u8().copied()?,
            Water: row.columns[10].into_u8().copied()?,
            Slashing: row.columns[11].into_u8().copied()?,
            Piercing: row.columns[12].into_u8().copied()?,
            Blunt: row.columns[13].into_u8().copied()?,
            Magic: row.columns[14].into_u8().copied()?,
            HideStats: row.columns[3].into_bool().copied()?,
            SlowVuln: row.columns[15].into_bool().copied()?,
            PetrificationVuln: row.columns[16].into_bool().copied()?,
            ParalysisVuln: row.columns[17].into_bool().copied()?,
            InterruptionVuln: row.columns[18].into_bool().copied()?,
            BlindVuln: row.columns[19].into_bool().copied()?,
            StunVuln: row.columns[20].into_bool().copied()?,
            SleepVuln: row.columns[21].into_bool().copied()?,
            BindVuln: row.columns[22].into_bool().copied()?,
            HeavyVuln: row.columns[23].into_bool().copied()?,
            FlatOrDeathVuln: row.columns[24].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AOZContentBriefingBNpcSheet {
    type Item = (u32, Vec<(u16, AOZContentBriefingBNpcRow)>);
    type IntoIter = StructuredSheetIterator<'a, AOZContentBriefingBNpcSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AOZContentBriefingBNpcSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AOZContentBriefingBNpcSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.BNpcName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AOZContentBriefingBNpcRow {
    pub BNpcName: u32,
    pub TargetSmall: u32,
    pub TargetLarge: u32,
    pub Endurance: u8,
    pub Fire: u8,
    pub Ice: u8,
    pub Wind: u8,
    pub Earth: u8,
    pub Thunder: u8,
    pub Water: u8,
    pub Slashing: u8,
    pub Piercing: u8,
    pub Blunt: u8,
    pub Magic: u8,
    pub HideStats: bool,
    pub SlowVuln: bool,
    pub PetrificationVuln: bool,
    pub ParalysisVuln: bool,
    pub InterruptionVuln: bool,
    pub BlindVuln: bool,
    pub StunVuln: bool,
    pub SleepVuln: bool,
    pub BindVuln: bool,
    pub HeavyVuln: bool,
    pub FlatOrDeathVuln: bool,
}
