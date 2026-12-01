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
pub struct BaseParamSheet {
    sheet: Sheet,
}
impl BaseParamSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 41usize] = [
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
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
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BaseParam")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BaseParam", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BaseParamRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BaseParamRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BaseParamSheet {
    type Row = BaseParamRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[1].into_string().cloned()?,
            Description: row.columns[2].into_string().cloned()?,
            OneHandWeaponPercent: row.columns[4].into_u16().copied()?,
            OffHandPercent: row.columns[5].into_u16().copied()?,
            HeadPercent: row.columns[6].into_u16().copied()?,
            ChestPercent: row.columns[7].into_u16().copied()?,
            HandsPercent: row.columns[8].into_u16().copied()?,
            WaistPercent: row.columns[9].into_u16().copied()?,
            LegsPercent: row.columns[10].into_u16().copied()?,
            FeetPercent: row.columns[11].into_u16().copied()?,
            EarringPercent: row.columns[12].into_u16().copied()?,
            NecklacePercent: row.columns[13].into_u16().copied()?,
            BraceletPercent: row.columns[14].into_u16().copied()?,
            RingPercent: row.columns[15].into_u16().copied()?,
            TwoHandWeaponPercent: row.columns[16].into_u16().copied()?,
            UnderArmorPercent: row.columns[17].into_u16().copied()?,
            ChestHeadPercent: row.columns[18].into_u16().copied()?,
            ChestHeadLegsFeetPercent: row.columns[19].into_u16().copied()?,
            Unknown0: row.columns[20].into_u16().copied()?,
            LegsFeetPercent: row.columns[21].into_u16().copied()?,
            HeadChestHandsLegsFeetPercent: row.columns[22].into_u16().copied()?,
            ChestLegsGlovesPercent: row.columns[23].into_u16().copied()?,
            ChestLegsFeetPercent: row.columns[24].into_u16().copied()?,
            Unknown1: row.columns[25].into_u16().copied()?,
            Unknown3: row.columns[26].into_u16().copied()?,
            OrderPriority: row.columns[3].into_u8().copied()?,
            MeldParam: [
                row.columns[27].into_u8().copied()?,
                row.columns[28].into_u8().copied()?,
                row.columns[29].into_u8().copied()?,
                row.columns[30].into_u8().copied()?,
                row.columns[31].into_u8().copied()?,
                row.columns[32].into_u8().copied()?,
                row.columns[33].into_u8().copied()?,
                row.columns[34].into_u8().copied()?,
                row.columns[35].into_u8().copied()?,
                row.columns[36].into_u8().copied()?,
                row.columns[37].into_u8().copied()?,
                row.columns[38].into_u8().copied()?,
                row.columns[39].into_u8().copied()?,
            ],
            PacketIndex: row.columns[0].into_i8().copied()?,
            Unknown2: row.columns[40].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BaseParamSheet {
    type Item = (u32, Vec<(u16, BaseParamRow)>);
    type IntoIter = StructuredSheetIterator<'a, BaseParamSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BaseParamSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for BaseParamSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BaseParamRow {
    pub Name: SeString,
    pub Description: SeString,
    pub OneHandWeaponPercent: u16,
    pub OffHandPercent: u16,
    pub HeadPercent: u16,
    pub ChestPercent: u16,
    pub HandsPercent: u16,
    pub WaistPercent: u16,
    pub LegsPercent: u16,
    pub FeetPercent: u16,
    pub EarringPercent: u16,
    pub NecklacePercent: u16,
    pub BraceletPercent: u16,
    pub RingPercent: u16,
    pub TwoHandWeaponPercent: u16,
    pub UnderArmorPercent: u16,
    pub ChestHeadPercent: u16,
    pub ChestHeadLegsFeetPercent: u16,
    pub Unknown0: u16,
    pub LegsFeetPercent: u16,
    pub HeadChestHandsLegsFeetPercent: u16,
    pub ChestLegsGlovesPercent: u16,
    pub ChestLegsFeetPercent: u16,
    pub Unknown1: u16,
    pub Unknown3: u16,
    pub OrderPriority: u8,
    pub MeldParam: [u8; 13],
    pub PacketIndex: i8,
    pub Unknown2: bool,
}
