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
pub struct HousingFurnitureSheet {
    sheet: Sheet,
}
impl HousingFurnitureSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 196608u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("HousingFurniture")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "HousingFurniture", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<HousingFurnitureRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<HousingFurnitureRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for HousingFurnitureSheet {
    type Row = HousingFurnitureRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            UsageParameter: row.columns[3].into_u32().copied()?,
            CustomTalk: row.columns[6].into_u32().copied()?,
            Item: row.columns[7].into_u32().copied()?,
            ModelKey: row.columns[0].into_u16().copied()?,
            HousingItemCategory: row.columns[1].into_u8().copied()?,
            UsageType: row.columns[2].into_u8().copied()?,
            PlaceLimitType: row.columns[4].into_u8().copied()?,
            AquariumTier: row.columns[5].into_u8().copied()?,
            Placement: row.columns[10].into_u8().copied()?,
            Unplacement: row.columns[11].into_u8().copied()?,
            UnplacementStorage: row.columns[12].into_u8().copied()?,
            DestroyOnRemoval: row.columns[8].into_bool().copied()?,
            Unknown4: row.columns[9].into_bool().copied()?,
            Unknown5: row.columns[13].into_bool().copied()?,
            Unknown6: row.columns[14].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a HousingFurnitureSheet {
    type Item = (u32, Vec<(u16, HousingFurnitureRow)>);
    type IntoIter = StructuredSheetIterator<'a, HousingFurnitureSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, HousingFurnitureSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for HousingFurnitureSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Item.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct HousingFurnitureRow {
    pub UsageParameter: u32,
    pub CustomTalk: u32,
    pub Item: u32,
    pub ModelKey: u16,
    pub HousingItemCategory: u8,
    ///"0 = Static furnishing\n /// 3 = Vendor Permit\n /// 4 = Crafting Workbenche\n /// 7 = Food\n /// 8 = Aetherial Wheel\n /// 9 = Triple Triad Board\n /// 10 = Orchestrion\n /// 11 = Flowerpot\n /// 12 = Vase\n /// 13 = Aquarium\n /// 14 = Message Book\n /// 15 = Mannequin\n /// "
    pub UsageType: u8,
    ///"Any furnishings with the same type are counted towards the limit. For example, all vendor permits are grouped together under the same key."
    pub PlaceLimitType: u8,
    pub AquariumTier: u8,
    pub Placement: u8,
    pub Unplacement: u8,
    pub UnplacementStorage: u8,
    pub DestroyOnRemoval: bool,
    pub Unknown4: bool,
    pub Unknown5: bool,
    pub Unknown6: bool,
}
