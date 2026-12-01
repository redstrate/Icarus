//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Clone, Debug, PartialEq)]
pub struct ItemElement {
    pub ItemId: u32,
    pub XPReward: u32,
    pub Collectability: u16,
    pub GilReward: u16,
    pub Level: u8,
    pub HighXPMultiplier: u8,
    pub HighGilMultiplier: u8,
    pub Unknown8: u8,
    pub ScripReward: u8,
    pub HighScripMultiplier: u8,
}
#[derive(Debug, Clone, Default)]
pub struct BankaCraftWorksSupplySheet {
    sheet: Sheet,
}
impl BankaCraftWorksSupplySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 40usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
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
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BankaCraftWorksSupply")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BankaCraftWorksSupply", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BankaCraftWorksSupplyRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<BankaCraftWorksSupplyRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BankaCraftWorksSupplySheet {
    type Row = BankaCraftWorksSupplyRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Item: [
                ItemElement {
                    ItemId: row.columns[4].into_u32().copied()?,
                    XPReward: row.columns[12].into_u32().copied()?,
                    Collectability: row.columns[8].into_u16().copied()?,
                    GilReward: row.columns[20].into_u16().copied()?,
                    Level: row.columns[0].into_u8().copied()?,
                    HighXPMultiplier: row.columns[16].into_u8().copied()?,
                    HighGilMultiplier: row.columns[24].into_u8().copied()?,
                    Unknown8: row.columns[28].into_u8().copied()?,
                    ScripReward: row.columns[32].into_u8().copied()?,
                    HighScripMultiplier: row.columns[36].into_u8().copied()?,
                },
                ItemElement {
                    ItemId: row.columns[5].into_u32().copied()?,
                    XPReward: row.columns[13].into_u32().copied()?,
                    Collectability: row.columns[9].into_u16().copied()?,
                    GilReward: row.columns[21].into_u16().copied()?,
                    Level: row.columns[1].into_u8().copied()?,
                    HighXPMultiplier: row.columns[17].into_u8().copied()?,
                    HighGilMultiplier: row.columns[25].into_u8().copied()?,
                    Unknown8: row.columns[29].into_u8().copied()?,
                    ScripReward: row.columns[33].into_u8().copied()?,
                    HighScripMultiplier: row.columns[37].into_u8().copied()?,
                },
                ItemElement {
                    ItemId: row.columns[6].into_u32().copied()?,
                    XPReward: row.columns[14].into_u32().copied()?,
                    Collectability: row.columns[10].into_u16().copied()?,
                    GilReward: row.columns[22].into_u16().copied()?,
                    Level: row.columns[2].into_u8().copied()?,
                    HighXPMultiplier: row.columns[18].into_u8().copied()?,
                    HighGilMultiplier: row.columns[26].into_u8().copied()?,
                    Unknown8: row.columns[30].into_u8().copied()?,
                    ScripReward: row.columns[34].into_u8().copied()?,
                    HighScripMultiplier: row.columns[38].into_u8().copied()?,
                },
                ItemElement {
                    ItemId: row.columns[7].into_u32().copied()?,
                    XPReward: row.columns[15].into_u32().copied()?,
                    Collectability: row.columns[11].into_u16().copied()?,
                    GilReward: row.columns[23].into_u16().copied()?,
                    Level: row.columns[3].into_u8().copied()?,
                    HighXPMultiplier: row.columns[19].into_u8().copied()?,
                    HighGilMultiplier: row.columns[27].into_u8().copied()?,
                    Unknown8: row.columns[31].into_u8().copied()?,
                    ScripReward: row.columns[35].into_u8().copied()?,
                    HighScripMultiplier: row.columns[39].into_u8().copied()?,
                },
            ],
        })
    }
}
impl<'a> IntoIterator for &'a BankaCraftWorksSupplySheet {
    type Item = (u32, Vec<(u16, BankaCraftWorksSupplyRow)>);
    type IntoIter = StructuredSheetIterator<'a, BankaCraftWorksSupplySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BankaCraftWorksSupplySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BankaCraftWorksSupplyRow {
    pub Item: [ItemElement; 4],
}
