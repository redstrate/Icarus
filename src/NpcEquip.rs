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
pub struct NpcEquipSheet {
    sheet: Sheet,
}
impl NpcEquipSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 40usize] = [
        ColumnDataType::UInt64,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt64,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("NpcEquip")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "NpcEquip", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<NpcEquipRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<NpcEquipRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for NpcEquipSheet {
    type Row = NpcEquipRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ModelMainHand: row.columns[0].into_u64().copied()?,
            ModelOffHand: row.columns[3].into_u64().copied()?,
            ModelHead: row.columns[6].into_u32().copied()?,
            ModelBody: row.columns[11].into_u32().copied()?,
            ModelHands: row.columns[14].into_u32().copied()?,
            ModelLegs: row.columns[17].into_u32().copied()?,
            ModelFeet: row.columns[20].into_u32().copied()?,
            ModelEars: row.columns[23].into_u32().copied()?,
            ModelNeck: row.columns[26].into_u32().copied()?,
            ModelWrists: row.columns[29].into_u32().copied()?,
            ModelLeftRing: row.columns[32].into_u32().copied()?,
            ModelRightRing: row.columns[35].into_u32().copied()?,
            Glasses: [
                row.columns[38].into_u16().copied()?,
                row.columns[39].into_u16().copied()?,
            ],
            DyeMainHand: row.columns[1].into_u8().copied()?,
            Dye2MainHand: row.columns[2].into_u8().copied()?,
            DyeOffHand: row.columns[4].into_u8().copied()?,
            Dye2OffHand: row.columns[5].into_u8().copied()?,
            DyeHead: row.columns[7].into_u8().copied()?,
            DyeBody: row.columns[12].into_u8().copied()?,
            DyeHands: row.columns[15].into_u8().copied()?,
            DyeLegs: row.columns[18].into_u8().copied()?,
            DyeFeet: row.columns[21].into_u8().copied()?,
            DyeEars: row.columns[24].into_u8().copied()?,
            DyeNeck: row.columns[27].into_u8().copied()?,
            DyeWrists: row.columns[30].into_u8().copied()?,
            DyeLeftRing: row.columns[33].into_u8().copied()?,
            DyeRightRing: row.columns[36].into_u8().copied()?,
            Dye2Head: row.columns[8].into_u8().copied()?,
            Dye2Body: row.columns[13].into_u8().copied()?,
            Dye2Hands: row.columns[16].into_u8().copied()?,
            Dye2Legs: row.columns[19].into_u8().copied()?,
            Dye2Feet: row.columns[22].into_u8().copied()?,
            Dye2Ears: row.columns[25].into_u8().copied()?,
            Dye2Neck: row.columns[28].into_u8().copied()?,
            Dye2Wrists: row.columns[31].into_u8().copied()?,
            Dye2LeftRing: row.columns[34].into_u8().copied()?,
            Dye2RightRing: row.columns[37].into_u8().copied()?,
            Visor: row.columns[9].into_bool().copied()?,
            VisorToggled: row.columns[10].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a NpcEquipSheet {
    type Item = (u32, Vec<(u16, NpcEquipRow)>);
    type IntoIter = StructuredSheetIterator<'a, NpcEquipSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, NpcEquipSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct NpcEquipRow {
    pub ModelMainHand: u64,
    pub ModelOffHand: u64,
    pub ModelHead: u32,
    pub ModelBody: u32,
    pub ModelHands: u32,
    pub ModelLegs: u32,
    pub ModelFeet: u32,
    pub ModelEars: u32,
    pub ModelNeck: u32,
    pub ModelWrists: u32,
    pub ModelLeftRing: u32,
    pub ModelRightRing: u32,
    pub Glasses: [u16; 2],
    pub DyeMainHand: u8,
    pub Dye2MainHand: u8,
    pub DyeOffHand: u8,
    pub Dye2OffHand: u8,
    pub DyeHead: u8,
    pub DyeBody: u8,
    pub DyeHands: u8,
    pub DyeLegs: u8,
    pub DyeFeet: u8,
    pub DyeEars: u8,
    pub DyeNeck: u8,
    pub DyeWrists: u8,
    pub DyeLeftRing: u8,
    pub DyeRightRing: u8,
    pub Dye2Head: u8,
    pub Dye2Body: u8,
    pub Dye2Hands: u8,
    pub Dye2Legs: u8,
    pub Dye2Feet: u8,
    pub Dye2Ears: u8,
    pub Dye2Neck: u8,
    pub Dye2Wrists: u8,
    pub Dye2LeftRing: u8,
    pub Dye2RightRing: u8,
    pub Visor: bool,
    pub VisorToggled: bool,
}
