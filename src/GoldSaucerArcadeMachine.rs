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
pub struct GoldSaucerArcadeMachineSheet {
    sheet: Sheet,
}
impl GoldSaucerArcadeMachineSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 2359296u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 43usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GoldSaucerArcadeMachine")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "GoldSaucerArcadeMachine", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GoldSaucerArcadeMachineRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<GoldSaucerArcadeMachineRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GoldSaucerArcadeMachineSheet {
    type Row = GoldSaucerArcadeMachineRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[27].into_u32().copied()?,
            Poor: row.columns[35].into_u32().copied()?,
            Unknown1: row.columns[15].into_u8().copied()?,
            Unknown2: row.columns[19].into_u8().copied()?,
            Unknown3: row.columns[23].into_u8().copied()?,
            Unknown4: row.columns[31].into_u8().copied()?,
            Unknown5: row.columns[28].into_u32().copied()?,
            Good: row.columns[36].into_u32().copied()?,
            Unknown6: row.columns[16].into_u8().copied()?,
            Unknown7: row.columns[20].into_u8().copied()?,
            Unknown8: row.columns[24].into_u8().copied()?,
            Unknown9: row.columns[32].into_u8().copied()?,
            Unknown10: row.columns[29].into_u32().copied()?,
            Great: row.columns[37].into_u32().copied()?,
            Unknown11: row.columns[17].into_u8().copied()?,
            Unknown12: row.columns[21].into_u8().copied()?,
            Unknown13: row.columns[25].into_u8().copied()?,
            Unknown14: row.columns[33].into_u8().copied()?,
            Unknown15: row.columns[30].into_u32().copied()?,
            Excellent: row.columns[38].into_u32().copied()?,
            Unknown16: row.columns[18].into_u8().copied()?,
            Unknown17: row.columns[22].into_u8().copied()?,
            Unknown18: row.columns[26].into_u8().copied()?,
            Unknown19: row.columns[34].into_u8().copied()?,
            Name: row.columns[39].into_string().cloned()?,
            PayoutExplanation: row.columns[40].into_string().cloned()?,
            Description: row.columns[41].into_string().cloned()?,
            TotalPayoutText: row.columns[42].into_string().cloned()?,
            FailImage: row.columns[6].into_u32().copied()?,
            Unknown24: row.columns[10].into_u32().copied()?,
            Unknown25: row.columns[4].into_u16().copied()?,
            Unknown26: row.columns[0].into_u8().copied()?,
            Timeout: row.columns[1].into_u8().copied()?,
            Unknown28: row.columns[2].into_u8().copied()?,
            Unknown29: row.columns[3].into_u8().copied()?,
            Unknown30: row.columns[5].into_u8().copied()?,
            Unknown31: row.columns[11].into_u8().copied()?,
            Unknown32: row.columns[7].into_i8().copied()?,
            Unknown33: row.columns[8].into_i8().copied()?,
            Unknown34: row.columns[9].into_i8().copied()?,
            Unknown35: row.columns[12].into_i8().copied()?,
            Unknown36: row.columns[13].into_i8().copied()?,
            Unknown37: row.columns[14].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GoldSaucerArcadeMachineSheet {
    type Item = (u32, Vec<(u16, GoldSaucerArcadeMachineRow)>);
    type IntoIter = StructuredSheetIterator<'a, GoldSaucerArcadeMachineSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GoldSaucerArcadeMachineSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GoldSaucerArcadeMachineSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GoldSaucerArcadeMachineRow {
    pub Unknown0: u32,
    pub Poor: u32,
    pub Unknown1: u8,
    pub Unknown2: u8,
    pub Unknown3: u8,
    pub Unknown4: u8,
    pub Unknown5: u32,
    pub Good: u32,
    pub Unknown6: u8,
    pub Unknown7: u8,
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub Unknown10: u32,
    pub Great: u32,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: u8,
    pub Unknown14: u8,
    pub Unknown15: u32,
    pub Excellent: u32,
    pub Unknown16: u8,
    pub Unknown17: u8,
    pub Unknown18: u8,
    pub Unknown19: u8,
    ///"Shown in the Duty List."
    pub Name: SeString,
    ///"Shown in the Duty List below Description."
    pub PayoutExplanation: SeString,
    ///"Shown in the Duty List."
    pub Description: SeString,
    ///"Shown in the Duty List if this machine has multiple rounds."
    pub TotalPayoutText: SeString,
    pub FailImage: u32,
    pub Unknown24: u32,
    pub Unknown25: u16,
    pub Unknown26: u8,
    ///"How long until the machine shuts down, in seconds."
    pub Timeout: u8,
    pub Unknown28: u8,
    pub Unknown29: u8,
    pub Unknown30: u8,
    pub Unknown31: u8,
    pub Unknown32: i8,
    pub Unknown33: i8,
    pub Unknown34: i8,
    pub Unknown35: i8,
    pub Unknown36: i8,
    pub Unknown37: i8,
}
