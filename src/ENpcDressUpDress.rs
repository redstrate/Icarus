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
pub struct ENpcDressUpDressSheet {
    sheet: Sheet,
}
impl ENpcDressUpDressSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 73usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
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
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt64,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt64,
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ENpcDressUpDress")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ENpcDressUpDress", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ENpcDressUpDressRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ENpcDressUpDressRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ENpcDressUpDressSheet {
    type Row = ENpcDressUpDressRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            ModelMainHand: row.columns[37].into_u64().copied()?,
            ModelOffHand: row.columns[40].into_u64().copied()?,
            Unknown0: row.columns[0].into_u32().copied()?,
            ENpc: row.columns[7].into_u32().copied()?,
            ModelHead: row.columns[43].into_u32().copied()?,
            ModelBody: row.columns[46].into_u32().copied()?,
            ModelHands: row.columns[49].into_u32().copied()?,
            ModelLegs: row.columns[52].into_u32().copied()?,
            ModelFeet: row.columns[55].into_u32().copied()?,
            Unknown1: row.columns[58].into_u32().copied()?,
            Unknown2: row.columns[61].into_u32().copied()?,
            Unknown3: row.columns[64].into_u32().copied()?,
            Unknown4: row.columns[67].into_u32().copied()?,
            Unknown5: row.columns[70].into_u32().copied()?,
            Unknown6: row.columns[8].into_u16().copied()?,
            Behavior: row.columns[9].into_u16().copied()?,
            Unknown7: row.columns[10].into_u16().copied()?,
            Unknown8: row.columns[6].into_u8().copied()?,
            Unknown9: row.columns[11].into_u8().copied()?,
            Unknown10: row.columns[12].into_u8().copied()?,
            Unknown11: row.columns[13].into_u8().copied()?,
            Unknown12: row.columns[14].into_u8().copied()?,
            Unknown13: row.columns[15].into_u8().copied()?,
            Unknown14: row.columns[16].into_u8().copied()?,
            Unknown15: row.columns[17].into_u8().copied()?,
            Unknown16: row.columns[18].into_u8().copied()?,
            Unknown17: row.columns[19].into_u8().copied()?,
            Unknown18: row.columns[20].into_u8().copied()?,
            Unknown19: row.columns[21].into_u8().copied()?,
            Unknown20: row.columns[22].into_u8().copied()?,
            Unknown21: row.columns[23].into_u8().copied()?,
            Unknown22: row.columns[24].into_u8().copied()?,
            Unknown23: row.columns[25].into_u8().copied()?,
            Unknown24: row.columns[26].into_u8().copied()?,
            Unknown25: row.columns[27].into_u8().copied()?,
            Unknown26: row.columns[28].into_u8().copied()?,
            Unknown27: row.columns[29].into_u8().copied()?,
            Unknown28: row.columns[30].into_u8().copied()?,
            Unknown29: row.columns[31].into_u8().copied()?,
            Unknown30: row.columns[32].into_u8().copied()?,
            Unknown31: row.columns[33].into_u8().copied()?,
            Unknown32: row.columns[34].into_u8().copied()?,
            Unknown33: row.columns[35].into_u8().copied()?,
            Unknown34: row.columns[36].into_u8().copied()?,
            DyeMainHand: row.columns[38].into_u8().copied()?,
            Dye2MainHand: row.columns[39].into_u8().copied()?,
            DyeOffHand: row.columns[41].into_u8().copied()?,
            Dye2OffHand: row.columns[42].into_u8().copied()?,
            DyeHead: row.columns[44].into_u8().copied()?,
            DyeBody: row.columns[47].into_u8().copied()?,
            DyeHands: row.columns[50].into_u8().copied()?,
            DyeLegs: row.columns[53].into_u8().copied()?,
            DyeFeet: row.columns[56].into_u8().copied()?,
            DyeEars: row.columns[59].into_u8().copied()?,
            DyeNeck: row.columns[62].into_u8().copied()?,
            DyeWrists: row.columns[65].into_u8().copied()?,
            DyeLeftRing: row.columns[68].into_u8().copied()?,
            DyeRightRing: row.columns[71].into_u8().copied()?,
            Dye2Head: row.columns[45].into_u8().copied()?,
            Dye2Body: row.columns[48].into_u8().copied()?,
            Dye2Hands: row.columns[51].into_u8().copied()?,
            Dye2Legs: row.columns[54].into_u8().copied()?,
            Dye2Feet: row.columns[57].into_u8().copied()?,
            Dye2Ears: row.columns[60].into_u8().copied()?,
            Dye2Neck: row.columns[63].into_u8().copied()?,
            Dye2Wrists: row.columns[66].into_u8().copied()?,
            Dye2LeftRing: row.columns[69].into_u8().copied()?,
            Dye2RightRing: row.columns[72].into_u8().copied()?,
            Unknown40: row.columns[1].into_bool().copied()?,
            Unknown41: row.columns[2].into_bool().copied()?,
            Unknown42: row.columns[3].into_bool().copied()?,
            Unknown43: row.columns[4].into_bool().copied()?,
            Unknown44: row.columns[5].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ENpcDressUpDressSheet {
    type Item = (u32, Vec<(u16, ENpcDressUpDressRow)>);
    type IntoIter = StructuredSheetIterator<'a, ENpcDressUpDressSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ENpcDressUpDressSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ENpcDressUpDressRow {
    pub ModelMainHand: u64,
    pub ModelOffHand: u64,
    pub Unknown0: u32,
    pub ENpc: u32,
    pub ModelHead: u32,
    pub ModelBody: u32,
    pub ModelHands: u32,
    pub ModelLegs: u32,
    pub ModelFeet: u32,
    pub Unknown1: u32,
    pub Unknown2: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub Unknown5: u32,
    pub Unknown6: u16,
    pub Behavior: u16,
    pub Unknown7: u16,
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: u8,
    pub Unknown14: u8,
    pub Unknown15: u8,
    pub Unknown16: u8,
    pub Unknown17: u8,
    pub Unknown18: u8,
    pub Unknown19: u8,
    pub Unknown20: u8,
    pub Unknown21: u8,
    pub Unknown22: u8,
    pub Unknown23: u8,
    pub Unknown24: u8,
    pub Unknown25: u8,
    pub Unknown26: u8,
    pub Unknown27: u8,
    pub Unknown28: u8,
    pub Unknown29: u8,
    pub Unknown30: u8,
    pub Unknown31: u8,
    pub Unknown32: u8,
    pub Unknown33: u8,
    pub Unknown34: u8,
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
    pub Unknown40: bool,
    pub Unknown41: bool,
    pub Unknown42: bool,
    pub Unknown43: bool,
    pub Unknown44: bool,
}
