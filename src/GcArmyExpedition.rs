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
pub struct ExpeditionParamsElement {
    pub RewardItem: i32,
    pub RequiredPhysical: u16,
    pub RequiredMental: u16,
    pub RequiredTactical: u16,
    pub RewardQuantity: u8,
    pub PercentPhysicalMet: u8,
    pub PercentMentalMet: u8,
    pub PercentTacticalMet: u8,
    pub PercentAllMet: u8,
}
#[derive(Debug, Clone, Default)]
pub struct GcArmyExpeditionSheet {
    sheet: Sheet,
}
impl GcArmyExpeditionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 64usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GcArmyExpedition")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GcArmyExpedition", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GcArmyExpeditionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GcArmyExpeditionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GcArmyExpeditionSheet {
    type Row = GcArmyExpeditionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[8].into_string().cloned()?,
            Description: row.columns[9].into_string().cloned()?,
            ExpeditionParams: [
                ExpeditionParamsElement {
                    RewardItem: row.columns[10].into_i32().copied()?,
                    RequiredPhysical: row.columns[22].into_u16().copied()?,
                    RequiredMental: row.columns[34].into_u16().copied()?,
                    RequiredTactical: row.columns[46].into_u16().copied()?,
                    RewardQuantity: row.columns[16].into_u8().copied()?,
                    PercentPhysicalMet: row.columns[28].into_u8().copied()?,
                    PercentMentalMet: row.columns[40].into_u8().copied()?,
                    PercentTacticalMet: row.columns[52].into_u8().copied()?,
                    PercentAllMet: row.columns[58].into_u8().copied()?,
                },
                ExpeditionParamsElement {
                    RewardItem: row.columns[11].into_i32().copied()?,
                    RequiredPhysical: row.columns[23].into_u16().copied()?,
                    RequiredMental: row.columns[35].into_u16().copied()?,
                    RequiredTactical: row.columns[47].into_u16().copied()?,
                    RewardQuantity: row.columns[17].into_u8().copied()?,
                    PercentPhysicalMet: row.columns[29].into_u8().copied()?,
                    PercentMentalMet: row.columns[41].into_u8().copied()?,
                    PercentTacticalMet: row.columns[53].into_u8().copied()?,
                    PercentAllMet: row.columns[59].into_u8().copied()?,
                },
                ExpeditionParamsElement {
                    RewardItem: row.columns[12].into_i32().copied()?,
                    RequiredPhysical: row.columns[24].into_u16().copied()?,
                    RequiredMental: row.columns[36].into_u16().copied()?,
                    RequiredTactical: row.columns[48].into_u16().copied()?,
                    RewardQuantity: row.columns[18].into_u8().copied()?,
                    PercentPhysicalMet: row.columns[30].into_u8().copied()?,
                    PercentMentalMet: row.columns[42].into_u8().copied()?,
                    PercentTacticalMet: row.columns[54].into_u8().copied()?,
                    PercentAllMet: row.columns[60].into_u8().copied()?,
                },
                ExpeditionParamsElement {
                    RewardItem: row.columns[13].into_i32().copied()?,
                    RequiredPhysical: row.columns[25].into_u16().copied()?,
                    RequiredMental: row.columns[37].into_u16().copied()?,
                    RequiredTactical: row.columns[49].into_u16().copied()?,
                    RewardQuantity: row.columns[19].into_u8().copied()?,
                    PercentPhysicalMet: row.columns[31].into_u8().copied()?,
                    PercentMentalMet: row.columns[43].into_u8().copied()?,
                    PercentTacticalMet: row.columns[55].into_u8().copied()?,
                    PercentAllMet: row.columns[61].into_u8().copied()?,
                },
                ExpeditionParamsElement {
                    RewardItem: row.columns[14].into_i32().copied()?,
                    RequiredPhysical: row.columns[26].into_u16().copied()?,
                    RequiredMental: row.columns[38].into_u16().copied()?,
                    RequiredTactical: row.columns[50].into_u16().copied()?,
                    RewardQuantity: row.columns[20].into_u8().copied()?,
                    PercentPhysicalMet: row.columns[32].into_u8().copied()?,
                    PercentMentalMet: row.columns[44].into_u8().copied()?,
                    PercentTacticalMet: row.columns[56].into_u8().copied()?,
                    PercentAllMet: row.columns[62].into_u8().copied()?,
                },
                ExpeditionParamsElement {
                    RewardItem: row.columns[15].into_i32().copied()?,
                    RequiredPhysical: row.columns[27].into_u16().copied()?,
                    RequiredMental: row.columns[39].into_u16().copied()?,
                    RequiredTactical: row.columns[51].into_u16().copied()?,
                    RewardQuantity: row.columns[21].into_u8().copied()?,
                    PercentPhysicalMet: row.columns[33].into_u8().copied()?,
                    PercentMentalMet: row.columns[45].into_u8().copied()?,
                    PercentTacticalMet: row.columns[57].into_u8().copied()?,
                    PercentAllMet: row.columns[63].into_u8().copied()?,
                },
            ],
            RewardExperience: row.columns[4].into_u32().copied()?,
            RequiredSeals: row.columns[3].into_u16().copied()?,
            RequiredFlag: row.columns[0].into_u8().copied()?,
            UnlockFlag: row.columns[1].into_u8().copied()?,
            RequiredLevel: row.columns[2].into_u8().copied()?,
            PercentBase: row.columns[5].into_u8().copied()?,
            Unknown0: row.columns[6].into_u8().copied()?,
            GcArmyExpeditionType: row.columns[7].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GcArmyExpeditionSheet {
    type Item = (u32, Vec<(u16, GcArmyExpeditionRow)>);
    type IntoIter = StructuredSheetIterator<'a, GcArmyExpeditionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GcArmyExpeditionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GcArmyExpeditionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GcArmyExpeditionRow {
    pub Name: SeString,
    pub Description: SeString,
    pub ExpeditionParams: [ExpeditionParamsElement; 6],
    pub RewardExperience: u32,
    pub RequiredSeals: u16,
    pub RequiredFlag: u8,
    pub UnlockFlag: u8,
    pub RequiredLevel: u8,
    pub PercentBase: u8,
    pub Unknown0: u8,
    pub GcArmyExpeditionType: u8,
}
