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
pub struct AozActionTransientSheet {
    sheet: Sheet,
}
impl AozActionTransientSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 20usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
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
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("AozActionTransient")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "AozActionTransient", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AozActionTransientRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AozActionTransientRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AozActionTransientSheet {
    type Row = AozActionTransientRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Stats: row.columns[2].into_string().cloned()?,
            Description: row.columns[3].into_string().cloned()?,
            Icon: row.columns[1].into_u32().copied()?,
            RequiredForQuest: row.columns[6].into_u32().copied()?,
            PreviousQuest: row.columns[7].into_u32().copied()?,
            Location: row.columns[5].into_u16().copied()?,
            Number: row.columns[0].into_u8().copied()?,
            LocationKey: row.columns[4].into_u8().copied()?,
            TargetsEnemy: row.columns[8].into_bool().copied()?,
            TargetsSelfOrAlly: row.columns[9].into_bool().copied()?,
            CauseSlow: row.columns[10].into_bool().copied()?,
            CausePetrify: row.columns[11].into_bool().copied()?,
            CauseParalysis: row.columns[12].into_bool().copied()?,
            CauseInterrupt: row.columns[13].into_bool().copied()?,
            CauseBlind: row.columns[14].into_bool().copied()?,
            CauseStun: row.columns[15].into_bool().copied()?,
            CauseSleep: row.columns[16].into_bool().copied()?,
            CauseBind: row.columns[17].into_bool().copied()?,
            CauseHeavy: row.columns[18].into_bool().copied()?,
            CauseDeath: row.columns[19].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AozActionTransientSheet {
    type Item = (u32, Vec<(u16, AozActionTransientRow)>);
    type IntoIter = StructuredSheetIterator<'a, AozActionTransientSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AozActionTransientSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AozActionTransientSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Icon.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AozActionTransientRow {
    pub Stats: SeString,
    pub Description: SeString,
    pub Icon: u32,
    pub RequiredForQuest: u32,
    pub PreviousQuest: u32,
    pub Location: u16,
    pub Number: u8,
    pub LocationKey: u8,
    pub TargetsEnemy: bool,
    pub TargetsSelfOrAlly: bool,
    pub CauseSlow: bool,
    pub CausePetrify: bool,
    pub CauseParalysis: bool,
    pub CauseInterrupt: bool,
    pub CauseBlind: bool,
    pub CauseStun: bool,
    pub CauseSleep: bool,
    pub CauseBind: bool,
    pub CauseHeavy: bool,
    pub CauseDeath: bool,
}
