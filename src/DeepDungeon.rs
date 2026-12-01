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
pub struct DeepDungeonSheet {
    sheet: Sheet,
}
impl DeepDungeonSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 37usize] = [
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DeepDungeon")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DeepDungeon", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DeepDungeonRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DeepDungeonRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DeepDungeonSheet {
    type Row = DeepDungeonRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            PomanderSlot: [
                row.columns[2].into_u8().copied()?,
                row.columns[3].into_u8().copied()?,
                row.columns[4].into_u8().copied()?,
                row.columns[5].into_u8().copied()?,
                row.columns[6].into_u8().copied()?,
                row.columns[7].into_u8().copied()?,
                row.columns[8].into_u8().copied()?,
                row.columns[9].into_u8().copied()?,
                row.columns[10].into_u8().copied()?,
                row.columns[11].into_u8().copied()?,
                row.columns[12].into_u8().copied()?,
                row.columns[13].into_u8().copied()?,
                row.columns[14].into_u8().copied()?,
                row.columns[15].into_u8().copied()?,
                row.columns[16].into_u8().copied()?,
                row.columns[17].into_u8().copied()?,
            ],
            Unknown2: row.columns[21].into_u32().copied()?,
            Unknown3: row.columns[25].into_u32().copied()?,
            Unknown4: row.columns[29].into_u32().copied()?,
            Unknown5: row.columns[33].into_u32().copied()?,
            Unknown6: row.columns[22].into_u32().copied()?,
            Unknown7: row.columns[26].into_u32().copied()?,
            Unknown8: row.columns[30].into_u32().copied()?,
            Unknown9: row.columns[34].into_u32().copied()?,
            Unknown10: row.columns[19].into_u8().copied()?,
            Unknown11: row.columns[23].into_u8().copied()?,
            Unknown12: row.columns[27].into_u8().copied()?,
            Unknown13: row.columns[31].into_u8().copied()?,
            MagiciteSlot: [
                row.columns[20].into_u8().copied()?,
                row.columns[24].into_u8().copied()?,
                row.columns[28].into_u8().copied()?,
                row.columns[32].into_u8().copied()?,
            ],
            Name: row.columns[35].into_string().cloned()?,
            Unknown14: row.columns[36].into_u32().copied()?,
            AetherpoolArm: row.columns[0].into_u8().copied()?,
            AetherpoolArmor: row.columns[1].into_u8().copied()?,
            DeepDungeonType: row.columns[18].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DeepDungeonSheet {
    type Item = (u32, Vec<(u16, DeepDungeonRow)>);
    type IntoIter = StructuredSheetIterator<'a, DeepDungeonSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DeepDungeonSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for DeepDungeonSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DeepDungeonRow {
    pub PomanderSlot: [u8; 16],
    pub Unknown2: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub Unknown5: u32,
    pub Unknown6: u32,
    pub Unknown7: u32,
    pub Unknown8: u32,
    pub Unknown9: u32,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: u8,
    pub MagiciteSlot: [u8; 4],
    pub Name: SeString,
    pub Unknown14: u32,
    pub AetherpoolArm: u8,
    pub AetherpoolArmor: u8,
    pub DeepDungeonType: u8,
}
