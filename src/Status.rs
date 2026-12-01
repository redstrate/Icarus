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
pub struct StatusSheet {
    sheet: Sheet,
}
impl StatusSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 37usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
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
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool5,
        ColumnDataType::Int8,
        ColumnDataType::PackedBool6,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Status")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Status", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<StatusRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<StatusRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for StatusSheet {
    type Row = StatusRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Description: row.columns[1].into_string().cloned()?,
            Icon: row.columns[2].into_u32().copied()?,
            ParamModifier: row.columns[23].into_i32().copied()?,
            VFX: row.columns[8].into_u16().copied()?,
            Log: row.columns[26].into_u16().copied()?,
            ExclusionGroup: row.columns[3].into_u8().copied()?,
            MaxStacks: row.columns[4].into_u8().copied()?,
            ClassJobCategory: row.columns[5].into_u8().copied()?,
            StatusCategory: row.columns[6].into_u8().copied()?,
            HitEffect: row.columns[7].into_u8().copied()?,
            PartyListPriority: row.columns[19].into_u8().copied()?,
            CanIncreaseRewards: row.columns[20].into_u8().copied()?,
            ParamEffect: row.columns[24].into_u8().copied()?,
            TargetType: row.columns[30].into_u8().copied()?,
            Flags: row.columns[31].into_u8().copied()?,
            Flag2: row.columns[32].into_u8().copied()?,
            Unknown_70_1: row.columns[36].into_u8().copied()?,
            Unknown2: row.columns[28].into_i8().copied()?,
            LockMovement: row.columns[9].into_bool().copied()?,
            Unknown3: row.columns[10].into_bool().copied()?,
            LockActions: row.columns[11].into_bool().copied()?,
            LockControl: row.columns[12].into_bool().copied()?,
            Transfiguration: row.columns[13].into_bool().copied()?,
            IsGaze: row.columns[14].into_bool().copied()?,
            CanDispel: row.columns[15].into_bool().copied()?,
            Unknown8: row.columns[16].into_bool().copied()?,
            InflictedByActor: row.columns[17].into_bool().copied()?,
            IsPermanent: row.columns[18].into_bool().copied()?,
            NoLogVfx: row.columns[21].into_bool().copied()?,
            Unknown5: row.columns[22].into_bool().copied()?,
            CanStatusOff: row.columns[25].into_bool().copied()?,
            IsFcBuff: row.columns[27].into_bool().copied()?,
            Invisibility: row.columns[29].into_bool().copied()?,
            Unknown6: row.columns[33].into_bool().copied()?,
            Unknown_70_2: row.columns[34].into_bool().copied()?,
            Unknown7: row.columns[35].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a StatusSheet {
    type Item = (u32, Vec<(u16, StatusRow)>);
    type IntoIter = StructuredSheetIterator<'a, StatusSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, StatusSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for StatusSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct StatusRow {
    pub Name: SeString,
    pub Description: SeString,
    pub Icon: u32,
    pub ParamModifier: i32,
    pub VFX: u16,
    pub Log: u16,
    pub ExclusionGroup: u8,
    pub MaxStacks: u8,
    pub ClassJobCategory: u8,
    pub StatusCategory: u8,
    pub HitEffect: u8,
    pub PartyListPriority: u8,
    pub CanIncreaseRewards: u8,
    pub ParamEffect: u8,
    pub TargetType: u8,
    ///"actually an index of the flag"
    pub Flags: u8,
    pub Flag2: u8,
    pub Unknown_70_1: u8,
    pub Unknown2: i8,
    pub LockMovement: bool,
    pub Unknown3: bool,
    pub LockActions: bool,
    pub LockControl: bool,
    pub Transfiguration: bool,
    pub IsGaze: bool,
    pub CanDispel: bool,
    pub Unknown8: bool,
    pub InflictedByActor: bool,
    pub IsPermanent: bool,
    pub NoLogVfx: bool,
    pub Unknown5: bool,
    pub CanStatusOff: bool,
    pub IsFcBuff: bool,
    pub Invisibility: bool,
    pub Unknown6: bool,
    pub Unknown_70_2: bool,
    pub Unknown7: bool,
}
