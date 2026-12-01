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
pub struct MountSheet {
    sheet: Sheet,
}
impl MountSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 54usize] = [
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool3,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Mount")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Mount", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MountRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MountRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MountSheet {
    type Row = MountRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row.columns[0].into_string().cloned()?,
            Plural: row.columns[2].into_string().cloned()?,
            Adjective: row.columns[1].into_i8().copied()?,
            PossessivePronoun: row.columns[3].into_i8().copied()?,
            StartsWithVowel: row.columns[4].into_i8().copied()?,
            Countability: row.columns[5].into_i8().copied()?,
            Pronoun: row.columns[6].into_i8().copied()?,
            Article: row.columns[7].into_i8().copied()?,
            WhistlePath: row.columns[18].into_string().cloned()?,
            Unknown2: row.columns[19].into_string().cloned()?,
            DismountSCDPath: row.columns[20].into_string().cloned()?,
            ModelChara: row.columns[8].into_i32().copied()?,
            EquipHead: row.columns[25].into_i32().copied()?,
            EquipBody: row.columns[26].into_i32().copied()?,
            EquipLeg: row.columns[27].into_i32().copied()?,
            EquipFoot: row.columns[28].into_i32().copied()?,
            MoveControl: row.columns[9].into_u16().copied()?,
            RideBGM: row.columns[17].into_u16().copied()?,
            Icon: row.columns[30].into_u16().copied()?,
            UIPriority: row.columns[31].into_u16().copied()?,
            MountAction: row.columns[38].into_u16().copied()?,
            GroundTiltParam: row.columns[48].into_u16().copied()?,
            FlightSwimTiltParam: row.columns[49].into_u16().copied()?,
            RiderGroundTiltParam: row.columns[50].into_u16().copied()?,
            RiderFlightSwimTiltParam: row.columns[52].into_u16().copied()?,
            Order: row.columns[29].into_i16().copied()?,
            FlyingCondition: row.columns[10].into_u8().copied()?,
            FlyUpDownAngle: row.columns[11].into_u8().copied()?,
            Unknown6: row.columns[12].into_u8().copied()?,
            Unknown7: row.columns[13].into_u8().copied()?,
            FlyingMoveVfx: row.columns[14].into_u8().copied()?,
            GlideVFX: row.columns[15].into_u8().copied()?,
            MountCustomize: row.columns[16].into_u8().copied()?,
            ExitMoveDist: row.columns[21].into_u8().copied()?,
            ExitMoveSpeed: row.columns[22].into_u8().copied()?,
            RadiusRate: row.columns[32].into_u8().copied()?,
            BaseMotionSpeed_Run: row.columns[34].into_u8().copied()?,
            BaseMotionSpeed_Walk: row.columns[35].into_u8().copied()?,
            BaseMotionSpeed_Swim: row.columns[36].into_u8().copied()?,
            ExtraSeats: row.columns[37].into_u8().copied()?,
            Unknown10: row.columns[44].into_u8().copied()?,
            Unknown11: row.columns[45].into_u8().copied()?,
            Unknown12: row.columns[23].into_bool().copied()?,
            IsEmote: row.columns[24].into_bool().copied()?,
            Unknown20: row.columns[33].into_bool().copied()?,
            IsAirborne: row.columns[39].into_bool().copied()?,
            ExHotbarEnableConfig: row.columns[40].into_bool().copied()?,
            UseEP: row.columns[41].into_bool().copied()?,
            Unknown13: row.columns[42].into_bool().copied()?,
            IsImmobile: row.columns[43].into_bool().copied()?,
            Unknown14: row.columns[46].into_bool().copied()?,
            HideHeadgear: row.columns[47].into_bool().copied()?,
            OwnerGroundTiltEnable: row.columns[51].into_bool().copied()?,
            OwnerGroundFlySwimEnable: row.columns[53].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MountSheet {
    type Item = (u32, Vec<(u16, MountRow)>);
    type IntoIter = StructuredSheetIterator<'a, MountSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MountSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for MountSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Singular.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MountRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub WhistlePath: SeString,
    pub Unknown2: SeString,
    pub DismountSCDPath: SeString,
    pub ModelChara: i32,
    pub EquipHead: i32,
    pub EquipBody: i32,
    pub EquipLeg: i32,
    pub EquipFoot: i32,
    pub MoveControl: u16,
    pub RideBGM: u16,
    pub Icon: u16,
    pub UIPriority: u16,
    pub MountAction: u16,
    pub GroundTiltParam: u16,
    pub FlightSwimTiltParam: u16,
    pub RiderGroundTiltParam: u16,
    pub RiderFlightSwimTiltParam: u16,
    pub Order: i16,
    pub FlyingCondition: u8,
    pub FlyUpDownAngle: u8,
    pub Unknown6: u8,
    pub Unknown7: u8,
    pub FlyingMoveVfx: u8,
    pub GlideVFX: u8,
    pub MountCustomize: u8,
    pub ExitMoveDist: u8,
    pub ExitMoveSpeed: u8,
    pub RadiusRate: u8,
    pub BaseMotionSpeed_Run: u8,
    pub BaseMotionSpeed_Walk: u8,
    pub BaseMotionSpeed_Swim: u8,
    pub ExtraSeats: u8,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown12: bool,
    pub IsEmote: bool,
    pub Unknown20: bool,
    pub IsAirborne: bool,
    pub ExHotbarEnableConfig: bool,
    pub UseEP: bool,
    pub Unknown13: bool,
    pub IsImmobile: bool,
    pub Unknown14: bool,
    pub HideHeadgear: bool,
    pub OwnerGroundTiltEnable: bool,
    pub OwnerGroundFlySwimEnable: bool,
}
