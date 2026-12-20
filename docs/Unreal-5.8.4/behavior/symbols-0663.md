# Записи 662001–663000

[По модулям](README.md) · [Предыдущий том](symbols-0662.md) · [Следующий том](symbols-0664.md)

<a id="sym-662001"></a>

## FMidiNoteCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.h, строка 22 · prototype

```
void FMidiNoteCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0662.md#sym-661995)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-662002"></a>

## FMidiNoteCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.h, строка 24 · prototype

```
void FMidiNoteCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0662.md#sym-661996)

<a id="sym-662003"></a>

## FMidiNoteCustomization::OnGetStrings

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.h, строка 29 · prototype

```
void FMidiNoteCustomization::OnGetStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661998)

Комментарий исходника

```
Get list of all rows
```

<a id="sym-662004"></a>

## FMidiNoteCustomization::OnGetValueString

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.h, строка 32 · prototype

```
FString FMidiNoteCustomization::OnGetValueString() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661999)

Комментарий исходника

```
Gets currently selected row display string
```

<a id="sym-662005"></a>

## FMidiNoteCustomization::OnValueStringSelected

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.h, строка 34 · prototype

```
void FMidiNoteCustomization::OnValueStringSelected(const FString & SelectedString)
```

[Разбор связанной реализации](symbols-0662.md#sym-661997)

<a id="sym-662006"></a>

## SMidiNotePin::Construct

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.cpp, строка 14 · function

```
void SMidiNotePin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 14–17

```
16 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-662007"></a>

## SMidiNotePin::Tick

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.cpp, строка 19 · function

```
void SMidiNotePin::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 19–25

```
21 Вызывает SGraphPin::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
23 Если (ValueWidget.IsValid())
24   Вызывает ValueWidget->SetVisibility(IsConnected() ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-662008"></a>

## SMidiNotePin::GetDefaultValueWidget

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.cpp, строка 27 · function

```
TSharedRef<SWidget> SMidiNotePin::GetDefaultValueWidget()
```

AST · строки 27–36

```
29 Объявляет — FPropertyComboBoxArgs comboArgs;
30 Записывает в comboArgs.OnGetStrings значение FOnGetPropertyComboBoxStrings::CreateSP(this, &SMidiNotePin::OnGetStrings)
31 Записывает в comboArgs.OnGetValue значение FOnGetPropertyComboBoxValue::CreateSP(this, &SMidiNotePin::OnGetValueString)
32 Записывает в comboArgs.OnValueSelected значение FOnPropertyComboBoxValueSelected::CreateSP(this, &SMidiNotePin::OnValueSelected)
35 Возвращает PropertyCustomizationHelpers::MakePropertyComboBox(comboArgs)
```

<a id="sym-662009"></a>

## SMidiNotePin::OnGetStrings

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.cpp, строка 38 · function

```
void SMidiNotePin::OnGetStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 38–45

```
40 Цикл — for (uint8 noteNumber = Harmonix::Midi::Constants::GMinNote; noteNumber < Harmonix::Midi::Constants::GMaxNumNotes; ++noteNumber)
42   Вызывает OutStrings.Add(MakeShared<FString>(FMidiNote(noteNumber).ToEditorString()))
43   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-662010"></a>

## SMidiNotePin::OnGetValueString

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.cpp, строка 47 · function

```
FString SMidiNotePin::OnGetValueString() const
```

AST · строки 47–66

```
49 Вызывает check(GraphPinObj)
50 Вызывает check(GraphPinObj->PinType.PinSubCategoryObject == FMidiNote::StaticStruct())
54 Объявляет — FString outString = GraphPinObj->GetDefaultAsString();
56 Если (outString.StartsWith(TEXT("(")) && outString.EndsWith(TEXT(")")))
58   Записывает в outString значение outString.LeftChop(1)
59   Записывает в outString значение outString.RightChop(1)
60   Вызывает outString.Split("=", NULL, &outString)
63 Объявляет — int noteNumber = FCString::Atoi(*outString);
65 Возвращает FMidiNote(noteNumber).ToEditorString()
```

<a id="sym-662011"></a>

## SMidiNotePin::OnValueSelected

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.cpp, строка 68 · function

```
void SMidiNotePin::OnValueSelected(const FString & value)
```

AST · строки 68–99

```
70 Вызывает check(GraphPinObj)
71 Вызывает check(GraphPinObj->PinType.PinSubCategoryObject == FMidiNote::StaticStruct())
73 Объявляет — int noteNumber = FMidiNote::NoteNumberFromEditorString(value);
78 Объявляет — FName PropertyName = GET_MEMBER_NAME_CHECKED(FMidiNote, NoteNumber);
79 Объявляет — FString PinString = FString::Printf(TEXT("(%s="), *PropertyName.ToString());
80 Обновляет PinString операцией += с FString::FromInt(noteNumber)
81 Обновляет PinString операцией += с TEXT(")")
83 Объявляет — FString CurrentDefaultValue = GraphPinObj->GetDefaultAsString();
85 Если (CurrentDefaultValue != PinString)
87   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeMidiNote", "Change Midi Note"));
89   Вызывает GraphPinObj->Modify()
91   Если (PinString != GraphPinObj->GetDefaultAsString())
96     Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, PinString)
```

<a id="sym-662012"></a>

## SMidiNotePin::SLATE_BEGIN_ARGS

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.h, строка 22 · function

```
SMidiNotePin::SLATE_BEGIN_ARGS(SMidiNotePin)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-662013"></a>

## SMidiNotePin::Construct

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.h, строка 25 · prototype

```
void SMidiNotePin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0663.md#sym-662006)

<a id="sym-662014"></a>

## SMidiNotePin::Tick

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.h, строка 26 · prototype

```
void SMidiNotePin::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0663.md#sym-662007)

<a id="sym-662015"></a>

## SMidiNotePin::GetDefaultValueWidget

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.h, строка 30 · prototype

```
TSharedRef<SWidget> SMidiNotePin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0663.md#sym-662008)

Комментарий исходника

```
this override is used to display slate widget used for customization.
```

<a id="sym-662016"></a>

## SMidiNotePin::OnGetStrings

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.h, строка 33 · prototype

```
void SMidiNotePin::OnGetStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662009)

Комментарий исходника

```
Get list of all rows
```

<a id="sym-662017"></a>

## SMidiNotePin::OnGetValueString

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.h, строка 36 · prototype

```
FString SMidiNotePin::OnGetValueString() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662010)

Комментарий исходника

```
Gets currently selected row display string
```

<a id="sym-662018"></a>

## SMidiNotePin::OnValueSelected

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePin.h, строка 39 · prototype

```
void SMidiNotePin::OnValueSelected(const FString & value)
```

[Разбор связанной реализации](symbols-0663.md#sym-662011)

Комментарий исходника

```
Triggers when drop down item is selected
```

<a id="sym-662019"></a>

## FMidiNotePinFactory::CreatePin

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePinFactory.cpp, строка 8 · function

```
TSharedPtr<class SGraphPin> FMidiNotePinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 8–23

```
10 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
14 Если (InPin->PinType.PinCategory == K2Schema->PC_Struct)
16   Если (InPin->PinType.PinSubCategoryObject == FMidiNote::StaticStruct())
18     Возвращает SNew(SMidiNotePin, InPin)
22 Возвращает nullptr
```

<a id="sym-662020"></a>

## FMidiNotePinFactory::CreatePin

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/Pins/MidiNotePinFactory.h, строка 16 · prototype

```
TSharedPtr<class SGraphPin> FMidiNotePinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662019)

<a id="sym-662021"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Public/HarmonixMidiEditorModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHarmonixMidiEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-662022"></a>

## FHarmonixMidiEditorModule::StartupModule

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Public/HarmonixMidiEditorModule.h, строка 16 · prototype

```
void FHarmonixMidiEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-662023"></a>

## FHarmonixMidiEditorModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Public/HarmonixMidiEditorModule.h, строка 17 · prototype

```
void FHarmonixMidiEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0662.md#sym-661942)

<a id="sym-662024"></a>

## FHarmonixMidiEditorModule::RegisterAssetContextMenus

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Public/HarmonixMidiEditorModule.h, строка 19 · prototype

```
void FHarmonixMidiEditorModule::RegisterAssetContextMenus()
```

[Разбор связанной реализации](symbols-0662.md#sym-661941)

<a id="sym-662025"></a>

## HarmonixMidiTests::ConformMidiFileLength::AddEventsToTestMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/ConformMidiFileLengthTests.cpp, строка 30 · function

```
void HarmonixMidiTests::ConformMidiFileLength::AddEventsToTestMidiFile(UMidiFile * InMidiFile,float InFileLengthBars,int32 InNumChannels,int32 InNumTracksExcludingConductorTrack,int32 & RemovableNotes,int32 & RemoveableControlChanges,int32 & RemovablePitchAndPoly)
```

AST · строки 30–119

```
32 Объявляет — constexpr int32 DefaultNoteNumber = 60;
33 Объявляет — constexpr int32 DefaultNoteVelocity = 90;
34 Объявляет — constexpr uint8 DefaultControllerID = 69;
35 Объявляет — constexpr uint8 DefaultControlValue = 120;
36 Объявляет — constexpr uint8 DefaultPitchBendValueLSB = 64;
37 Объявляет — constexpr uint8 DefaultPitchBendValueMSB = 120;
38 Объявляет — constexpr uint8 DefaultPolyPressNoteNumber = 62;
39 Объявляет — constexpr uint8 DefaultPolyPresValue = 127;
42 Объявляет — const FSongMaps* SongMaps = InMidiFile->GetSongMaps();
44 Записывает в RemovableNotes значение 0
45 Записывает в RemoveableControlChanges значение 0
46 Записывает в RemovablePitchAndPoly значение 0
49 Цикл — for (int32 TrackIndex = 1; TrackIndex < (InNumTracksExcludingConductorTrack + 1); ++TrackIndex)
51   Объявляет — FMidiTrack* CurrentTrack = InMidiFile->GetTrack(TrackIndex);
52   Цикл — for (int32 Channel = 0; Channel < InNumChannels; ++Channel)
54     Цикл — for (int32 Bar = 0; Bar < FMath::FloorToInt32(InFileLengthBars); ++Bar)
56       Объявляет — int32 DestinationTick = SongMaps->BarBeatTickIncludingCountInToTick(Bar, 1, 0);
57       Объявляет — int32 Duration = SongMaps->SubdivisionToMidiTicks(EMidiClockSubdivisionQuantization::Beat, DestinationTick) - 1;
58       Вызывает AddNoteOnNoteOffPairToFile(InMidiFile, DefaultNoteNumber, DefaultNoteVelocity, TrackIndex, Channel, DestinationTick, Duration)
62       Если (Bar % 2 == 0)
65         Вызывает AddCCEventToFile(InMidiFile, DefaultControllerID, DefaultNoteNumber, TrackIndex, Channel, DestinationTick)
67         Если (Channel == 0)
69           Вызывает AddTextEventToFile(InMidiFile, TEXT("TextInMidiFile"), TrackIndex, DestinationTick)
72       Иначе
75         Вызывает AddPitchEventToFile(InMidiFile, DefaultPitchBendValueLSB, DefaultPitchBendValueMSB, TrackIndex, Channel, DestinationTick)
77         Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue, TrackIndex, Channel, DestinationTick)
81     Если (InFileLengthBars != (int32)InFileLengthBars)
83       Объявляет — int32 DestinationTick = SongMaps->FractionalBarIncludingCountInToTick(InFileLengthBars);
84       Объявляет — int32 Duration = SongMaps->SubdivisionToMidiTicks(EMidiClockSubdivisionQuantization::Beat, DestinationTick) - 1;
85       Объявляет — int32 NoteDestinationTick = DestinationTick - (Duration + 1);
86       Операция — DestinationTick--
89       Вызывает AddNoteOnNoteOffPairToFile(InMidiFile, DefaultNoteNumber, DefaultNoteVelocity, TrackIndex, Channel, NoteDestinationTick, Duration)
90       Операция — RemovableNotes++
94       Вызывает AddCCEventToFile(InMidiFile, DefaultControllerID, DefaultControlValue, TrackIndex, Channel, DestinationTick)
95       Операция — RemoveableControlChanges++
96       Вызывает AddCCEventToFile(InMidiFile, DefaultControllerID, DefaultControlValue + 1, TrackIndex, Channel, DestinationTick)
100       Вызывает AddPitchEventToFile(InMidiFile, DefaultPitchBendValueLSB, DefaultPitchBendValueMSB, TrackIndex, Channel, DestinationTick)
101       Вызывает AddPitchEventToFile(InMidiFile, DefaultPitchBendValueLSB + 1, DefaultPitchBendValueMSB + 1, TrackIndex, Channel, DestinationTick)
102       Обновляет RemovablePitchAndPoly операцией += с 2
103       Вызывает AddPitchEventToFile(InMidiFile, DefaultPitchBendValueLSB - 1, DefaultPitchBendValueMSB - 1, TrackIndex, Channel, DestinationTick)
107       Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue, TrackIndex, Channel, DestinationTick)
108       Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue - 1, TrackIndex, Channel, DestinationTick)
109       Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue - 2, TrackIndex, Channel, DestinationTick)
110       Обновляет RemovablePitchAndPoly операцией += с 3
111       Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue + 1, TrackIndex, Channel, DestinationTick)
114   Вызывает InMidiFile->GetTrack(TrackIndex)->Sort()
118 Вызывает InMidiFile->ScanTracksForSongLengthChange()
```

<a id="sym-662026"></a>

## HarmonixMidiTests::ConformMidiFileLength::ContainsExcessiveEventsAtLastEventTick

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/ConformMidiFileLengthTests.cpp, строка 128 · function

```
bool HarmonixMidiTests::ConformMidiFileLength::ContainsExcessiveEventsAtLastEventTick(UMidiFile * ConformedMidiFile)
```

AST · строки 128–194

```
130 Объявляет — int32 ConformedLastEventTick = ConformedMidiFile->GetLastEventTick();
132 Перебор — for (FMidiTrack& Track : ConformedMidiFile->GetTracks())
134   Объявляет — const FMidiEventList& Events = Track.GetEvents();
136   Цикл — for (int EventIndex = Events.Num() - 1; EventIndex >= 0 && Events[EventIndex].GetTick() == ConformedLastEventTick; --EventIndex)
138     Объявляет — using namespace Harmonix::Midi::Constants;
140     Объявляет — const FMidiEvent& Event = Events[EventIndex];
141     Объявляет — const FMidiMsg& Msg = Event.GetMsg();
143     Если (Msg.IsStd())
145       Объявляет — uint8 MsgType = Msg.GetStdStatusType();
148       Если (MsgType == GNoteOff)
150         Цикл — for (int32 i = EventIndex - 1; i > 0 && Events[i].GetTick() == ConformedLastEventTick; --i)
153           Если (Events[i].GetMsg().IsNoteOn() && Events[i].GetMsg().GetStdData1() == Msg.GetStdData1())
155             Возвращает true
161       Иначе
161         Если (MsgType == GChanPres || MsgType == GPitch || MsgType == GProgram)
164           Цикл — for (int32 i = EventIndex - 1; i >= 0 && Events[i].GetTick() == ConformedLastEventTick; --i)
166             Если (Events[i].GetMsg().IsStd() && Events[i].GetMsg().Status == Msg.Status)
169               Возвращает true
175         Иначе
175           Если (MsgType == GControl || MsgType == GPolyPres)
177             Цикл — for (int32 i = EventIndex - 1; i >= 0 && Events[i].GetTick() == ConformedLastEventTick; --i)
181               Если (Events[i].GetMsg().IsStd() && Events[i].GetMsg().GetStdStatus() == Msg.GetStdStatus() && Events[i].GetMsg().Data1 == Msg.Data1)
185                 Возвращает true
193 Возвращает false
```

<a id="sym-662027"></a>

## HarmonixMidiTests::ConformMidiFileLength::FTestConformMidiFileLength::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/ConformMidiFileLengthTests.cpp, строка 200 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestConformMidiFileLength,"Harmonix.Midi.ConformMidiFileLength",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::ConformMidiFileLength::FTestConformMidiFileLength::RunTest(const FString &)
```

AST · строки 200–292

```
203 Объявляет — constexpr float FileLengthBars = 5.5f;
204 Объявляет — constexpr int32 NumChannels = 2;
205 Объявляет — constexpr int32 NumTracksIncludingConductor = 4;
206 Объявляет — constexpr int32 NumTracksExcludingConductor = NumTracksIncludingConductor - 1;
207 Объявляет — constexpr int32 TimeSigNum5 = 5;
208 Объявляет — constexpr int32 TimeSigDenum8 = 8;
209 Объявляет — constexpr int32 TimeSigNum4 = 4;
210 Объявляет — constexpr int32 TimeSigDenum4 = 4;
211 Объявляет — constexpr int32 Tempo = 120;
215 Вызывает AddExpectedMessage(TEXT("QuantizeLengthToNearestPerfectSubdivision: Asked to Quantize file length DOWN, but that would result in a zero length midi file. NOT ALLOWED! Skipping quantization!"), ELogVerbosity::Warning)
216 Объявляет — constexpr float FileLength0Bar = 0.0;
217 Объявляет — UMidiFile* MidiFile = CreateAndInitializaMidiFile(FileLength0Bar, NumTracksIncludingConductor, TimeSigNum4, TimeSigDenum4, Tempo, true);
218 Объявляет — FSongLengthData PreQuantizeLengthData = MidiFile->GetSongMaps()->GetSongLengthData();
219 Вызывает MidiFile->QuantizeLengthToSubdivision(EMidiFileQuantizeDirection::Down, EMidiClockSubdivisionQuantization::Bar)
220 Объявляет — FSongLengthData PostQuantizeLengthData = MidiFile->GetSongMaps()->GetSongLengthData();
222 Объявляет — int32 ExpectedLengthTickPostQuantize = 1;
223 Объявляет — int32 ExpectedLastTickPostQuantize = 0;
225 Вызывает UTEST_TRUE("Last ticks are correct pre/post quantization.", PreQuantizeLengthData.LastTick == 0 && PostQuantizeLengthData.LastTick == ExpectedLastTickPostQuantize)
229 Вызывает UTEST_TRUE("Length ticks are correct pre/post quantization.", PreQuantizeLengthData.LengthTicks == 1 && PostQuantizeLengthData.LengthTicks == ExpectedLengthTickPostQuantize)
234 Записывает в PreQuantizeLengthData значение MidiFile->GetSongMaps()->GetSongLengthData()
235 Вызывает MidiFile->QuantizeLengthToSubdivision(EMidiFileQuantizeDirection::Nearest, EMidiClockSubdivisionQuantization::Bar)
236 Записывает в PostQuantizeLengthData значение MidiFile->GetSongMaps()->GetSongLengthData()
238 Записывает в ExpectedLengthTickPostQuantize значение (MidiFile->GetSongMaps()->GetTicksPerQuarterNote() * 4)
239 Записывает в ExpectedLastTickPostQuantize значение ExpectedLengthTickPostQuantize - 1
241 Вызывает UTEST_TRUE("Last ticks are correct pre/post quantization.", PreQuantizeLengthData.LastTick == 0 && PostQuantizeLengthData.LastTick == ExpectedLastTickPostQuantize)
245 Вызывает UTEST_TRUE("Length ticks are correct pre/post quantization.", PreQuantizeLengthData.LengthTicks == 1 && PostQuantizeLengthData.LengthTicks == ExpectedLengthTickPostQuantize)
250 Записывает в MidiFile значение CreateAndInitializaMidiFile(FileLength0Bar, NumTracksIncludingConductor, TimeSigNum4, TimeSigDenum4, Tempo, true)
251 Записывает в PreQuantizeLengthData значение MidiFile->GetSongMaps()->GetSongLengthData()
252 Вызывает MidiFile->QuantizeLengthToSubdivision(EMidiFileQuantizeDirection::Up, EMidiClockSubdivisionQuantization::Bar)
253 Записывает в PostQuantizeLengthData значение MidiFile->GetSongMaps()->GetSongLengthData()
255 Записывает в ExpectedLengthTickPostQuantize значение (MidiFile->GetSongMaps()->GetTicksPerQuarterNote() * 4)
256 Записывает в ExpectedLastTickPostQuantize значение ExpectedLengthTickPostQuantize - 1
258 Вызывает UTEST_TRUE("Last ticks are correct pre/post quantization.", PreQuantizeLengthData.LastTick == 0 && PostQuantizeLengthData.LastTick == ExpectedLastTickPostQuantize)
262 Вызывает UTEST_TRUE("Length ticks are correct pre/post quantization.", PreQuantizeLengthData.LengthTicks == 1 && PostQuantizeLengthData.LengthTicks == ExpectedLengthTickPostQuantize)
267 Объявляет — constexpr float TestFileLengthNearest = 5.25;
268 Записывает в MidiFile значение CreateAndInitializaMidiFile(TestFileLengthNearest, NumTracksIncludingConductor, TimeSigNum5, TimeSigDenum8, Tempo, true)
270 Объявляет — int32 RemoveableNotes = 0;
271 Объявляет — int32 RemoveablePicthAndPoly = 0;
272 Объявляет — int32 RemoveableControl = 0;
273 Вызывает AddEventsToTestMidiFile(MidiFile, TestFileLengthNearest, NumChannels, NumTracksExcludingConductor, RemoveableNotes, RemoveableControl, RemoveablePicthAndPoly)
274 Записывает в PreQuantizeLengthData значение MidiFile->GetSongMaps()->GetSongLengthData()
275 Вызывает MidiFile->QuantizeLengthToSubdivision(EMidiFileQuantizeDirection::Down, EMidiClockSubdivisionQuantization::Bar)
276 Записывает в PostQuantizeLengthData значение MidiFile->GetSongMaps()->GetSongLengthData()
278 Записывает в ExpectedLengthTickPostQuantize значение ((MidiFile->GetSongMaps()->GetTicksPerQuarterNote() / 2) * 5) * 5
279 Записывает в ExpectedLastTickPostQuantize значение ExpectedLengthTickPostQuantize - 1
281 Вызывает UTEST_TRUE("Last ticks are correct pre/post quantization.", PreQuantizeLengthData.LastTick == ((((MidiFile->GetSongMaps()->GetTicksPerQuarterNote() / 2) * 5) * TestFileLengthNearest) - 1) && PostQuantizeLengthData.LastTick == ExpectedLastTickPostQuantize)
285 Вызывает UTEST_TRUE("Length ticks are corrent pre/post quantization.", PreQuantizeLengthData.LengthTicks == (((MidiFile->GetSongMaps()->GetTicksPerQuarterNote() / 2) * 5) * TestFileLengthNearest) && PostQuantizeLengthData.LengthTicks == ExpectedLengthTickPostQuantize)
289 Вызывает UTEST_FALSE("No excessive events on conformed last tick.", ContainsExcessiveEventsAtLastEventTick(MidiFile))
291 Возвращает true
```

<a id="sym-662028"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiFileImportExportTests.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMIDITest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-662029"></a>

## HarmonixMidiTests::ImportExportTests::AddEventsToTestMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiFileImportExportTests.cpp, строка 36 · function

```
void HarmonixMidiTests::ImportExportTests::AddEventsToTestMidiFile(UMidiFile * InMidiFile,int32 InNumTracksExcludingConductorTrack,int32 InNumChannels,float InFileLengthBars)
```

AST · строки 36–106

```
38 Объявляет — constexpr int32 DefaultNoteNumber = 60;
39 Объявляет — constexpr int32 DefaultNoteVelocity = 90;
40 Объявляет — constexpr uint8 DefaultControllerID = 69;
41 Объявляет — constexpr uint8 DefaultControlValue = 127;
42 Объявляет — constexpr uint8 DefaultPitchBendValueLSB = 64;
43 Объявляет — constexpr uint8 DefaultPitchBendValueMSB = 127;
44 Объявляет — constexpr uint8 DefaultPolyPressNoteNumber = 62;
45 Объявляет — constexpr uint8 DefaultPolyPresValue = 127;
48 Объявляет — const FSongMaps* SongMaps = InMidiFile->GetSongMaps();
51 Цикл — for (int32 TrackIndex = 1; TrackIndex < (InNumTracksExcludingConductorTrack + 1); ++TrackIndex)
53   Объявляет — FMidiTrack* CurrentTrack = InMidiFile->GetTrack(TrackIndex);
54   Цикл — for (int32 Channel = 0; Channel < InNumChannels; ++Channel)
56     Цикл — for (int32 Bar = 0; Bar < FMath::CeilToInt32(InFileLengthBars); ++Bar)
58       Объявляет — int32 DestinationTick = SongMaps->BarBeatTickIncludingCountInToTick(Bar, 1, 0);
59       Объявляет — int32 Duration = SongMaps->SubdivisionToMidiTicks(EMidiClockSubdivisionQuantization::Beat, DestinationTick) - 1;
60       Вызывает AddNoteOnNoteOffPairToFile(InMidiFile, DefaultNoteNumber, DefaultNoteVelocity, TrackIndex, Channel, DestinationTick, Duration)
64       Если (Bar % 2 == 0)
67         Вызывает AddCCEventToFile(InMidiFile, DefaultControllerID, DefaultNoteNumber, TrackIndex, Channel, DestinationTick)
69         Вызывает AddTextEventToFile(InMidiFile, TEXT("TextInMidiFile"), TrackIndex, DestinationTick)
71       Иначе
74         Вызывает AddPitchEventToFile(InMidiFile, DefaultPitchBendValueLSB, DefaultPitchBendValueMSB, TrackIndex, Channel, DestinationTick)
76         Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue, TrackIndex, Channel, DestinationTick)
80     Если (InFileLengthBars != (int32)InFileLengthBars)
82       Объявляет — int32 DestinationTick = SongMaps->FractionalBarIncludingCountInToTick(InFileLengthBars) - 1;
83       Объявляет — int32 Duration = SongMaps->SubdivisionToMidiTicks(EMidiClockSubdivisionQuantization::Beat, DestinationTick) - 1;
84       Объявляет — int32 NoteDestinationTick = DestinationTick - (Duration + 1);
87       Вызывает AddNoteOnNoteOffPairToFile(InMidiFile, DefaultNoteNumber, DefaultNoteVelocity, TrackIndex, Channel, NoteDestinationTick, Duration)
89       Вызывает AddCCEventToFile(InMidiFile, DefaultControllerID, DefaultControlValue, TrackIndex, Channel, DestinationTick)
90       Вызывает AddCCEventToFile(InMidiFile, DefaultControllerID, DefaultControlValue + 1, TrackIndex, Channel, DestinationTick)
93       Вызывает AddPitchEventToFile(InMidiFile, DefaultPitchBendValueLSB, DefaultPitchBendValueMSB, TrackIndex, Channel, DestinationTick)
94       Вызывает AddPitchEventToFile(InMidiFile, DefaultPitchBendValueLSB + 1, DefaultPitchBendValueMSB + 1, TrackIndex, Channel, DestinationTick)
97       Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue, TrackIndex, Channel, DestinationTick)
98       Вызывает AddPolyPresEventToFile(InMidiFile, DefaultPolyPressNoteNumber, DefaultPolyPresValue + 1, TrackIndex, Channel, DestinationTick)
101   Вызывает InMidiFile->GetTrack(TrackIndex)->Sort()
105 Вызывает InMidiFile->ScanTracksForSongLengthChange()
```

<a id="sym-662030"></a>

## HarmonixMidiTests::ImportExportTests::FTestMidiFileImportExport::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiFileImportExportTests.cpp, строка 112 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestMidiFileImportExport,"Harmonix.Midi.MidiFile.ImportExport",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::ImportExportTests::FTestMidiFileImportExport::RunTest(const FString &)
```

AST · строки 112–142

```
115 Объявляет — const float FileLengthBars = 5.5f;
116 Объявляет — const int32 NumChannels = 2;
117 Объявляет — const int32 NumTracksIncludingConductorTrack = 4;
118 Объявляет — const int32 NumTracksExcludingConductorTrack = NumTracksIncludingConductorTrack - 1;
119 Объявляет — const int32 TimeSigNum6 = 6;
120 Объявляет — const int32 TimeSigDenum8 = 8;
121 Объявляет — const int32 TimeSigNum4 = 4;
122 Объявляет — const int32 TimeSigDenum4 = 4;
123 Объявляет — const int32 Tempo = 120;
126 Объявляет — UMidiFile* GeneratedMidiFile = CreateAndInitializaMidiFile(FileLengthBars, NumTracksIncludingConductorTrack, TimeSigNum4, TimeSigDenum4, Tempo, true);
128 Вызывает AddEventsToTestMidiFile(GeneratedMidiFile, NumTracksExcludingConductorTrack, NumChannels, FileLengthBars)
130 Объявляет — TArray<uint8> StdMidiFileBytes;
131 Объявляет — TSharedPtr<FMemoryWriter> StdMidiFileOut = MakeShared<FMemoryWriter>(StdMidiFileBytes, true);
132 Вызывает GeneratedMidiFile->SaveStdMidiFile(StdMidiFileOut)
134 Объявляет — UMidiFile* ReimportedMidiFile = NewObject<UMidiFile>();
135 Объявляет — TSharedPtr<FMemoryReader> StdMidiFileIn = MakeShared<FMemoryReader>(StdMidiFileBytes, true);
136 Вызывает ReimportedMidiFile->LoadStdMidiFile(StdMidiFileIn, TEXT("InMemoryMidiFile"))
141 Возвращает true
```

<a id="sym-662031"></a>

## HarmonixMidiTests::ImportExportTests::FTestMidiFileMalformed::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiFileImportExportTests.cpp, строка 150 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestMidiFileMalformed,"Harmonix.Midi.MidiFile.MalformedDataHandling",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::ImportExportTests::FTestMidiFileMalformed::RunTest(const FString &)
```

AST · строки 150–402

```
153 Объявляет — const float FileLengthBars = 5.5f;
154 Объявляет — const int32 NumChannels = 2;
155 Объявляет — const int32 NumTracksIncludingConductorTrack = 4;
156 Объявляет — const int32 NumTracksExcludingConductorTrack = NumTracksIncludingConductorTrack - 1;
157 Объявляет — const int32 TimeSigNum6 = 6;
158 Объявляет — const int32 TimeSigDenum8 = 8;
159 Объявляет — const int32 TimeSigNum4 = 4;
160 Объявляет — const int32 TimeSigDenum4 = 4;
161 Объявляет — const int32 Tempo = 120;
164 Объявляет — UMidiFile* GeneratedMidiFile = CreateAndInitializaMidiFile(FileLengthBars, NumTracksIncludingConductorTrack, TimeSigNum4, TimeSigDenum4, Tempo, true);
166 Вызывает AddEventsToTestMidiFile(GeneratedMidiFile, NumTracksExcludingConductorTrack, NumChannels, FileLengthBars)
168 Объявляет — TArray<uint8> StdMidiFileBytes;
169 Объявляет — TSharedPtr<FMemoryWriter> StdMidiFileOut = MakeShared<FMemoryWriter>(StdMidiFileBytes, true);
170 Вызывает GeneratedMidiFile->SaveStdMidiFile(StdMidiFileOut)
173 Объявляет — UMidiFile* ReimportedMidiFile = NewObject<UMidiFile>();
174 Объявляет — TArray<uint8> FutzedMidiFileBytes = StdMidiFileBytes;
175 Объявляет — TSharedPtr<FMemoryReader> FutzedMidiFileIn = MakeShared<FMemoryReader>(FutzedMidiFileBytes, true);
176 Объявляет — FMemoryWriter FutzedMidiFileOut(FutzedMidiFileBytes, true);
177 Вызывает FutzedMidiFileOut.SetByteSwapping(true)
179 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI import failed"))
180 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Found invalid MIDI status byte"))
181 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Finding events on track passed track data block!"))
182 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI file header is corrupt"))
183 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Only type 0 or 1 MIDI files are supported"))
184 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Format 0 file expected only one track"))
185 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI file has no tracks"))
186 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI file uses SMPTE time division."))
187 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI file Ticks Per Quarter Note is not rational"))
188 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI track header for track 0 is corrupt"))
189 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI track data length exceeds maximum length!"))
190 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI track 0 data length as recorded in the header exceeds the amount of data in the file!"))
191 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("MIDI track 0 ... Track data underrun"))
192 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Found invalid MIDI status byte"))
193 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Unsupported MIDI tempo encountered"))
194 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Failed to add tempo to Track"))
195 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Time signature 0/1 at 1:1.000 has invalid numerator"))
196 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Time signature at 1:1.000 has invalid denominator"))
197 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Cannot parse meta event"))
198 Вызывает ADD_EXPECTED_MIDI_ERROR(TEXT("Cannot parse system event"))
202 Записывает в FutzedMidiFileBytes[1] значение 0xFF
203 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
204 Вызывает TestTrue(TEXT("Currupt Midi file header ID appropriately failed."), ReimportedMidiFile->IsEmpty())
209 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
210 Вызывает FutzedMidiFileIn->Seek(0)
211 Записывает в FutzedMidiFileBytes[4] значение 0xFF
212 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
213 Вызывает TestTrue(TEXT("Currupt Midi file header SIZE appropriately failed."), ReimportedMidiFile->IsEmpty())
218 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
219 Вызывает FutzedMidiFileIn->Seek(0)
220 Вызывает FutzedMidiFileOut.Seek(8)
221 Объявляет — int16 BadFormat = 0x7EEF;
222 Операция — FutzedMidiFileOut << BadFormat
223 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
224 Вызывает TestTrue(TEXT("Currupt Midi file format failed."), ReimportedMidiFile->IsEmpty())
229 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
230 Вызывает FutzedMidiFileIn->Seek(0)
231 Вызывает FutzedMidiFileOut.Seek(8)
232 Объявляет — int16 Format = 0;
233 Объявляет — int16 TrackNum = 3;
234 Операция — FutzedMidiFileOut << Format
235 Операция — FutzedMidiFileOut << TrackNum
236 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
237 Вызывает TestTrue(TEXT("Currupt Midi file: Wrong number of tracks!"), ReimportedMidiFile->IsEmpty())
242 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
243 Вызывает FutzedMidiFileIn->Seek(0)
244 Вызывает FutzedMidiFileOut.Seek(8)
245 Объявляет — int16 Format = 1;
246 Объявляет — int16 TrackNum = -1;
247 Операция — FutzedMidiFileOut << Format
248 Операция — FutzedMidiFileOut << TrackNum
249 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
250 Вызывает TestTrue(TEXT("Currupt Midi file: Wrong number of tracks!"), ReimportedMidiFile->IsEmpty())
255 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
256 Вызывает FutzedMidiFileIn->Seek(0)
257 Вызывает FutzedMidiFileOut.Seek(12)
258 Объявляет — uint16 TPQ = 0x8000;
259 Операция — FutzedMidiFileOut << TPQ
260 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
261 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Ticks Per Quarter Note. File is SMPTE!"), ReimportedMidiFile->IsEmpty())
266 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
267 Вызывает FutzedMidiFileIn->Seek(0)
268 Вызывает FutzedMidiFileOut.Seek(12)
269 Объявляет — uint16 TPQ = 481;
270 Операция — FutzedMidiFileOut << TPQ
271 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
272 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Ticks Per Quarter Note. Not evenly divisible by 48!"), ReimportedMidiFile->IsEmpty())
277 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
278 Вызывает FutzedMidiFileIn->Seek(0)
279 Записывает в FutzedMidiFileBytes[14] значение 'Z'
280 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
281 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Track Header ID!"), ReimportedMidiFile->IsEmpty())
286 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
287 Вызывает FutzedMidiFileIn->Seek(0)
288 Вызывает FutzedMidiFileOut.Seek(18)
289 Объявляет — int32 TrackDataSize = std::numeric_limits<int32>::max();
290 Операция — FutzedMidiFileOut << TrackDataSize
291 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
292 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Track Header SIZE!"), ReimportedMidiFile->IsEmpty())
297 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
298 Вызывает FutzedMidiFileIn->Seek(0)
299 Вызывает FutzedMidiFileOut.Seek(18)
300 Объявляет — int32 TrackDataSize = StdMidiFileBytes.Num();
301 Операция — FutzedMidiFileOut << TrackDataSize
302 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
303 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Track Header SIZE!"), ReimportedMidiFile->IsEmpty())
308 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
309 Вызывает FutzedMidiFileIn->Seek(0)
310 Вызывает FutzedMidiFileOut.Seek(18)
311 Объявляет — int32 TrackDataSize = 15;
312 Операция — FutzedMidiFileOut << TrackDataSize
313 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
314 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Track Header SIZE!"), ReimportedMidiFile->IsEmpty())
319 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
320 Вызывает FutzedMidiFileIn->Seek(0)
321 Вызывает FutzedMidiFileOut.Seek(25)
322 Объявляет — uint32 StringLength = 0;
323 Вызывает Midi::VarLenNumber::Write(FutzedMidiFileOut, StringLength)
324 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
325 Вызывает TestTrue(TEXT("Currupt Midi file: Bad string length (zero)!"), ReimportedMidiFile->IsEmpty())
327 Цикл — for (int i = 1; i < 30; ++i)
329   Если (i == 9 || i == 13 || i == 16 || i == 24)
333     Переходит к следующей итерации — continue;
336   Вызывает UE_LOGF(LogMIDITest, Log, "Testing string length %d...", i)
337   Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
338   Вызывает FutzedMidiFileIn->Seek(0)
339   Вызывает FutzedMidiFileOut.Seek(25)
340   Записывает в StringLength значение i
341   Вызывает Midi::VarLenNumber::Write(FutzedMidiFileOut, StringLength)
342   Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
343   Вызывает TestTrue(*FString::Format(TEXT("Currupt Midi file: Bad string length {0}!"), {i}), ReimportedMidiFile->IsEmpty())
349 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
350 Вызывает FutzedMidiFileIn->Seek(0)
351 Записывает в FutzedMidiFileBytes[39] значение 0
352 Записывает в FutzedMidiFileBytes[40] значение 0
353 Записывает в FutzedMidiFileBytes[41] значение 0
354 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
355 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Tempo 0!"), ReimportedMidiFile->IsEmpty())
357 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
358 Вызывает FutzedMidiFileIn->Seek(0)
359 Записывает в FutzedMidiFileBytes[39] значение 0
360 Записывает в FutzedMidiFileBytes[40] значение 0
361 Записывает в FutzedMidiFileBytes[41] значение 1
362 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
363 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Tempo 1!"), ReimportedMidiFile->IsEmpty())
368 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
369 Вызывает FutzedMidiFileIn->Seek(0)
370 Записывает в FutzedMidiFileBytes[46] значение 0
371 Записывает в FutzedMidiFileBytes[47] значение 0
372 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
373 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Time Signature 0!"), ReimportedMidiFile->IsEmpty())
375 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
376 Вызывает FutzedMidiFileIn->Seek(0)
377 Записывает в FutzedMidiFileBytes[46] значение 127
378 Записывает в FutzedMidiFileBytes[47] значение 127
379 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
380 Вызывает TestTrue(TEXT("Currupt Midi file: Bad Time Signature 1!"), ReimportedMidiFile->IsEmpty())
385 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
386 Вызывает FutzedMidiFileIn->Seek(0)
387 Записывает в FutzedMidiFileBytes[24] значение 0x10
388 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
389 Вызывает TestTrue(TEXT("Currupt Midi file: unsupported meta event type!"), ReimportedMidiFile->IsEmpty())
394 Записывает в FutzedMidiFileBytes значение StdMidiFileBytes
395 Вызывает FutzedMidiFileIn->Seek(0)
396 Записывает в FutzedMidiFileBytes[23] значение 0xf3
397 Вызывает ReimportedMidiFile->LoadStdMidiFile(FutzedMidiFileIn, TEXT("InMemoryMidiFile"), Harmonix::Midi::Constants::GTicksPerQuarterNoteInt, Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8, false)
398 Вызывает TestTrue(TEXT("Currupt Midi file: unsupported system status!"), ReimportedMidiFile->IsEmpty())
401 Возвращает true
```

<a id="sym-662032"></a>

## Harmonix::Testing::Utility::MidiTestUtility::CreateAndInitializaMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.cpp, строка 6 · function

```
UMidiFile * Harmonix::Testing::Utility::MidiTestUtility::CreateAndInitializaMidiFile(float FileLengthBars,int32 InNumTracksIncludingConductor,int32 InTimeSigNum,int32 InTimeSigDenom,int32 InTempo,bool PutTextEventOnLastTick)
```

AST · строки 6–53

```
8 Объявляет — UMidiFile* TheMidiFile = NewObject<UMidiFile>();
11 Объявляет — constexpr int32 DefaultNoteNumber = 60;
12 Объявляет — constexpr int32 DefaultNoteVelocity = 90;
13 Объявляет — constexpr uint8 DefaultControllerID = 69;
14 Объявляет — constexpr uint8 DefaultControlValue = 127;
15 Объявляет — constexpr uint8 DefaultPitchBendValueLSB = 64;
16 Объявляет — constexpr uint8 DefaultPitchBendValueMSB = 127;
17 Объявляет — constexpr uint8 DefaultPolyPresValue = 127;
20 Вызывает TheMidiFile->GetSongMaps()->AddTempoInfoPoint(Midi::Constants::BPMToMidiTempo(InTempo), 0)
21 Вызывает TheMidiFile->GetSongMaps()->AddTimeSignatureAtBarIncludingCountIn(0, InTimeSigNum, InTimeSigDenom)
26 Вызывает TheMidiFile->BuildConductorTrack()
29 Объявляет — int32 TickLength = TheMidiFile->GetSongMaps()->FractionalBarIncludingCountInToTick(FileLengthBars);
30 Если (TickLength <= 0)
33   Записывает в TickLength значение 1
37 Цикл — for (int32 Track = 1; Track < InNumTracksIncludingConductor; ++Track)
40   Объявляет — FMidiTrack* TheNewTrack = TheMidiFile->AddTrack(FString::Printf(TEXT("TestMidiTrack%i"), Track));
41   Если (TheNewTrack && PutTextEventOnLastTick)
43     Объявляет — uint16 TextIndex = TheNewTrack->AddText(FString::Printf(TEXT("TheEndOfTrack%i"),Track));
44     Объявляет — FMidiEvent TextEventAtTheEnd(TickLength - 1, FMidiMsg::CreateText(TextIndex, Midi::Constants::GMeta_Text));
45     Вызывает TheNewTrack->AddEvent(TextEventAtTheEnd)
50 Вызывает TheMidiFile->ConformToLength(TickLength)
52 Возвращает TheMidiFile
```

<a id="sym-662033"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddNoteOnNoteOffPairToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.cpp, строка 55 · function

```
void Harmonix::Testing::Utility::MidiTestUtility::AddNoteOnNoteOffPairToFile(UMidiFile * InFile,int32 InNoteNumber,int32 InNoteVelocity,int32 InTrackIndex,int32 InChannel,int32 AtTick,int32 DurationTicks)
```

AST · строки 55–72

```
57 Если (InTrackIndex >= InFile->GetTracks().Num() || InTrackIndex <= 0)
59   Вызывает UE_LOGF(LogMIDI, Error, "AddNoteOnNoteOffPairToFile: Bad Track Index: %d", InTrackIndex)
60   Завершает вызов без значения
63 Объявляет — FMidiTrack* CurrentTrack = InFile->GetTrack(InTrackIndex);
65 Объявляет — FMidiEvent CurrentNoteOnEvent(AtTick, FMidiMsg::CreateNoteOn(InChannel, InNoteNumber, InNoteVelocity));
68 Объявляет — FMidiEvent CurrentNoteOffEvent(AtTick + DurationTicks, FMidiMsg::CreateNoteOff(InChannel, InNoteNumber));
70 Вызывает CurrentTrack->AddEvent(CurrentNoteOnEvent)
71 Вызывает CurrentTrack->AddEvent(CurrentNoteOffEvent)
```

<a id="sym-662034"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddCCEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.cpp, строка 74 · function

```
void Harmonix::Testing::Utility::MidiTestUtility::AddCCEventToFile(UMidiFile * InFile,uint8 InControllerID,uint8 InControlValue,int32 InTrackIndex,int32 InChannel,int32 AtTick)
```

AST · строки 74–86

```
76 Если (InTrackIndex >= InFile->GetTracks().Num() || InTrackIndex <= 0)
78   Вызывает UE_LOGF(LogMIDI, Error, "AddCCEventToFile: Bad Track Index: %d", InTrackIndex)
79   Завершает вызов без значения
82 Объявляет — FMidiTrack* CurrentTrack = InFile->GetTrack(InTrackIndex);
83 Объявляет — FMidiEvent CurrentCCEvent(AtTick, FMidiMsg(Midi::Constants::GControl | InChannel, InControllerID, InControlValue));
85 Вызывает CurrentTrack->AddEvent(CurrentCCEvent)
```

<a id="sym-662035"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddTextEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.cpp, строка 88 · function

```
void Harmonix::Testing::Utility::MidiTestUtility::AddTextEventToFile(UMidiFile * InFile,FString InText,int32 InTrackIndex,int32 AtTick)
```

AST · строки 88–100

```
90 Если (InTrackIndex >= InFile->GetTracks().Num() || InTrackIndex <= 0)
92   Вызывает UE_LOGF(LogMIDI, Error, "AddTextEventToFile: Bad Track Index: %d", InTrackIndex)
93   Завершает вызов без значения
96 Объявляет — FMidiTrack* CurrentTrack = InFile->GetTrack(InTrackIndex);
97 Объявляет — uint16 TextIndex = CurrentTrack->AddText(InText);
98 Объявляет — FMidiEvent CurrentTextEvent(AtTick, FMidiMsg::CreateText(TextIndex, Midi::Constants::GMeta_Text));
99 Вызывает CurrentTrack->AddEvent(CurrentTextEvent)
```

<a id="sym-662036"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddPitchEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.cpp, строка 102 · function

```
void Harmonix::Testing::Utility::MidiTestUtility::AddPitchEventToFile(UMidiFile * InFile,uint8 InPitchValueLSB,uint8 InPitchValueMSB,int32 InTrackIndex,int32 InChannel,int32 AtTick)
```

AST · строки 102–114

```
104 Если (InTrackIndex >= InFile->GetTracks().Num() || InTrackIndex <= 0)
106   Вызывает UE_LOGF(LogMIDI, Error, "AddPitchEventToFile: Bad Track Index: %d", InTrackIndex)
107   Завершает вызов без значения
110 Объявляет — FMidiTrack* CurrentTrack = InFile->GetTrack(InTrackIndex);
111 Объявляет — FMidiEvent CurrentPitchEvent(AtTick, FMidiMsg(Midi::Constants::GPitch | InChannel, InPitchValueLSB, InPitchValueMSB));
113 Вызывает CurrentTrack->AddEvent(CurrentPitchEvent)
```

<a id="sym-662037"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddPolyPresEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.cpp, строка 116 · function

```
void Harmonix::Testing::Utility::MidiTestUtility::AddPolyPresEventToFile(UMidiFile * InFile,uint8 InNoteNumber,uint8 InPolyPresValue,int32 InTrackIndex,int32 InChannel,int32 AtTick)
```

AST · строки 116–128

```
118 Если (InTrackIndex >= InFile->GetTracks().Num() || InTrackIndex <= 0)
120   Вызывает UE_LOGF(LogMIDI, Error, "AddPolyPresEventToFile: Bad Track Index: %d", InTrackIndex)
121   Завершает вызов без значения
124 Объявляет — FMidiTrack* CurrentTrack = InFile->GetTrack(InTrackIndex);
125 Объявляет — FMidiEvent CurrentPolyPresEvent(AtTick, FMidiMsg(Midi::Constants::GPolyPres | InChannel, InNoteNumber, InPolyPresValue));
127 Вызывает CurrentTrack->AddEvent(CurrentPolyPresEvent)
```

<a id="sym-662038"></a>

## Harmonix::Testing::Utility::MidiTestUtility::CreateAndInitializaMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.h, строка 15 · prototype

```
UMidiFile * Harmonix::Testing::Utility::MidiTestUtility::CreateAndInitializaMidiFile(float FileLengthBars,int32 NumTracksIncludingConductor,int32 InTimeSigNum,int32 InTimeSigDenom,int32 InTempo,bool PutTextEventOnLastTick=false)
```

[Разбор связанной реализации](symbols-0663.md#sym-662032)

Комментарий исходника

```
Construct an empty UMidiFile according to:
input file length in bars (fractional), input number of midi channels, input number of midi tracks, input time signature, and input tempo (bpm)
1 text event is added at the end of the file according to input file length to mark the last event tick
```

<a id="sym-662039"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddNoteOnNoteOffPairToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.h, строка 22 · prototype

```
void Harmonix::Testing::Utility::MidiTestUtility::AddNoteOnNoteOffPairToFile(UMidiFile * InFile,int32 InNoteNumber,int32 InNoteVelocity,int32 InTrackIndex,int32 InChannel,int32 AtTick,int32 DurationTicks)
```

[Разбор связанной реализации](symbols-0663.md#sym-662033)

Комментарий исходника

```
Add 1 Note On/Note Off pair to the input midi file given the input Midi note number, note velocity,
track index, channel, and fractional bar position
```

<a id="sym-662040"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddCCEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.h, строка 28 · prototype

```
void Harmonix::Testing::Utility::MidiTestUtility::AddCCEventToFile(UMidiFile * InFile,uint8 InControllerID,uint8 InControlValue,int32 InTrackIndex,int32 InChannel,int32 AtTick)
```

[Разбор связанной реализации](symbols-0663.md#sym-662034)

Комментарий исходника

```
Add 1 CC Event to the input midi file given the input Midi Controller ID, control value,
track index, channel, and fractional bar position
```

<a id="sym-662041"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddTextEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.h, строка 34 · prototype

```
void Harmonix::Testing::Utility::MidiTestUtility::AddTextEventToFile(UMidiFile * InFile,FString InText,int32 InTrackIndex,int32 AtTick)
```

[Разбор связанной реализации](symbols-0663.md#sym-662035)

Комментарий исходника

```
Add 1 CC Event to the input midi file given the input text,
track index, and fractional bar position
```

<a id="sym-662042"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddPitchEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.h, строка 40 · prototype

```
void Harmonix::Testing::Utility::MidiTestUtility::AddPitchEventToFile(UMidiFile * InFile,uint8 InPitchValueLSB,uint8 InPitchValueMSB,int32 InTrackIndex,int32 InChannel,int32 AtTick)
```

[Разбор связанной реализации](symbols-0663.md#sym-662036)

Комментарий исходника

```
Add 1 Pitch Bend Event to the input midi file given the input Pitch Bend value (LSB), Pitch Bend value (MSB),
track index, channel, and fractional bar position
```

<a id="sym-662043"></a>

## Harmonix::Testing::Utility::MidiTestUtility::AddPolyPresEventToFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiTestUtility.h, строка 46 · prototype

```
void Harmonix::Testing::Utility::MidiTestUtility::AddPolyPresEventToFile(UMidiFile * InFile,uint8 InNoteNumber,uint8 InPolyPresValue,int32 InTrackIndex,int32 InChannel,int32 AtTick)
```

[Разбор связанной реализации](symbols-0663.md#sym-662037)

Комментарий исходника

```
Add 1 Pitch Bend Event to the input midi file given the input Midi note number, polyphonic pressure value,
track index, channel, and fractional bar position
```

<a id="sym-662044"></a>

## HarmonixMetasoundTests::StepSequencePlayerNode::FMidiVoiceIdRoundTripTest::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/MidiVoiceIdTests.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMidiVoiceIdRoundTripTest,"Harmonix.Midi.VoiceId.RoundTrip",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMetasoundTests::StepSequencePlayerNode::FMidiVoiceIdRoundTripTest::RunTest(const FString &)
```

AST · строки 15–32

```
17 Цикл — for (uint8 Channel = 0; Channel < Harmonix::Midi::Constants::GNumChannels; ++Channel)
19   Цикл — for (uint8 NoteNumber = 0; NoteNumber < Harmonix::Midi::Constants::GMaxNumNotes; ++ NoteNumber)
21     Объявляет — FMidiVoiceGeneratorBase VoiceGenerator;
22     Объявляет — FMidiVoiceId VoiceId{ VoiceGenerator.GetIdBits(), FMidiMsg::CreateNoteOn(Channel, NoteNumber, 34) };
23     Объявляет — uint8 RetrievedChannel;
24     Объявляет — uint8 RetrievedNoteNumber;
25     Вызывает VoiceId.GetChannelAndNote(RetrievedChannel, RetrievedNoteNumber)
26     Вызывает UTEST_EQUAL("Channel is equal", RetrievedChannel, Channel)
27     Вызывает UTEST_EQUAL("Note number is equal", RetrievedNoteNumber, NoteNumber)
31 Возвращает true
```

<a id="sym-662045"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSongMapsTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-662046"></a>

## HarmonixMidiTests::SongMaps::LogQuantizationDetails

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 16 · function

```
void HarmonixMidiTests::SongMaps::LogQuantizationDetails(const ISongMapEvaluator & Map,int32 OriginalTick,int32 QuantizedTick,EMidiClockSubdivisionQuantization ResultDivision)
```

AST · строки 16–23

```
18 Объявляет — int32 BarIndex = 0;
19 Объявляет — int32 BeatInBar = 0;
20 Объявляет — int32 TickIndexInBeat = 0;
21 Вызывает Map.TickToBarBeatTickIncludingCountIn(QuantizedTick, BarIndex, BeatInBar, TickIndexInBeat)
22 Вызывает UE_LOGF(LogSongMapsTest, Log, "Tick -> %d: Quantized %ls to %d, Division = %ls -> %d | %d | %d", OriginalTick, (QuantizedTick < OriginalTick ? TEXT("^") : TEXT("v")), QuantizedTick, *StaticEnum<EQuartzCommandQuantization>()->GetDisplayNameTextByIndex((int32)ResultDivision).ToString(), BarIndex, BeatInBar, TickIndexInBeat)
```

<a id="sym-662047"></a>

## HarmonixMidiTests::SongMaps::BuildMidiWithOneTimeSigature

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 25 · function

```
TSharedPtr<FMidiFileData> HarmonixMidiTests::SongMaps::BuildMidiWithOneTimeSigature(int32 Numerator,int32 Denominator)
```

AST · строки 25–44

```
27 Объявляет — TSharedPtr<FMidiFileData> MidiData = MakeShared<FMidiFileData>();
28 Вызывает check(MidiData)
31 Вызывает MidiData->SongMaps.EmptyAllMaps()
32 Вызывает MidiData->Tracks.Empty()
34 Вызывает MidiData->Tracks.Add(FMidiTrack(TEXT("conductor")))
35 Вызывает MidiData->Tracks[0].AddEvent(FMidiEvent(0, FMidiMsg(Numerator, Denominator)))
36 Вызывает MidiData->SongMaps.AddTimeSignatureAtBarIncludingCountIn(0, Numerator, Denominator)
37 Объявляет — const int32 MidiTempo = Harmonix::Midi::Constants::BPMToMidiTempo(97.0f);
38 Вызывает MidiData->Tracks[0].AddEvent(FMidiEvent(0, FMidiMsg(MidiTempo)))
39 Вызывает MidiData->SongMaps.AddTempoInfoPoint(MidiTempo, 0)
40 Вызывает MidiData->Tracks[0].Sort()
41 Вызывает MidiData->ConformToLength(std::numeric_limits<int32>::max())
43 Возвращает MidiData
```

<a id="sym-662048"></a>

## HarmonixMidiTests::SongMaps::FTestSongMapsFourFour::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 51 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestSongMapsFourFour,"Harmonix.Midi.SongMaps.QuantizeToAny.4/4",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::SongMaps::FTestSongMapsFourFour::RunTest(const FString &)
```

AST · строки 51–78

```
53 Объявляет — const TSharedPtr<FMidiFileData> MidiData = BuildMidiWithOneTimeSigature(4,4);
54 Объявляет — const FSongMaps& SongMaps = MidiData->SongMaps;
55 Цикл — for (int32 i = 0; i < SongMaps.GetTicksPerQuarterNote() * 7; i+=10)
57   Объявляет — EMidiClockSubdivisionQuantization ResultDivision = EMidiClockSubdivisionQuantization::Bar;
58   Объявляет — int32 QuantizedTick = SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Nearest, ResultDivision);
59   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
60   Если (GLogQualtizationDetails)
62     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
64   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Down, ResultDivision)
65   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
66   Если (GLogQualtizationDetails)
68     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
70   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Up, ResultDivision)
71   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
72   Если (GLogQualtizationDetails)
74     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
77 Возвращает true
```

<a id="sym-662049"></a>

## HarmonixMidiTests::SongMaps::FTestSongMapsFiveEight::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 84 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestSongMapsFiveEight,"Harmonix.Midi.SongMaps.QuantizeToAny.5/8",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::SongMaps::FTestSongMapsFiveEight::RunTest(const FString &)
```

AST · строки 84–111

```
86 Объявляет — const TSharedPtr<FMidiFileData> MidiData = BuildMidiWithOneTimeSigature(5, 8);
87 Объявляет — const FSongMaps& SongMaps = MidiData->SongMaps;
88 Цикл — for (int32 i = 0; i < SongMaps.GetTicksPerQuarterNote() * 7; i += 10)
90   Объявляет — EMidiClockSubdivisionQuantization ResultDivision = EMidiClockSubdivisionQuantization::Bar;
91   Объявляет — int32 QuantizedTick = SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Nearest, ResultDivision);
92   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
93   Если (GLogQualtizationDetails)
95     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
97   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Down, ResultDivision)
98   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
99   Если (GLogQualtizationDetails)
101     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
103   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Up, ResultDivision)
104   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
105   Если (GLogQualtizationDetails)
107     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
110 Возвращает true
```

<a id="sym-662050"></a>

## HarmonixMidiTests::SongMaps::FTestSongMapsThreeTwo::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 117 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestSongMapsThreeTwo,"Harmonix.Midi.SongMaps.QuantizeToAny.3/2",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::SongMaps::FTestSongMapsThreeTwo::RunTest(const FString &)
```

AST · строки 117–144

```
119 Объявляет — const TSharedPtr<FMidiFileData> MidiData = BuildMidiWithOneTimeSigature(3, 2);
120 Объявляет — const FSongMaps& SongMaps = MidiData->SongMaps;
121 Цикл — for (int32 i = 0; i < SongMaps.GetTicksPerQuarterNote() * 7; i += 10)
123   Объявляет — EMidiClockSubdivisionQuantization ResultDivision = EMidiClockSubdivisionQuantization::Bar;
124   Объявляет — int32 QuantizedTick = SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Nearest, ResultDivision);
125   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
126   Если (GLogQualtizationDetails)
128     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
130   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Down, ResultDivision)
131   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
132   Если (GLogQualtizationDetails)
134     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
136   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Up, ResultDivision)
137   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, QuantizedTick) == 0)
138   Если (GLogQualtizationDetails)
140     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
143 Возвращает true
```

<a id="sym-662051"></a>

## HarmonixMidiTests::SongMaps::FTestSongMapsMixedTimeSig::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 150 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestSongMapsMixedTimeSig,"Harmonix.Midi.SongMaps.QuantizeToAny.MixedTimeSignatures",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::SongMaps::FTestSongMapsMixedTimeSig::RunTest(const FString &)
```

AST · строки 150–235

```
152 Объявляет — TSharedPtr<FMidiFileData> MidiData = BuildMidiWithOneTimeSigature(4, 4);
153 Объявляет — int32 TickAfterFirstBar = MidiData->TicksPerQuarterNote * 4;
154 Вызывает MidiData->Tracks[0].AddEvent(FMidiEvent(TickAfterFirstBar, FMidiMsg(5, 8)))
155 Вызывает MidiData->SongMaps.AddTimeSignatureAtBarIncludingCountIn(1, 5, 8)
156 Объявляет — int32 TickAfterSecondBar = MidiData->TicksPerQuarterNote / 2 * 5 + TickAfterFirstBar;
157 Вызывает MidiData->Tracks[0].AddEvent(FMidiEvent(TickAfterSecondBar, FMidiMsg(3, 2)))
158 Вызывает MidiData->SongMaps.AddTimeSignatureAtBarIncludingCountIn(2, 3, 2)
160 Вызывает MidiData->Tracks[0].Sort()
162 Объявляет — const FSongMaps& SongMaps = MidiData->SongMaps;
165 Цикл — for (int32 i = 0; i < TickAfterFirstBar; i += 10)
167   Объявляет — EMidiClockSubdivisionQuantization ResultDivision = EMidiClockSubdivisionQuantization::Bar;
168   Объявляет — int32 QuantizedTick = SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Nearest, ResultDivision);
169   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
170   Если (GLogQualtizationDetails)
172     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
174   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Down, ResultDivision)
175   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
176   Если (GLogQualtizationDetails)
178     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
180   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Up, ResultDivision)
181   Вызывает UTEST_TRUE(TEXT("Got good quantization."), QuantizedTick % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
182   Если (GLogQualtizationDetails)
184     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
188 Цикл — for (int32 i = TickAfterFirstBar; i < TickAfterSecondBar; i += 10)
190   Объявляет — EMidiClockSubdivisionQuantization ResultDivision = EMidiClockSubdivisionQuantization::Bar;
191   Объявляет — int32 QuantizedTick = SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Nearest, ResultDivision);
192   Вызывает UTEST_TRUE(TEXT("Got good quantization."), (QuantizedTick - TickAfterFirstBar) % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
193   Если (GLogQualtizationDetails)
195     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
197   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Down, ResultDivision)
198   Вызывает UTEST_TRUE(TEXT("Got good quantization."), (QuantizedTick - TickAfterFirstBar) % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
199   Если (GLogQualtizationDetails)
201     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
203   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Up, ResultDivision)
204   Вызывает UTEST_TRUE(TEXT("Got good quantization."), (QuantizedTick - TickAfterFirstBar) % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
205   Если (GLogQualtizationDetails)
207     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
211 Цикл — for (int32 i = TickAfterSecondBar; i < (TickAfterSecondBar + MidiData->TicksPerQuarterNote * 2 * 3); i += 10)
213   Объявляет — EMidiClockSubdivisionQuantization ResultDivision = EMidiClockSubdivisionQuantization::Bar;
214   Объявляет — int32 QuantizedTick = SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Nearest, ResultDivision);
215   Вызывает UTEST_TRUE(TEXT("Got good quantization."), (QuantizedTick-TickAfterSecondBar) % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
216   Если (GLogQualtizationDetails)
218     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
220   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Down, ResultDivision)
221   Вызывает UTEST_TRUE(TEXT("Got good quantization."), (QuantizedTick - TickAfterSecondBar) % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
222   Если (GLogQualtizationDetails)
224     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
226   Записывает в QuantizedTick значение SongMaps.QuantizeTickToAnyNearestSubdivision(i, EMidiFileQuantizeDirection::Up, ResultDivision)
227   Вызывает UTEST_TRUE(TEXT("Got good quantization."), (QuantizedTick - TickAfterSecondBar) % SongMaps.SubdivisionToMidiTicks(ResultDivision, i) == 0)
228   Если (GLogQualtizationDetails)
230     Вызывает LogQuantizationDetails(SongMaps, i, QuantizedTick, ResultDivision)
234 Возвращает true
```

<a id="sym-662052"></a>

## HarmonixMidiTests::SongMaps::FTestSongMapsLengthIsSubdivision::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/Private/SongMapsTests.cpp, строка 241 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestSongMapsLengthIsSubdivision,"Harmonix.Midi.SongMaps.LengthIsPerfectSubdivision",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixMidiTests::SongMaps::FTestSongMapsLengthIsSubdivision::RunTest(const FString &)
```

AST · строки 241–326

```
243 Объявляет — TSharedPtr<FMidiFileData> MidiData = BuildMidiWithOneTimeSigature(4, 4);
244 Объявляет — int32 TickOnDownbeatOfBar2 = MidiData->TicksPerQuarterNote * 4;
245 Вызывает MidiData->Tracks.Add(FMidiTrack("note-data"))
247 Объявляет — FMidiTrack& NoteTrack = MidiData->Tracks[1];
248 Вызывает NoteTrack.AddEvent(FMidiEvent(0, FMidiMsg::CreateNoteOn(0, 60, 127)))
249 Вызывает NoteTrack.AddEvent(FMidiEvent(TickOnDownbeatOfBar2, FMidiMsg::CreateNoteOff(0, 60)))
250 Вызывает NoteTrack.Sort()
251 Вызывает MidiData->ScanTracksForSongLengthChange()
254 Вызывает UTEST_FALSE("MIDI file is NOT a perfect subdivision", MidiData->LengthIsAPerfectSubdivision())
256 Объявляет — EMidiClockSubdivisionQuantization QuantizedDivision = EMidiClockSubdivisionQuantization::None;
257 Объявляет — int32 TargetFixTick = MidiData->SongMaps.QuantizeTickToAnyNearestSubdivision(MidiData->SongMaps.GetSongLengthData().LengthTicks, EMidiFileQuantizeDirection::Nearest, QuantizedDivision);
259 Вызывает UTEST_TRUE("Quantized Length Is Correct", TargetFixTick == TickOnDownbeatOfBar2)
260 Вызывает UTEST_TRUE("Quantized Subdivision Is Correct", QuantizedDivision == EMidiClockSubdivisionQuantization::Bar)
262 Записывает в MidiData->Tracks[1] значение FMidiTrack("note-data")
264 Объявляет — FMidiTrack& NoteTrack = MidiData->Tracks[1];
265 Вызывает NoteTrack.AddEvent(FMidiEvent(0, FMidiMsg::CreateNoteOn(0, 60, 127)))
266 Вызывает NoteTrack.AddEvent(FMidiEvent(TickOnDownbeatOfBar2 - 1, FMidiMsg::CreateNoteOff(0, 60)))
267 Вызывает NoteTrack.Sort()
268 Вызывает MidiData->ScanTracksForSongLengthChange()
271 Вызывает UTEST_TRUE("MIDI file IS a perfect subdivision", MidiData->LengthIsAPerfectSubdivision())
273 Записывает в MidiData->Tracks[1] значение FMidiTrack("note-data")
275 Объявляет — FMidiTrack& NoteTrack = MidiData->Tracks[1];
276 Вызывает NoteTrack.AddEvent(FMidiEvent(0, FMidiMsg::CreateNoteOn(0, 60, 127)))
277 Вызывает NoteTrack.AddEvent(FMidiEvent(TickOnDownbeatOfBar2 - MidiData->SongMaps.SubdivisionToMidiTicks(EMidiClockSubdivisionQuantization::ThirtySecondNote, 0), FMidiMsg::CreateNoteOff(0, 60)))
278 Вызывает NoteTrack.Sort()
279 Вызывает MidiData->ScanTracksForSongLengthChange()
282 Вызывает UTEST_FALSE("MIDI file is NOT a perfect subdivision", MidiData->LengthIsAPerfectSubdivision())
284 Записывает в MidiData->Tracks[1] значение FMidiTrack("note-data")
286 Объявляет — FMidiTrack& NoteTrack = MidiData->Tracks[1];
287 Вызывает NoteTrack.AddEvent(FMidiEvent(0, FMidiMsg::CreateNoteOn(0, 60, 127)))
288 Вызывает NoteTrack.AddEvent(FMidiEvent(TickOnDownbeatOfBar2 - 1 - MidiData->SongMaps.SubdivisionToMidiTicks(EMidiClockSubdivisionQuantization::ThirtySecondNote, 0), FMidiMsg::CreateNoteOff(0, 60)))
289 Вызывает NoteTrack.Sort()
290 Вызывает MidiData->ScanTracksForSongLengthChange()
293 Вызывает UTEST_TRUE("MIDI file IS a perfect subdivision", MidiData->LengthIsAPerfectSubdivision())
295 Записывает в MidiData значение BuildMidiWithOneTimeSigature(7, 8)
296 Записывает в TickOnDownbeatOfBar2 значение MidiData->TicksPerQuarterNote / 2 * 7
297 Вызывает MidiData->Tracks.Add(FMidiTrack("note-data"))
299 Объявляет — FMidiTrack& NoteTrack = MidiData->Tracks[1];
300 Вызывает NoteTrack.AddEvent(FMidiEvent(0, FMidiMsg::CreateNoteOn(0, 60, 127)))
301 Вызывает NoteTrack.AddEvent(FMidiEvent(TickOnDownbeatOfBar2, FMidiMsg::CreateNoteOff(0, 60)))
302 Вызывает NoteTrack.Sort()
303 Вызывает MidiData->ScanTracksForSongLengthChange()
306 Вызывает UTEST_FALSE("MIDI file is NOT a perfect subdivision", MidiData->LengthIsAPerfectSubdivision())
308 Записывает в QuantizedDivision значение EMidiClockSubdivisionQuantization::None
309 Записывает в TargetFixTick значение MidiData->SongMaps.QuantizeTickToAnyNearestSubdivision(MidiData->SongMaps.GetSongLengthData().LengthTicks, EMidiFileQuantizeDirection::Nearest, QuantizedDivision)
311 Вызывает UTEST_TRUE("Quantized Length Is Correct", TargetFixTick == TickOnDownbeatOfBar2)
312 Вызывает UTEST_TRUE("Quantized Subdivision Is Correct", QuantizedDivision == EMidiClockSubdivisionQuantization::Bar)
314 Записывает в MidiData->Tracks[1] значение FMidiTrack("note-data")
316 Объявляет — FMidiTrack& NoteTrack = MidiData->Tracks[1];
317 Вызывает NoteTrack.AddEvent(FMidiEvent(0, FMidiMsg::CreateNoteOn(0, 60, 127)))
318 Вызывает NoteTrack.AddEvent(FMidiEvent(TickOnDownbeatOfBar2 - 1, FMidiMsg::CreateNoteOff(0, 60)))
319 Вызывает NoteTrack.Sort()
320 Вызывает MidiData->ScanTracksForSongLengthChange()
323 Вызывает UTEST_TRUE("MIDI file IS a perfect subdivision", MidiData->LengthIsAPerfectSubdivision())
325 Возвращает true
```

<a id="sym-662053"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FIOSDeviceProfileSelectorModule,IOSDeviceProfileSelector)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-662054"></a>

## FIOSDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.cpp, строка 10 · function

```
void FIOSDeviceProfileSelectorModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-662055"></a>

## FIOSDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.cpp, строка 15 · function

```
void FIOSDeviceProfileSelectorModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-662056"></a>

## FIOSDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.cpp, строка 20 · function

```
FString const FIOSDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

AST · строки 20–31

```
22 Объявляет — FString ProfileName = FPlatformMisc::GetDefaultDeviceProfileName();
23 Если ( ProfileName.IsEmpty() )
25   Записывает в ProfileName значение FPlatformProperties::PlatformName()
27 Вызывает UE_LOGF(LogIOS, Log, "Selected Device Profile: [%ls]", *ProfileName)
30 Возвращает ProfileName
```

<a id="sym-662057"></a>

## FIOSDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.h, строка 17 · prototype

```
const FString FIOSDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-662058"></a>

## FIOSDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.h, строка 22 · prototype

```
void FIOSDeviceProfileSelectorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662054)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-662059"></a>

## FIOSDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.h, строка 23 · prototype

```
void FIOSDeviceProfileSelectorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662055)

<a id="sym-662060"></a>

## FIOSDeviceProfileSelectorModule::~FIOSDeviceProfileSelectorModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/Private/IOSDeviceProfileSelectorModule.h, строка 30 · function

```
FIOSDeviceProfileSelectorModule::~FIOSDeviceProfileSelectorModule()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-662061"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIOSDPSelector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-662062"></a>

## FIOSPreviewDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 31 · function

```
void FIOSPreviewDeviceProfileSelectorModule::StartupModule()
```

AST · строки 31–61

```
33 Объявляет — FString IniPath = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("IOSDeviceProfileSelector"))->GetBaseDir(), TEXT("Config/DeviceModelsInfo.ini"));
34 Объявляет — TArray<FString> RawInputs;
35 Объявляет — FConfigFile DeviceModelsInfo;
36 Вызывает DeviceModelsInfo.Read(IniPath)
37 Если (DeviceModelsInfo.GetArray(TEXT("DeviceModelToDeviceSpec"), TEXT("Entry"), RawInputs))
39   Перебор — for (const FString& Line : RawInputs)
41     Объявляет — FString RawDeviceModels, RawResXValues, RawResYValues;
42     Если (FParse::Value(*Line, TEXT("Devices="), RawDeviceModels) && FParse::Value(*Line, TEXT("ResX="), RawResXValues) && FParse::Value(*Line, TEXT("ResY="), RawResYValues))
46       Записывает в RawDeviceModels значение RawDeviceModels.TrimQuotes().TrimStartAndEnd()
47       Записывает в RawResXValues значение RawResXValues.TrimQuotes().TrimStartAndEnd()
48       Записывает в RawResYValues значение RawResYValues.TrimQuotes().TrimStartAndEnd()
50       Объявляет — TArray<FString> DeviceModels;
51       Вызывает RawDeviceModels.ParseIntoArray(DeviceModels, TEXT("|"), true)
53       Объявляет — FIOSPreviewDeviceSpec DeviceSpec;
54       Записывает в DeviceSpec.ResX значение FCString::Atof(*RawResXValues)
55       Записывает в DeviceSpec.ResY значение FCString::Atof(*RawResYValues)
57       Вызывает DeviceModelToDeviceSpec.Add(DeviceModels, DeviceSpec)
```

<a id="sym-662063"></a>

## FIOSPreviewDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 64 · function

```
void FIOSPreviewDeviceProfileSelectorModule::ShutdownModule()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-662064"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 69 · function

```
FString const FIOSPreviewDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

AST · строки 69–76

```
74 Вызывает checkNoEntry()
75 Возвращает FString()
```

<a id="sym-662065"></a>

## GetDeviceProfileNameFromDeviceModel

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 78 · function

```
const FString GetDeviceProfileNameFromDeviceModel(const FString & DeviceModel)
```

AST с фрагментами · строки 78–110

```
80 Объявляет — TArray<FString> MappingSections;
81 Вызывает MappingSections.Add(TEXT("IOSDeviceMappings"))
82 Вызывает MappingSections.Add(TEXT("IOSFallbackDeviceMappings"))
83 Перебор — for (FString& DeviceMappingSection : MappingSections)
85   Объявляет — TArray<FString> Mappings;
86   Объявляет — FConfigCacheIni* PlatformEngineIni = FConfigCacheIni::ForPlatform("IOS");
87   Если (PlatformEngineIni && PlatformEngineIni->GetSection(*DeviceMappingSection, Mappings, GDeviceProfilesIni))
89     Перебор — for (const FString& MappingString : Mappings)
91       Объявляет — FString MappingRegex, ProfileName;
92       Если (MappingString.Split(TEXT("="), &MappingRegex, &ProfileName))
94         Объявляет — const FRegexPattern RegexPattern(MappingRegex);
95         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *DeviceModel);
96         Если (RegexMatcher.FindNext())
98           Возвращает ProfileName
101       Иначе
103         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Invalid %s: %s") LINE_TERMINATOR, *DeviceMappingSection, *MappingString)
109 Возвращает IOS_DEFAULT_DEVICE_PROFILE_NAME
```

<a id="sym-662066"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetDeviceProfileName

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 112 · function

```
const FString FIOSPreviewDeviceProfileSelectorModule::GetDeviceProfileName()
```

AST · строки 112–124

```
115 Объявляет — FString IOSDeviceProfileName = IOS_DEFAULT_DEVICE_PROFILE_NAME;
116 Вызывает check(SelectorProperties.Num() > 0)
118 Объявляет — FString DeviceModel;
119 Если (GetSelectorPropertyValue(TEXT("SRC_DeviceModel"), DeviceModel))
121   Записывает в IOSDeviceProfileName значение GetDeviceProfileNameFromDeviceModel(DeviceModel)
123 Возвращает IOSDeviceProfileName
```

<a id="sym-662067"></a>

## FIOSPreviewDeviceProfileSelectorModule::CanExportDeviceParametersToJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 128 · function

```
bool FIOSPreviewDeviceProfileSelectorModule::CanExportDeviceParametersToJson()
```

AST · строки 128–135

```
130 Ветка препроцессора — #if WITH_IOS_DEVICE_DETECTION
131   Возвращает true
132   Ветка препроцессора — #else
133     Возвращает false
```

<a id="sym-662068"></a>

## GetDeviceSpecsFromJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 137 · function

```
bool GetDeviceSpecsFromJson(const FString & JsonLocation,FPIEPreviewDeviceSpecifications & OutDeviceSpecs)
```

AST · строки 137–165

```
139 Объявляет — static TMap<const FString, FPIEPreviewDeviceSpecifications> FileLocationToDeviceSpec;
140 Если (FPIEPreviewDeviceSpecifications* CachedDeviceSpecs = FileLocationToDeviceSpec.Find(JsonLocation))
142   Записывает в OutDeviceSpecs значение *CachedDeviceSpecs
143   Возвращает true
146 Объявляет — TSharedPtr<FJsonObject> JsonRootObject;
147 Объявляет — FString Json;
149 Если (FFileHelper::LoadFileToString(Json, *JsonLocation))
151   Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(Json);
152   Вызывает FJsonSerializer::Deserialize(JsonReader, JsonRootObject)
155 Если (JsonRootObject.IsValid() && FJsonObjectConverter::JsonAttributesToUStruct(JsonRootObject->Values, FPIEPreviewDeviceSpecifications::StaticStruct(), &OutDeviceSpecs, 0, 0))
157   Если (OutDeviceSpecs.IOSProperties.Version == IOS_DEVICE_PROPERTIES_VERSION)
159     Вызывает FileLocationToDeviceSpec.Add(JsonLocation, OutDeviceSpecs)
161   Возвращает true
164 Возвращает false
```

<a id="sym-662069"></a>

## FIOSPreviewDeviceProfileSelectorModule::IsJsonCompatible

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 167 · function

```
bool FIOSPreviewDeviceProfileSelectorModule::IsJsonCompatible(const FString & JsonLocation)
```

AST · строки 167–190

```
169 Объявляет — FPIEPreviewDeviceSpecifications DeviceSpecs;
170 Если (GetDeviceSpecsFromJson(JsonLocation, DeviceSpecs))
172   Если (DeviceSpecs.IOSProperties.Version > IOS_DEVICE_PROPERTIES_VERSION)
174     Вызывает UE_LOGF(LogIOSDPSelector, Log, "Json %ls was saved with a newer version than this Engine Version supports(Found v%d, Expected v%d), please update your Json by connecting the same device that generated this Json and call Generate Preview Json.", *JsonLocation, DeviceSpecs.IOSProperties.Version, IOS_DEVICE_PROPERTIES_VERSION)
176     Возвращает false
178   Иначе
178     Если (DeviceSpecs.DevicePlatform != EPIEPreviewDeviceType::IOS)
180       Вызывает UE_LOGF(LogIOSDPSelector, Log, "Json %ls was saved with a different DevicePlatform than IOS. ", *JsonLocation)
181       Возвращает false
184 Иначе
186   Возвращает false
189 Возвращает true
```

<a id="sym-662070"></a>

## ExportDeviceProfile

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 193 · function

```
void ExportDeviceProfile(const FString & OutPath,const FString & DeviceName)
```

AST · строки 193–214

```
196 Объявляет — FPIEPreviewDeviceSpecifications DeviceSpecs;
197 Записывает в DeviceSpecs.DevicePlatform значение EPIEPreviewDeviceType::IOS
198 Записывает в DeviceSpecs.IOSProperties.Version значение IOS_DEVICE_PROPERTIES_VERSION
199 Записывает в DeviceSpecs.IOSProperties.DeviceModel значение DeviceName
201 Объявляет — TSharedPtr<FJsonObject> JsonObject = FJsonObjectConverter::UStructToJsonObject<FPIEPreviewDeviceSpecifications>(DeviceSpecs);
204 Вызывает JsonObject->RemoveField(TEXT("AndroidProperties"))
205 Вызывает JsonObject->RemoveField(TEXT("switchProperties"))
208 Объявляет — FString OutputString;
209 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
210 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
213 Вызывает FFileHelper::SaveStringToFile(OutputString, *OutPath)
```

<a id="sym-662071"></a>

## FIOSPreviewDeviceProfileSelectorModule::ExportDeviceParametersToJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 217 · function

```
void FIOSPreviewDeviceProfileSelectorModule::ExportDeviceParametersToJson(FString & FolderLocation,TArray<FString> & OutExportedFiles)
```

AST · строки 217–234

```
219 Ветка препроцессора — #if WITH_IOS_DEVICE_DETECTION
220   Объявляет — TSet<FString> AlreadyExported;
221   Объявляет — TArray<FLibIMobileDevice> ParsedDevices = FIOSDeviceHelper::GetLibIMobileDevices();
222   Перебор — for (FLibIMobileDevice& Device : ParsedDevices)
224     Объявляет — FString DeviceModel = Device.DeviceType;
225     Если (!AlreadyExported.Find(DeviceModel))
227       Объявляет — FString ExportPath = FolderLocation / (GetDeviceProfileNameFromDeviceModel(DeviceModel) + TEXT(".json"));
228       Вызывает OutExportedFiles.Add(ExportPath)
229       Вызывает ExportDeviceProfile(ExportPath, DeviceModel)
230       Вызывает AlreadyExported.Add(DeviceModel)
```

<a id="sym-662072"></a>

## MakeOutdatedDeviceSpecCompatible

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 236 · function

```
void MakeOutdatedDeviceSpecCompatible(FPIEPreviewDeviceSpecifications & OutDeviceSpecs)
```

AST · строки 236–239

```
237 Пустое тело функции.
```

<a id="sym-662073"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetDeviceParametersFromJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 241 · function

```
void FIOSPreviewDeviceProfileSelectorModule::GetDeviceParametersFromJson(FString & JsonLocation,TMap<FString,FString> & OutDeviceParameters)
```

AST · строки 241–261

```
243 Объявляет — FPIEPreviewDeviceSpecifications DeviceSpecs;
244 Если (GetDeviceSpecsFromJson(JsonLocation, DeviceSpecs))
246   Если (DeviceSpecs.IOSProperties.Version < IOS_DEVICE_PROPERTIES_VERSION)
248     Вызывает MakeOutdatedDeviceSpecCompatible(DeviceSpecs)
249     Вызывает UE_LOGF(LogIOSDPSelector, Log, "Json %ls is using an Outdated Json Version(Found v%d, Expected v%d), please update your Json by connecting the same device that generated this Json and call Generate Preview Json.", *JsonLocation, DeviceSpecs.IOSProperties.Version, IOS_DEVICE_PROPERTIES_VERSION)
253   Объявляет — FPIEIOSDeviceProperties& IOSProperties = DeviceSpecs.IOSProperties;
254   Вызывает OutDeviceParameters.Add((TEXT("SRC_DeviceModel")), IOSProperties.DeviceModel)
256 Иначе
258   Вызывает UE_LOGF(LogIOSDPSelector, Log, "Json %ls failed to load", *JsonLocation)
259   Завершает вызов без значения
```

<a id="sym-662074"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetPreviewShaderPlatform

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 263 · function

```
const EShaderPlatform FIOSPreviewDeviceProfileSelectorModule::GetPreviewShaderPlatform()
```

AST · строки 263–280

```
265 Объявляет — EShaderPlatform ParentShaderPlatform = SP_METAL_ES3_1_IOS;
267 Объявляет — EShaderPlatform PreviewPlatform = SP_NumPlatforms;
268 Цикл — for (int32 PlatformIndex = SP_CUSTOM_PLATFORM_FIRST; PlatformIndex < SP_NumPlatforms; PlatformIndex++)
270   Объявляет — EShaderPlatform PreviewPlatformToCheck = EShaderPlatform(PlatformIndex);
271   Если (FDataDrivenShaderPlatformInfo::IsValid(PreviewPlatformToCheck) && FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(PreviewPlatformToCheck) && FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(PreviewPlatformToCheck) == ParentShaderPlatform)
275     Записывает в PreviewPlatform значение PreviewPlatformToCheck
276     Выходит из ближайшего цикла или switch — break;
279 Возвращает PreviewPlatform
```

<a id="sym-662075"></a>

## FIOSPreviewDeviceProfileSelectorModule::SetSelectorProperties

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 282 · function

```
void FIOSPreviewDeviceProfileSelectorModule::SetSelectorProperties(const TMap<FString,FString> & InSelectorProperties)
```

AST · строки 282–326

```
284 Объявляет — const FString IPhone = TEXT("iPhone");
285 Объявляет — const FString IPad = TEXT("iPad");
286 Если (const FString* DeviceModel = InSelectorProperties.Find(TEXT("SRC_DeviceModel")))
289   Если (DeviceModel->StartsWith(IPhone))
291     Записывает в ConstrainedAspectRatio значение 19.5f/9.f
293   Иначе
293     Если (DeviceModel->StartsWith(IPad))
295       Записывает в ConstrainedAspectRatio значение 4.f/3.f
298   Объявляет — FIOSPreviewDeviceSpec DeviceSpec;
299   Перебор — for (const auto& Pair : DeviceModelToDeviceSpec)
301     Перебор — for (const FString& DeviceModelName : Pair.Key)
303       Объявляет — FString MajorModelName;
304       Объявляет — FString MinorModelNumberArray;
305       Вызывает DeviceModelName.Split(":", &MajorModelName, &MinorModelNumberArray)
307       Объявляет — TArray<FString> MinorModelNumbers;
308       Вызывает MinorModelNumberArray.ParseIntoArray(MinorModelNumbers, TEXT(","), true)
309       Перебор — for (const FString& MinorModelNumber : MinorModelNumbers)
311         Объявляет — FString FullModelNumberToVerify = MajorModelName + TEXT(",") + MinorModelNumber;
312         Если (*DeviceModel == FullModelNumberToVerify)
314           Записывает в DeviceSpec значение Pair.Value
315           Если (DeviceSpec.ResY != 0.f)
317             Записывает в ConstrainedAspectRatio значение DeviceSpec.ResX / DeviceSpec.ResY
319           Выходит из ближайшего цикла или switch — break;
325 Записывает в SelectorProperties значение InSelectorProperties
```

<a id="sym-662076"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetSelectorPropertyValue

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.cpp, строка 328 · function

```
bool FIOSPreviewDeviceProfileSelectorModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

AST · строки 328–337

```
330 Если (const FString* Found = SelectorProperties.Find(PropertyType.ToString()))
332   Записывает в PropertyValueOUT значение *Found
333   Возвращает true
336 Возвращает false
```

<a id="sym-662077"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetDeviceProfileName

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 17 · prototype

```
const FString FIOSPreviewDeviceProfileSelectorModule::GetDeviceProfileName()
```

[Разбор связанной реализации](symbols-0663.md#sym-662066)

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-662078"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 18 · prototype

```
const FString FIOSPreviewDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

Реализация для этой записи пока не установлена.

<a id="sym-662079"></a>

## FIOSPreviewDeviceProfileSelectorModule::CanExportDeviceParametersToJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 20 · prototype

```
bool FIOSPreviewDeviceProfileSelectorModule::CanExportDeviceParametersToJson()
```

[Разбор связанной реализации](symbols-0663.md#sym-662067)

<a id="sym-662080"></a>

## FIOSPreviewDeviceProfileSelectorModule::IsJsonCompatible

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 21 · prototype

```
bool FIOSPreviewDeviceProfileSelectorModule::IsJsonCompatible(const FString & JsonLocation)
```

[Разбор связанной реализации](symbols-0663.md#sym-662069)

<a id="sym-662081"></a>

## FIOSPreviewDeviceProfileSelectorModule::ExportDeviceParametersToJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 22 · prototype

```
void FIOSPreviewDeviceProfileSelectorModule::ExportDeviceParametersToJson(FString & FolderLocation,TArray<FString> & OutExportedFiles)
```

[Разбор связанной реализации](symbols-0663.md#sym-662071)

<a id="sym-662082"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetDeviceParametersFromJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 23 · prototype

```
void FIOSPreviewDeviceProfileSelectorModule::GetDeviceParametersFromJson(FString & JsonLocation,TMap<FString,FString> & OutDeviceParameters)
```

[Разбор связанной реализации](symbols-0663.md#sym-662073)

<a id="sym-662083"></a>

## FIOSPreviewDeviceProfileSelectorModule::CanGetDeviceParametersFromJson

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 24 · function

```
bool FIOSPreviewDeviceProfileSelectorModule::CanGetDeviceParametersFromJson()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-662084"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetPreviewShaderPlatform

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 25 · prototype

```
const EShaderPlatform FIOSPreviewDeviceProfileSelectorModule::GetPreviewShaderPlatform()
```

[Разбор связанной реализации](symbols-0663.md#sym-662074)

<a id="sym-662085"></a>

## FIOSPreviewDeviceProfileSelectorModule::SetSelectorProperties

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 26 · prototype

```
void FIOSPreviewDeviceProfileSelectorModule::SetSelectorProperties(const TMap<FString,FString> & InSelectorProperties)
```

[Разбор связанной реализации](symbols-0663.md#sym-662075)

<a id="sym-662086"></a>

## FIOSPreviewDeviceProfileSelectorModule::GetSelectorPropertyValue

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 27 · prototype

```
bool FIOSPreviewDeviceProfileSelectorModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

[Разбор связанной реализации](symbols-0663.md#sym-662076)

<a id="sym-662087"></a>

## FIOSPreviewDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 33 · prototype

```
void FIOSPreviewDeviceProfileSelectorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662062)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-662088"></a>

## FIOSPreviewDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 34 · prototype

```
void FIOSPreviewDeviceProfileSelectorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662063)

<a id="sym-662089"></a>

## FIOSPreviewDeviceProfileSelectorModule::~FIOSPreviewDeviceProfileSelectorModule

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/Private/IOSPreviewDeviceProfileSelectorModule.h, строка 41 · function

```
FIOSPreviewDeviceProfileSelectorModule::~FIOSPreviewDeviceProfileSelectorModule()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-662090"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogIOSReplayKit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-662091"></a>

## FIOSReplayKit::Exec

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 16 · prototype

```
bool FIOSReplayKit::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0663.md#sym-662101)

<a id="sym-662092"></a>

## FIOSReplayKit::Initialize

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 18 · prototype

```
void FIOSReplayKit::Initialize(bool bMicrophoneEnabled=false,bool bCameraEnabled=false)
```

[Разбор связанной реализации](symbols-0663.md#sym-662111)

<a id="sym-662093"></a>

## FIOSReplayKit::StartRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 20 · prototype

```
void FIOSReplayKit::StartRecording()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662103) · [вариант 2](symbols-0663.md#sym-662112)

<a id="sym-662094"></a>

## FIOSReplayKit::StopRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 21 · prototype

```
void FIOSReplayKit::StopRecording()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662104) · [вариант 2](symbols-0663.md#sym-662113)

<a id="sym-662095"></a>

## FIOSReplayKit::StartCaptureToFile

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 23 · prototype

```
void FIOSReplayKit::StartCaptureToFile()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662105) · [вариант 2](symbols-0663.md#sym-662114)

<a id="sym-662096"></a>

## FIOSReplayKit::StopCapture

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 24 · prototype

```
void FIOSReplayKit::StopCapture()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662106) · [вариант 2](symbols-0663.md#sym-662115)

<a id="sym-662097"></a>

## FIOSReplayKit::StartBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 26 · prototype

```
void FIOSReplayKit::StartBroadcast()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662107) · [вариант 2](symbols-0663.md#sym-662116)

<a id="sym-662098"></a>

## FIOSReplayKit::PauseBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 27 · prototype

```
void FIOSReplayKit::PauseBroadcast()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662108) · [вариант 2](symbols-0663.md#sym-662117)

<a id="sym-662099"></a>

## FIOSReplayKit::ResumeBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 28 · prototype

```
void FIOSReplayKit::ResumeBroadcast()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662109) · [вариант 2](symbols-0663.md#sym-662118)

<a id="sym-662100"></a>

## FIOSReplayKit::StopBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 29 · prototype

```
void FIOSReplayKit::StopBroadcast()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0663.md#sym-662110) · [вариант 2](symbols-0663.md#sym-662119)

<a id="sym-662101"></a>

## FIOSReplayKit::Exec

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 35 · function

```
bool FIOSReplayKit::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 35–49

```
37 Если (FParse::Command(&Cmd, TEXT("RKStart")))
39   Вызывает UIOSReplayKitControl::StartRecording()
40   Возвращает true
42 Иначе
42   Если (FParse::Command(&Cmd, TEXT("RKStop")))
44     Вызывает UIOSReplayKitControl::StopRecording()
45     Возвращает true
48 Возвращает false
```

<a id="sym-662102"></a>

## FIOSReplayKit::Initialize

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 52 · function

```
void FIOSReplayKit::Initialize(bool bMicrophoneEnabled,bool bCameraEnabled)
```

AST с фрагментами · строки 52–61

```
54 Объявляет — BOOL _bMicrophoneEnabled = bMicrophoneEnabled ? YES : NO;
56 Объявляет — BOOL _bCameraEnabled = NO;
58 Операция — rkr = [[ReplayKitRecorder alloc] init]; [rkr initializeWithMicrophoneEnabled:_bMicrophoneEnabled withCameraEnabled:_bCameraEnabled];
```

<a id="sym-662103"></a>

## FIOSReplayKit::StartRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 63 · function

```
void FIOSReplayKit::StartRecording()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 63–66

```
65 Фрагмент с неоднозначным синтаксисом — [rkr startRecording]
65 Операция — ;
```

<a id="sym-662104"></a>

## FIOSReplayKit::StopRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 68 · function

```
void FIOSReplayKit::StopRecording()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 68–71

```
70 Фрагмент с неоднозначным синтаксисом — [rkr stopRecording]
70 Операция — ;
```

<a id="sym-662105"></a>

## FIOSReplayKit::StartCaptureToFile

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 73 · function

```
void FIOSReplayKit::StartCaptureToFile()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 73–76

```
75 Фрагмент с неоднозначным синтаксисом — [rkr startCapture]
75 Операция — ;
```

<a id="sym-662106"></a>

## FIOSReplayKit::StopCapture

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 78 · function

```
void FIOSReplayKit::StopCapture()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 78–81

```
80 Фрагмент с неоднозначным синтаксисом — [rkr stopCapture]
80 Операция — ;
```

<a id="sym-662107"></a>

## FIOSReplayKit::StartBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 83 · function

```
void FIOSReplayKit::StartBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 83–86

```
85 Фрагмент с неоднозначным синтаксисом — [rkr startBroadcast]
85 Операция — ;
```

<a id="sym-662108"></a>

## FIOSReplayKit::PauseBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 88 · function

```
void FIOSReplayKit::PauseBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 88–91

```
90 Фрагмент с неоднозначным синтаксисом — [rkr pauseBroadcast]
90 Операция — ;
```

<a id="sym-662109"></a>

## FIOSReplayKit::ResumeBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 93 · function

```
void FIOSReplayKit::ResumeBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 93–96

```
95 Фрагмент с неоднозначным синтаксисом — [rkr resumeBroadcast]
95 Операция — ;
```

<a id="sym-662110"></a>

## FIOSReplayKit::StopBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 98 · function

```
void FIOSReplayKit::StopBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS
```

AST с фрагментами · строки 98–101

```
100 Фрагмент с неоднозначным синтаксисом — [rkr stopBroadcast]
100 Операция — ;
```

<a id="sym-662111"></a>

## FIOSReplayKit::Initialize

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 109 · function

```
void FIOSReplayKit::Initialize(bool bMicrophoneEnabled=false,bool bCameraEnabled=false)
```

Передаёт управление UE_LOGF с аргументами LogIOSReplayKit, Display, "ReplayKit not available on this platform". Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает UE_LOGF(LogIOSReplayKit, Display, "ReplayKit not available on this platform")
```

<a id="sym-662112"></a>

## FIOSReplayKit::StartRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 114 · function

```
void FIOSReplayKit::StartRecording()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-662113"></a>

## FIOSReplayKit::StopRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 115 · function

```
void FIOSReplayKit::StopRecording()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-662114"></a>

## FIOSReplayKit::StartCaptureToFile

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 117 · function

```
void FIOSReplayKit::StartCaptureToFile()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-662115"></a>

## FIOSReplayKit::StopCapture

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 118 · function

```
void FIOSReplayKit::StopCapture()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-662116"></a>

## FIOSReplayKit::StartBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 120 · function

```
void FIOSReplayKit::StartBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-662117"></a>

## FIOSReplayKit::PauseBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 121 · function

```
void FIOSReplayKit::PauseBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-662118"></a>

## FIOSReplayKit::ResumeBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 122 · function

```
void FIOSReplayKit::ResumeBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-662119"></a>

## FIOSReplayKit::StopBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 123 · function

```
void FIOSReplayKit::StopBroadcast()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_IOS → #else
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-662120"></a>

## IIOSReplayKitModuleInterface::StartupModule

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 128 · function

```
void IIOSReplayKitModuleInterface::StartupModule()
```

AST · строки 128–131

```
129 Пустое тело функции.
```

<a id="sym-662121"></a>

## IIOSReplayKitModuleInterface::ShutdownModule

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKit.cpp, строка 134 · function

```
void IIOSReplayKitModuleInterface::ShutdownModule()
```

AST · строки 134–138

```
135 Пустое тело функции.
```

<a id="sym-662122"></a>

## UIOSReplayKitControl::StartRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKitControl.cpp, строка 6 · function

```
void UIOSReplayKitControl::StartRecording(bool bMicrophoneEnabled)
```

AST · строки 6–12

```
8 Вызывает IIOSReplayKitModuleInterface::Get().Initialize(bMicrophoneEnabled, false)
9 Вызывает IIOSReplayKitModuleInterface::Get().StartRecording()
11 Вызывает UE_LOGF(LogIOSReplayKit, Log, "Starting recording!")
```

<a id="sym-662123"></a>

## UIOSReplayKitControl::StopRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKitControl.cpp, строка 14 · function

```
void UIOSReplayKitControl::StopRecording()
```

AST · строки 14–18

```
16 Вызывает IIOSReplayKitModuleInterface::Get().StopRecording()
17 Вызывает UE_LOGF(LogIOSReplayKit, Log, "Stopping recording!")
```

<a id="sym-662124"></a>

## UIOSReplayKitControl::StartCaptureToFile

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKitControl.cpp, строка 20 · function

```
void UIOSReplayKitControl::StartCaptureToFile(bool bMicrophoneEnabled)
```

AST · строки 20–24

```
22 Вызывает IIOSReplayKitModuleInterface::Get().Initialize(bMicrophoneEnabled, false)
23 Вызывает IIOSReplayKitModuleInterface::Get().StartCaptureToFile()
```

<a id="sym-662125"></a>

## UIOSReplayKitControl::StopCapture

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Private/IOSReplayKitControl.cpp, строка 26 · function

```
void UIOSReplayKitControl::StopCapture()
```

AST · строки 26–29

```
28 Вызывает IIOSReplayKitModuleInterface::Get().StopCapture()
```

<a id="sym-662126"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIOSReplayKit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-662127"></a>

## IIOSReplayKitModuleInterface::Initialize

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 19 · prototype

```
void IIOSReplayKitModuleInterface::Initialize(bool bMicrophoneEnabled=false,bool bCameraEnabled=false)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662128"></a>

## IIOSReplayKitModuleInterface::StartRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 21 · prototype

```
void IIOSReplayKitModuleInterface::StartRecording()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662129"></a>

## IIOSReplayKitModuleInterface::StopRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 22 · prototype

```
void IIOSReplayKitModuleInterface::StopRecording()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662130"></a>

## IIOSReplayKitModuleInterface::StartCaptureToFile

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 24 · prototype

```
void IIOSReplayKitModuleInterface::StartCaptureToFile()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662131"></a>

## IIOSReplayKitModuleInterface::StopCapture

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 25 · prototype

```
void IIOSReplayKitModuleInterface::StopCapture()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662132"></a>

## IIOSReplayKitModuleInterface::StartBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 27 · prototype

```
void IIOSReplayKitModuleInterface::StartBroadcast()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662133"></a>

## IIOSReplayKitModuleInterface::PauseBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 28 · prototype

```
void IIOSReplayKitModuleInterface::PauseBroadcast()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662134"></a>

## IIOSReplayKitModuleInterface::ResumeBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 29 · prototype

```
void IIOSReplayKitModuleInterface::ResumeBroadcast()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662135"></a>

## IIOSReplayKitModuleInterface::StopBroadcast

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 30 · prototype

```
void IIOSReplayKitModuleInterface::StopBroadcast()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-662136"></a>

## IIOSReplayKitModuleInterface::Get

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 38 · function

```
IIOSReplayKitModuleInterface & IIOSReplayKitModuleInterface::Get()
```

Границы Ctags · строки 38–41

```
40 Возвращает FModuleManager::LoadModuleChecked< IIOSReplayKitModuleInterface >( "IOSReplayKit" )
```

<a id="sym-662137"></a>

## IIOSReplayKitModuleInterface::IsAvailable

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 48 · function

```
bool IIOSReplayKitModuleInterface::IsAvailable()
```

AST · строки 48–51

```
50 Возвращает FModuleManager::Get().IsModuleLoaded( "IOSReplayKit" )
```

<a id="sym-662138"></a>

## IIOSReplayKitModuleInterface::StartupModule

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 54 · prototype

```
void IIOSReplayKitModuleInterface::StartupModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662120)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-662139"></a>

## IIOSReplayKitModuleInterface::ShutdownModule

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKit.h, строка 55 · prototype

```
void IIOSReplayKitModuleInterface::ShutdownModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662121)

<a id="sym-662140"></a>

## UIOSReplayKitControl::StartRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKitControl.h, строка 16 · prototype

```
void UIOSReplayKitControl::StartRecording(bool bMicrophoneEnabled=true)
```

[Разбор связанной реализации](symbols-0663.md#sym-662122)

<a id="sym-662141"></a>

## UIOSReplayKitControl::StopRecording

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKitControl.h, строка 19 · prototype

```
void UIOSReplayKitControl::StopRecording()
```

[Разбор связанной реализации](symbols-0663.md#sym-662123)

<a id="sym-662142"></a>

## UIOSReplayKitControl::StartCaptureToFile

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKitControl.h, строка 22 · prototype

```
void UIOSReplayKitControl::StartCaptureToFile(bool bMicrophoneEnabled=true)
```

[Разбор связанной реализации](symbols-0663.md#sym-662124)

<a id="sym-662143"></a>

## UIOSReplayKitControl::StopCapture

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/Public/IOSReplayKitControl.h, строка 25 · prototype

```
void UIOSReplayKitControl::StopCapture()
```

[Разбор связанной реализации](symbols-0663.md#sym-662125)

<a id="sym-662144"></a>

## FInputDebuggingModule::StartupModule

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDebuggingModule.cpp, строка 14 · function

```
void FInputDebuggingModule::StartupModule()
```

AST · строки 14–31

```
17 Вызывает check(!IInputDebuggingInterface::IsAvailable())
18 Вызывает IModularFeatures::Get().RegisterModularFeature(IInputDebuggingInterface::GetModularFeatureName(), this)
21 Записывает в DrawOnCanvasDelegateHandle значение UDebugDrawService::Register(TEXT("InputDebugVisualizer"), FDebugDrawDelegate::CreateRaw(this, &FInputDebuggingModule::OnDebugDraw))
24 Ветка препроцессора — #if SUPPORT_TOUCH_INPUT_DISPLAY
25   Записывает в TouchInputVisualizer значение MakeShared<FTouchInputVisualizer>()
28 Ветка препроцессора — #if SUPPORT_INPUT_DEVICE_DEBUGGING
29   Записывает в InputDeviceVisualizer значение MakeShared<FInputDeviceDebugTools>()
```

<a id="sym-662145"></a>

## FInputDebuggingModule::ShutdownModule

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDebuggingModule.cpp, строка 33 · function

```
void FInputDebuggingModule::ShutdownModule()
```

AST · строки 33–49

```
36 Ветка препроцессора — #if SUPPORT_TOUCH_INPUT_DISPLAY
37   Вызывает TouchInputVisualizer.Reset()
40 Ветка препроцессора — #if SUPPORT_INPUT_DEVICE_DEBUGGING
41   Вызывает InputDeviceVisualizer.Reset()
45 Вызывает UDebugDrawService::Unregister(DrawOnCanvasDelegateHandle)
48 Вызывает IModularFeatures::Get().UnregisterModularFeature(IInputDebuggingInterface::GetModularFeatureName(), this)
```

<a id="sym-662146"></a>

## FInputDebuggingModule::OnDebugDraw

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDebuggingModule.cpp, строка 52 · function

```
void FInputDebuggingModule::OnDebugDraw(UCanvas * Canvas,class APlayerController * PlayerController)
```

AST · строки 52–58

```
55 Ветка препроцессора — #if SUPPORT_TOUCH_INPUT_DISPLAY
56   Вызывает TouchInputVisualizer->OnDebugDraw(Canvas)
```

<a id="sym-662147"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDebuggingModule.cpp, строка 73 · prototype

```
IMPLEMENT_MODULE(FInputDebuggingModule,InputDebugging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-662148"></a>

## FInputDeviceDebugTools::FInputDeviceDebugTools

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 18 · function

```
FInputDeviceDebugTools::FInputDeviceDebugTools()
```

AST · строки 18–48

```
20 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
21   Вызывает AHUD::OnShowDebugInfo.AddStatic(&FInputDeviceDebugTools::OnShowDebugInfo)
23 Вызывает AddConsoleCommands()
25 Ветка препроцессора — #if WITH_EDITOR
26   Если (ULevelEditorPlaySettings* Settings = GetMutableDefault<ULevelEditorPlaySettings>())
28     Вызывает Settings->SimulatedDeviceMappingPolicyPostEditChange.AddLambda([]() { const ULevelEditorPlaySettings* EditorSettings = GetDefault<ULevelEditorPlaySettings>(); // Notify the device mapper that we have changed and have it re-map input devices if (!EditorSettings->IsSimulateDeviceMappingPolicy()) { // change it back to whatever the default project setting is if (const UInputPlatformSettings* Settings = UInputPlatformSettings::Get()) { IPlatformInputDeviceMapper::Get().HandleInputDevicePolicyChanged(Settings->DeviceMappingPolicy); } } // If the policy is not invalid, then have the device mapper change to whatever it is now set to else { IPlatformInputDeviceMapper::Get().HandleInputDevicePolicyChanged(EditorSettings->GetSimulatedDeviceMappingPolicy()); } })
```

<a id="sym-662149"></a>

## FInputDeviceDebugTools::FInputDeviceDebugTools::__anona1c0ed720102

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 29 · function

```
FInputDeviceDebugTools::FInputDeviceDebugTools::__anona1c0ed720102()
```

Лямбда AST · строки 29–45

```
28 Захват лямбды — []
30 Объявляет — const ULevelEditorPlaySettings* EditorSettings = GetDefault<ULevelEditorPlaySettings>();
32 Если (!EditorSettings->IsSimulateDeviceMappingPolicy())
35   Если (const UInputPlatformSettings* Settings = UInputPlatformSettings::Get())
37     Вызывает IPlatformInputDeviceMapper::Get().HandleInputDevicePolicyChanged(Settings->DeviceMappingPolicy)
41 Иначе
43   Вызывает IPlatformInputDeviceMapper::Get().HandleInputDevicePolicyChanged(EditorSettings->GetSimulatedDeviceMappingPolicy())
```

<a id="sym-662150"></a>

## FInputDeviceDebugTools::~FInputDeviceDebugTools

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 50 · function

```
FInputDeviceDebugTools::~FInputDeviceDebugTools()
```

Передаёт управление RemoveConsoleCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает RemoveConsoleCommands()
```

<a id="sym-662151"></a>

## FInputDeviceDebugTools::AddConsoleCommands

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 55 · function

```
void FInputDeviceDebugTools::AddConsoleCommands()
```

AST · строки 55–70

```
57 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Input.ListAllHardwareDevices"), TEXT("Log all the platform's currently available FHardwareDeviceIdentifier"), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FInputDeviceDebugTools::ListAllKnownHardwareDeviceIdentifier), ECVF_Cheat ))
64 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Input.LogAllConnectedDevices"), TEXT("Log all the platform's currently connected devices from the device mapper"), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FInputDeviceDebugTools::LogAllConnectedDevices), ECVF_Cheat ))
```

<a id="sym-662152"></a>

## FInputDeviceDebugTools::RemoveConsoleCommands

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 72 · function

```
void FInputDeviceDebugTools::RemoveConsoleCommands()
```

AST · строки 72–79

```
75 Перебор — for (IConsoleCommand* Command : ConsoleCommands)
77   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Command)
```

<a id="sym-662153"></a>

## FInputDeviceDebugTools::OnShowDebugInfo

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 81 · function

```
void FInputDeviceDebugTools::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 81–98

```
83 Объявляет — static const FName NAME_DeviceProperty("DeviceProperty");
84 Объявляет — static const FName NAME_HardwareDevice("Devices");
86 Если (Canvas)
88   Если (HUD->ShouldDisplayDebug(NAME_DeviceProperty))
90     Вызывает OnShowDebugDeviceProperties(Canvas)
93   Если (HUD->ShouldDisplayDebug(NAME_HardwareDevice))
95     Вызывает OnShowDebugHardwareDevices(Canvas)
```

<a id="sym-662154"></a>

## FInputDeviceDebugTools::OnShowDebugDeviceProperties

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 100 · function

```
void FInputDeviceDebugTools::OnShowDebugDeviceProperties(UCanvas * Canvas)
```

AST · строки 100–172

```
102 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
105 Вызывает DisplayDebugManager.SetFont(GEngine->GetMediumFont())
106 Вызывает DisplayDebugManager.SetDrawColor(FColor::Orange)
107 Вызывает DisplayDebugManager.DrawString(TEXT("\n\nInput Device Properties"))
109 Объявляет — const UInputDeviceSubsystem* System = UInputDeviceSubsystem::Get();
110 Если (!System)
112   Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
113   Вызывает DisplayDebugManager.DrawString(TEXT("\t\tUInputDeviceSubsystem is not initalized!"))
114   Завершает вызов без значения
117 Если (System->ActiveProperties.IsEmpty())
119   Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
120   Вызывает DisplayDebugManager.DrawString(TEXT("\t \t No active device properties"))
121   Завершает вызов без значения
125 Объявляет — static TMap<FPlatformUserId, TArray<const FActiveDeviceProperty*>> PlatformUserDebugStrings;
127 Вызывает PlatformUserDebugStrings.Empty()
129 Перебор — for (const FActiveDeviceProperty& ActiveProperty : System->ActiveProperties)
131   Вызывает PlatformUserDebugStrings.FindOrAdd(ActiveProperty.PlatformUser).Emplace(&ActiveProperty)
136 Перебор — for (TPair<FPlatformUserId, TArray<const FActiveDeviceProperty*>> Pair : PlatformUserDebugStrings)
138   Объявляет — const FString PlatUserLabel = FString::Printf(TEXT("Platform User %d has %d active Device Properties"), Pair.Key.GetInternalId(), Pair.Value.Num());
142   Вызывает DisplayDebugManager.SetDrawColor(FColor::Yellow)
143   Вызывает DisplayDebugManager.DrawString(PlatUserLabel)
145   Перебор — for (const FActiveDeviceProperty* ActiveProperty: Pair.Value)
148     Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
149     Вызывает DisplayDebugManager.DrawString(ActiveProperty->Property->GetFName().ToString())
152     Вызывает DisplayDebugManager.SetDrawColor(FColor::Silver)
153     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t Property Handle: %s"), *ActiveProperty->PropertyHandle.ToString()))
154     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t Playing on DeviceId: %d"), ActiveProperty->DeviceId.GetId()))
155     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t Flags: \n \t \t \t bLooping: %d \n \t \t \t bIgnoreTimeDilation: %d \n \t \t \t bPlayWhilePaused: %d \n \t \t \t bHasBeenAppliedAtLeastOnce: %d"), ActiveProperty->bLooping, ActiveProperty->bIgnoreTimeDilation, ActiveProperty->bPlayWhilePaused, ActiveProperty->bHasBeenAppliedAtLeastOnce))
160     Если (ActiveProperty->EvaluatedDuration > ActiveProperty->Property->GetDuration())
162       Вызывает DisplayDebugManager.SetDrawColor(FColor::Green)
165     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t Eval Time: %f"), ActiveProperty->EvaluatedDuration))
```

<a id="sym-662155"></a>

## FInputDeviceDebugTools::OnShowDebugHardwareDevices

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 174 · function

```
void FInputDeviceDebugTools::OnShowDebugHardwareDevices(UCanvas * Canvas)
```

AST с фрагментами · строки 174–277

```
176 Объявляет — const UInputDeviceSubsystem* System = UInputDeviceSubsystem::Get();
177 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
179 Вызывает DisplayDebugManager.SetFont(GEngine->GetMediumFont())
181 Если (!System)
183   Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
184   Вызывает DisplayDebugManager.DrawString(TEXT("UInputDeviceSubsystem is not initalized!"))
185   Завершает вызов без значения
188 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
191 Вызывает DisplayDebugManager.SetDrawColor(FColor::Orange)
192 Вызывает DisplayDebugManager.DrawString(TEXT("Input Devices"))
194 Объявляет — TArray<FPlatformUserId> AllUsers;
195 Вызывает DeviceMapper.GetAllActiveUsers(OUT AllUsers)
198 Объявляет — const int32 NumUsers = DeviceMapper.GetAllActiveUsers(AllUsers);
200 Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
201 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Total Platform Users: %d"), NumUsers))
203 Перебор — for (const FPlatformUserId UserId : AllUsers)
205   Объявляет — TArray<FInputDeviceId> AllDevices;
206   Объявляет — const int32 NumDevices = DeviceMapper.GetAllInputDevicesForUser(UserId, OUT AllDevices);
209   Вызывает DisplayDebugManager.SetDrawColor(NumDevices > 0 ? FColor::Green : FColor::Orange)
210   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Platform User '%d' has '%d' input devices"), UserId.GetInternalId(), NumDevices))
212   Перебор — for (const FInputDeviceId DeviceId : AllDevices)
214     Объявляет — static const float InputDeviceLabelXOffset = 10.0f;
215     Объявляет — static const float InputDeviceInfoXOffset = InputDeviceLabelXOffset + 10.0f;
218     Объявляет — const FHardwareDeviceIdentifier Hardware = System->GetInputDeviceHardwareIdentifier(DeviceId);
220     Объявляет — const FString HardwareDeviceInfo = FString::Printf(TEXT("Input Device ID %d \t (%s::%s)"), DeviceId.GetId(), *Hardware.InputClassName.ToString(), *Hardware.HardwareDeviceIdentifier.ToString());
225     Вызывает DisplayDebugManager.SetDrawColor(DeviceId.IsValid() ? FColor::White : FColor::Red)
226     Вызывает DisplayDebugManager.DrawString(HardwareDeviceInfo, InputDeviceLabelXOffset)
230     Если (FSlateApplication::IsInitialized())
232       Объявляет — TOptional<int32> SlateUserId = FSlateApplication::Get().GetUserIndexForInputDevice(DeviceId);
233       Если (SlateUserId.IsSet())
235         Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
236         Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Slate User Index: %d"), SlateUserId.GetValue()), InputDeviceInfoXOffset)
238       Иначе
240         Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
241         Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Slate User Index: INVALID")), InputDeviceInfoXOffset)
247     Объявляет — const EInputDeviceConnectionState DeviceState = DeviceMapper.GetInputDeviceConnectionState(DeviceId);
249     Объявляет — static const TMap<EInputDeviceConnectionState, FColor> ConnectionColorMap = { { EInputDeviceConnectionState::Invalid, FColor::Red }, { EInputDeviceConnectionState::Unknown, FColor::Orange }, { EInputDeviceConnectionState::Disconnected, FColor::Silver }, { EInputDeviceConnectionState::Connected, FColor::Green }, };
257     Объявляет — static const TMap<EInputDeviceConnectionState, FString> ConnectionLabelMap = { { EInputDeviceConnectionState::Invalid, TEXT("INVALID") }, { EInputDeviceConnectionState::Unknown, TEXT("Unknown") }, { EInputDeviceConnectionState::Disconnected, TEXT("Disconnected") }, { EInputDeviceConnectionState::Connected, TEXT("Connected") }, };
265     Если (const FColor* Color = ConnectionColorMap.Find(DeviceState))
267       Вызывает DisplayDebugManager.SetDrawColor(*Color)
270     Если (const FString* Label = ConnectionLabelMap.Find(DeviceState))
272       Вызывает DisplayDebugManager.DrawString(*Label, InputDeviceInfoXOffset)
```

<a id="sym-662156"></a>

## FInputDeviceDebugTools::ListAllKnownHardwareDeviceIdentifier

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 279 · function

```
void FInputDeviceDebugTools::ListAllKnownHardwareDeviceIdentifier(const TArray<FString> & Args,UWorld * World)
```

AST · строки 279–289

```
281 Если (UInputPlatformSettings* System = UInputPlatformSettings::Get())
283   Объявляет — const TArray<FHardwareDeviceIdentifier>& Devices = System->GetHardwareDevices();
284   Перебор — for (const FHardwareDeviceIdentifier& Device : Devices)
286     Вызывает UE_LOGF(LogInputDeviceProperties, Log, "%ls::%ls", *Device.InputClassName.ToString(), *Device.HardwareDeviceIdentifier.ToString())
```

<a id="sym-662157"></a>

## FInputDeviceDebugTools::LogAllConnectedDevices

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 291 · function

```
void FInputDeviceDebugTools::LogAllConnectedDevices(const TArray<FString> & Args,UWorld * World)
```

AST с фрагментами · строки 291–347

```
293 Объявляет — const UInputDeviceSubsystem* System = UInputDeviceSubsystem::Get();
295 Если (!System)
297   Вызывает UE_LOGF(LogInput, Error, "[%s] 'Input.LogAllConnectedDevices' command failed! Unable to find a valid UInputDeviceSubsystem!", __func__)
298   Завершает вызов без значения
301 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
303 Объявляет — TArray<FPlatformUserId> AllUsers;
304 Вызывает DeviceMapper.GetAllActiveUsers(OUT AllUsers)
307 Объявляет — const int32 NumUsers = DeviceMapper.GetAllActiveUsers(AllUsers);
309 Объявляет — FString LogMessage = FString::Printf(TEXT("Total number of active users: %d\n"), NumUsers);
312 Объявляет — const EInputDeviceMappingPolicy MappingPolicy = IPlatformInputDeviceMapper::Get().GetCurrentDeviceMappingPolicy();
314 Объявляет — auto PolicyToString = [](const EInputDeviceMappingPolicy Policy)-> FString { switch (Policy) { case EInputDeviceMappingPolicy::Invalid: return TEXT("Invalid"); case EInputDeviceMappingPolicy::UseManagedPlatformLogin: return TEXT("UseManagedPlatformLogin"); case EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad: return TEXT("PrimaryUserSharesKeyboardAndFirstGamepad"); case EInputDeviceMappingPolicy::CreateUniquePlatformUserForEachDevice: return TEXT("CreateUniquePlatformUserForEachDevice"); case EInputDeviceMappingPolicy::MapAllDevicesToPrimaryUser: return TEXT("MapAllDevicesToPrimaryUser"); } return TEXT("Unknown EInputDeviceMappingPolicy"); };
328 Вызывает LogMessage.Append(FString::Printf(TEXT("Input Device Mapping Policy: %s\n"), *PolicyToString(MappingPolicy)))
331 Перебор — for (const FPlatformUserId UserId : AllUsers)
333   Объявляет — TArray<FInputDeviceId> AllDevices;
334   Объявляет — const int32 NumDevices = DeviceMapper.GetAllInputDevicesForUser(UserId, OUT AllDevices);
336   Вызывает LogMessage.Append(FString::Printf(TEXT("Platform User: %d\t\t %d devices\n"), UserId.GetInternalId(), AllDevices.Num()))
338   Перебор — for (const FInputDeviceId DeviceId : AllDevices)
340     Объявляет — const FHardwareDeviceIdentifier DeviceData = System->GetInputDeviceHardwareIdentifier(DeviceId);
342     Вызывает LogMessage.Append(FString::Printf(TEXT("\tInput Device Id: %d    Hardware Info: %s\n"), DeviceId.GetId(), *DeviceData.ToString()))
346 Вызывает UE_LOGF(LogInput, Log, "[%s] Logging all connected input devices from 'Input.LogAllConnectedDevices' command... \n%ls", __func__, *LogMessage)
```

<a id="sym-662158"></a>

## FInputDeviceDebugTools::LogAllConnectedDevices::__anona1c0ed720202

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.cpp, строка 315 · function

```
FString FInputDeviceDebugTools::LogAllConnectedDevices::__anona1c0ed720202(const EInputDeviceMappingPolicy Policy)
```

Лямбда AST · строки 315–326

```
314 Захват лямбды — []
316 Выбор ветви — switch (Policy)
318   Ветка EInputDeviceMappingPolicy::Invalid
318     Возвращает TEXT("Invalid")
319   Ветка EInputDeviceMappingPolicy::UseManagedPlatformLogin
319     Возвращает TEXT("UseManagedPlatformLogin")
320   Ветка EInputDeviceMappingPolicy::PrimaryUserSharesKeyboardAndFirstGamepad
320     Возвращает TEXT("PrimaryUserSharesKeyboardAndFirstGamepad")
321   Ветка EInputDeviceMappingPolicy::CreateUniquePlatformUserForEachDevice
321     Возвращает TEXT("CreateUniquePlatformUserForEachDevice")
322   Ветка EInputDeviceMappingPolicy::MapAllDevicesToPrimaryUser
322     Возвращает TEXT("MapAllDevicesToPrimaryUser")
325 Возвращает TEXT("Unknown EInputDeviceMappingPolicy")
```

<a id="sym-662159"></a>

## FInputDeviceDebugTools::FInputDeviceDebugTools

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 27 · prototype

```
FInputDeviceDebugTools::FInputDeviceDebugTools()
```

[Разбор связанной реализации](symbols-0663.md#sym-662148)

<a id="sym-662160"></a>

## FInputDeviceDebugTools::~FInputDeviceDebugTools

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 28 · prototype

```
FInputDeviceDebugTools::~FInputDeviceDebugTools()
```

[Разбор связанной реализации](symbols-0663.md#sym-662150)

<a id="sym-662161"></a>

## FInputDeviceDebugTools::FInputDeviceDebugTools

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 31 · prototype

```
FInputDeviceDebugTools::FInputDeviceDebugTools(const FInputDeviceDebugTools & Other)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-662162"></a>

## FInputDeviceDebugTools::FInputDeviceDebugTools

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 32 · prototype

```
FInputDeviceDebugTools::FInputDeviceDebugTools(FInputDeviceDebugTools && Other)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-662163"></a>

## FInputDeviceDebugTools::AddConsoleCommands

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 36 · prototype

```
void FInputDeviceDebugTools::AddConsoleCommands()
```

[Разбор связанной реализации](symbols-0663.md#sym-662151)

<a id="sym-662164"></a>

## FInputDeviceDebugTools::RemoveConsoleCommands

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 37 · prototype

```
void FInputDeviceDebugTools::RemoveConsoleCommands()
```

[Разбор связанной реализации](symbols-0663.md#sym-662152)

<a id="sym-662165"></a>

## FInputDeviceDebugTools::OnShowDebugInfo

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 39 · prototype

```
void FInputDeviceDebugTools::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0663.md#sym-662153)

<a id="sym-662166"></a>

## FInputDeviceDebugTools::OnShowDebugDeviceProperties

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 41 · prototype

```
void FInputDeviceDebugTools::OnShowDebugDeviceProperties(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0663.md#sym-662154)

<a id="sym-662167"></a>

## FInputDeviceDebugTools::OnShowDebugHardwareDevices

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 43 · prototype

```
void FInputDeviceDebugTools::OnShowDebugHardwareDevices(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0663.md#sym-662155)

<a id="sym-662168"></a>

## FInputDeviceDebugTools::ListAllKnownHardwareDeviceIdentifier

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 46 · prototype

```
void FInputDeviceDebugTools::ListAllKnownHardwareDeviceIdentifier(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0663.md#sym-662156)

Комментарий исходника

```
Log all the platform's currently available FHardwareDeviceIdentifier
```

<a id="sym-662169"></a>

## FInputDeviceDebugTools::LogAllConnectedDevices

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/InputDeviceDebugTools.h, строка 48 · prototype

```
void FInputDeviceDebugTools::LogAllConnectedDevices(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0663.md#sym-662157)

<a id="sym-662170"></a>

## FTouchInputVisualizer::FTouchInputVisualizer

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.cpp, строка 23 · function

```
FTouchInputVisualizer::FTouchInputVisualizer()
```

AST · строки 23–39

```
25 Если (!IsRunningCommandlet() && !IsRunningDedicatedServer())
28   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { FSlateApplication::Get().RegisterInputPreProcessor(AsShared()); })
34   Вызывает FCoreDelegates::OnEnginePreExit.AddLambda([this]() { FSlateApplication::Get().UnregisterInputPreProcessor(AsShared()); })
```

<a id="sym-662171"></a>

## FTouchInputVisualizer::FTouchInputVisualizer::__anond5dd3abb0102

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.cpp, строка 29 · function

```
FTouchInputVisualizer::FTouchInputVisualizer::__anond5dd3abb0102()
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [this]
30 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(AsShared())
```

<a id="sym-662172"></a>

## FTouchInputVisualizer::FTouchInputVisualizer::__anond5dd3abb0202

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.cpp, строка 35 · function

```
FTouchInputVisualizer::FTouchInputVisualizer::__anond5dd3abb0202()
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this]
36 Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(AsShared())
```

<a id="sym-662173"></a>

## FTouchInputVisualizer::HandleMouseMoveEvent

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.cpp, строка 42 · function

```
bool FTouchInputVisualizer::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 42–50

```
44 Если (MouseEvent.IsTouchEvent())
46   Вызывает DebugTouchPoints.Add(MouseEvent.GetPointerIndex(), FDebugTouchPoint( MouseEvent.GetScreenSpacePosition(), MouseEvent.GetTouchForce() ))
49 Возвращает false
```

<a id="sym-662174"></a>

## FTouchInputVisualizer::HandleMouseButtonDownEvent

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.cpp, строка 52 · function

```
bool FTouchInputVisualizer::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 52–60

```
54 Если (MouseEvent.IsTouchEvent())
56   Вызывает DebugTouchPoints.Add( MouseEvent.GetPointerIndex(), FDebugTouchPoint( MouseEvent.GetScreenSpacePosition(), MouseEvent.GetTouchForce() ))
59 Возвращает false
```

<a id="sym-662175"></a>

## FTouchInputVisualizer::HandleMouseButtonUpEvent

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.cpp, строка 62 · function

```
bool FTouchInputVisualizer::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 62–70

```
64 Если (MouseEvent.IsTouchEvent())
66   Вызывает DebugTouchPoints.Remove( MouseEvent.GetPointerIndex() )
69 Возвращает false
```

<a id="sym-662176"></a>

## FTouchInputVisualizer::OnDebugDraw

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.cpp, строка 73 · function

```
void FTouchInputVisualizer::OnDebugDraw(UCanvas * Canvas)
```

AST · строки 73–119

```
75 Если (GInputEnableTouchDebugVisualizer)
78   Объявляет — const FVector Scale(Canvas->ClipX / Canvas->SizeX, Canvas->ClipY / Canvas->SizeY, 1.0);
79   Вызывает Canvas->Canvas->PushRelativeTransform(FScaleMatrix(Scale))
82   Объявляет — static const FColor Color = FColor::Yellow;
83   Объявляет — static const int32 NumSides = 20;
84   Объявляет — static const float LineThickness = 3.0f;
85   Объявляет — static const float AngleDelta = TWO_PI / NumSides;
87   Объявляет — const float MaxRadius = (Canvas->SizeX * 0.02);
88   Перебор — for (auto& Itr : DebugTouchPoints)
90     Объявляет — const FDebugTouchPoint& TouchPoint = Itr.Value;
91     Объявляет — FVector2D Center = TouchPoint.Center;
92     Ветка препроцессора — #if WITH_EDITOR
93       Если (GEngine && GEngine->GameViewport)
95         Если (const SViewport* GameViewportWidget = GEngine->GameViewport->GetGameViewportWidget().Get())
98           Записывает в Center значение TouchPoint.Center - GameViewportWidget->GetCachedGeometry().GetAbsolutePosition()
102     Объявляет — const float Radius = MaxRadius * (1.0f + TouchPoint.Pressure);
104     Объявляет — FVector2D LastVertex = Center + (FVector2D::UnitX() * Radius);
105     Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
107       Объявляет — const FVector2D Vertex = Center + (FVector2D::UnitX() * FMath::Cos(AngleDelta * (SideIndex + 1)) + FVector2D::UnitY() * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
108       Объявляет — FCanvasLineItem LineItem(LastVertex, Vertex);
109       Записывает в LineItem.LineThickness значение LineThickness
110       Вызывает LineItem.SetColor(Color)
111       Вызывает Canvas->DrawItem(LineItem)
112       Записывает в LastVertex значение Vertex
117   Вызывает Canvas->Canvas->PopTransform()
```

<a id="sym-662177"></a>

## FTouchInputVisualizer::FTouchInputVisualizer

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 17 · prototype

```
FTouchInputVisualizer::FTouchInputVisualizer()
```

[Разбор связанной реализации](symbols-0663.md#sym-662170)

<a id="sym-662178"></a>

## FTouchInputVisualizer::~FTouchInputVisualizer

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 18 · prototype

```
FTouchInputVisualizer::~FTouchInputVisualizer()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-662179"></a>

## FTouchInputVisualizer::OnDebugDraw

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 20 · prototype

```
void FTouchInputVisualizer::OnDebugDraw(class UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0663.md#sym-662176)

<a id="sym-662180"></a>

## FTouchInputVisualizer::Tick

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 24 · function

```
void FTouchInputVisualizer::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-662181"></a>

## FTouchInputVisualizer::HandleMouseMoveEvent

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 25 · prototype

```
bool FTouchInputVisualizer::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0663.md#sym-662173)

<a id="sym-662182"></a>

## FTouchInputVisualizer::HandleMouseButtonDownEvent

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 26 · prototype

```
bool FTouchInputVisualizer::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0663.md#sym-662174)

<a id="sym-662183"></a>

## FTouchInputVisualizer::HandleMouseButtonUpEvent

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 27 · prototype

```
bool FTouchInputVisualizer::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0663.md#sym-662175)

<a id="sym-662184"></a>

## FTouchInputVisualizer::FDebugTouchPoint::FDebugTouchPoint

Plugins/Runtime/InputDebugging/Source/InputDebugging/Private/TouchInputVisualizer.h, строка 31 · function

```
FTouchInputVisualizer::FDebugTouchPoint::FDebugTouchPoint(const FVector2D & Center,float Pressure)
```

AST · строки 31–35

```
33 Записывает в this->Center значение Center
34 Записывает в this->Pressure значение Pressure
```

<a id="sym-662185"></a>

## FInputDebuggerSlateStyle::FInputDebuggerSlateStyle

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 22 · function

```
FInputDebuggerSlateStyle::FInputDebuggerSlateStyle()
```

AST · строки 22–34

```
23 Инициализирует — : FSlateStyleSet("InputDebugger")
25 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
27 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
28 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
31 Объявляет — static const FVector2D Icon40x40 = FVector2D(40.0f, 40.0f);
33 Вызывает Set("InputDebugger.Gamepad", new IMAGE_BRUSH_SVG("Starship/AssetIcons/PlayerController_16", Icon40x40))
```

<a id="sym-662186"></a>

## FInputDebuggingEditorModule::StartupModule

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 37 · function

```
void FInputDebuggingEditorModule::StartupModule()
```

AST · строки 37–50

```
39 Если (!FApp::HasProjectName())
41   Завершает вызов без значения
45 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().AddRaw(this, &FInputDebuggingEditorModule::OnInputDeviceConnectionChange)
48 Записывает в StyleSet значение MakeShared<FInputDebuggerSlateStyle>()
49 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-662187"></a>

## FInputDebuggingEditorModule::ShutdownModule

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 52 · function

```
void FInputDebuggingEditorModule::ShutdownModule()
```

AST · строки 52–67

```
54 Если (!FApp::HasProjectName())
56   Завершает вызов без значения
60 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().RemoveAll(this)
63 Если (StyleSet.IsValid())
65   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-662188"></a>

## FInputDebuggingEditorModule::ConnectionStateToText

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 69 · function

```
const FText & FInputDebuggingEditorModule::ConnectionStateToText(const EInputDeviceConnectionState NewConnectionState)
```

Границы Ctags · строки 69–92

```
72 Объявляет — static const FText InvalidLabel = LOCTEXT("InvalidStateLabel", "is in an invalid state");
73 Объявляет — static const FText DisconnectedLabel = LOCTEXT("DisconnectedStateLabel", "has been disconnected");
74 Объявляет — static const FText ConnectedLabel = LOCTEXT("ConnectedStateLabel", "has been connected.");
75 Объявляет — static const FText UnknownLabel = LOCTEXT("UnknownStateLabel", "has an unknown state!");
77 Выбор ветви — switch (NewConnectionState)
79   Ветка EInputDeviceConnectionState::Invalid
80     Возвращает InvalidLabel
82   Ветка EInputDeviceConnectionState::Disconnected
83     Возвращает DisconnectedLabel
85   Ветка EInputDeviceConnectionState::Connected
86     Возвращает ConnectedLabel
88   Ветка EInputDeviceConnectionState::Unknown
89   Ветка default
90     Возвращает UnknownLabel
```

<a id="sym-662189"></a>

## FInputDebuggingEditorModule::OnInputDeviceConnectionChange

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 94 · function

```
void FInputDebuggingEditorModule::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

AST · строки 94–160

```
97 Операция — struct Local { static bool ShouldSuppressModal() { bool bSuppressNotification = false; GConfig->GetBool(TEXT("InputDebuggingEditor"), TEXT("SuppressInputDeviceConnectionChangeNotification"), bSuppressNotification, GEditorPerProjectIni); return bSuppressNotification; } static ECheckBoxState GetDontAskAgainCheckBoxState() { // Check the config for any preferences return ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } static void OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState) { // If the user selects to not show this again, set that in the config so we know about it in between sessions const bool bSuppressNotification = (NewState == ECheckBoxState::Checked); GConfig->SetBool(TEXT("InputDebuggingEditor"), TEXT("SuppressInputDeviceConnectionChangeNotification"), bSuppressNotification, GEditorPerProjectIni); } }
122 Если (Local::ShouldSuppressModal())
124   Завершает вызов без значения
128 Объявляет — FFormatNamedArguments MainMessageArgs;
129 Вызывает MainMessageArgs.Add(TEXT("StateMessage"), ConnectionStateToText(NewConnectionState))
130 Объявляет — const FText Message = FText::Format(LOCTEXT("InputDeviceConnectionChangeMessage", "An input device {StateMessage}"), MainMessageArgs);
133 Объявляет — FFormatNamedArguments SubMessageArgs;
134 Вызывает SubMessageArgs.Add(TEXT("PlatformUser"), PlatformUserId.GetInternalId())
135 Вызывает SubMessageArgs.Add(TEXT("DeviceId"), InputDeviceId.GetId())
137 Объявляет — const FHardwareDeviceIdentifier Hardware = UInputDeviceSubsystem::Get()->GetInputDeviceHardwareIdentifier(InputDeviceId);
138 Вызывает SubMessageArgs.Add(TEXT("HardwareDeviceID"), FText::FromString(Hardware.ToString()))
140 Объявляет — const FText SubMessage = FText::Format(LOCTEXT("InputDeviceConnectionChangeSubMessage", "Platform User ID: {PlatformUser}\nDevice ID: {DeviceId}\nType: {HardwareDeviceID}"), SubMessageArgs);
143 Объявляет — FNotificationInfo* Info = new FNotificationInfo(Message);
144 Записывает в Info->SubText значение SubMessage
145 Записывает в Info->ExpireDuration значение 5.0f
146 Записывает в Info->bFireAndForget значение true
149 Если (StyleSet)
151   Записывает в Info->Image значение StyleSet->GetBrush(TEXT("InputDebugger.Gamepad"))
155 Записывает в Info->CheckBoxState значение TAttribute<ECheckBoxState>::Create(&Local::GetDontAskAgainCheckBoxState)
156 Записывает в Info->CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic(&Local::OnDontAskAgainCheckBoxStateChanged)
157 Записывает в Info->CheckBoxText значение NSLOCTEXT("ModalDialogs", "DefaultCheckBoxMessage", "Don't show this again")
159 Вызывает FSlateNotificationManager::Get().QueueNotification(Info)
```

<a id="sym-662190"></a>

## FInputDebuggingEditorModule::OnInputDeviceConnectionChange::Local::ShouldSuppressModal

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 100 · function

```
bool FInputDebuggingEditorModule::OnInputDeviceConnectionChange::Local::ShouldSuppressModal()
```

AST · строки 100–105

```
102 Объявляет — bool bSuppressNotification = false;
103 Вызывает GConfig->GetBool(TEXT("InputDebuggingEditor"), TEXT("SuppressInputDeviceConnectionChangeNotification"), bSuppressNotification, GEditorPerProjectIni)
104 Возвращает bSuppressNotification
```

<a id="sym-662191"></a>

## FInputDebuggingEditorModule::OnInputDeviceConnectionChange::Local::GetDontAskAgainCheckBoxState

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 107 · function

```
ECheckBoxState FInputDebuggingEditorModule::OnInputDeviceConnectionChange::Local::GetDontAskAgainCheckBoxState()
```

AST · строки 107–111

```
110 Возвращает ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-662192"></a>

## FInputDebuggingEditorModule::OnInputDeviceConnectionChange::Local::OnDontAskAgainCheckBoxStateChanged

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 113 · function

```
void FInputDebuggingEditorModule::OnInputDeviceConnectionChange::Local::OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState)
```

AST · строки 113–118

```
116 Объявляет — const bool bSuppressNotification = (NewState == ECheckBoxState::Checked);
117 Вызывает GConfig->SetBool(TEXT("InputDebuggingEditor"), TEXT("SuppressInputDeviceConnectionChangeNotification"), bSuppressNotification, GEditorPerProjectIni)
```

<a id="sym-662193"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Private/InputDebuggingEditorModule.cpp, строка 162 · prototype

```
IMPLEMENT_MODULE(FInputDebuggingEditorModule,InputDebuggingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-662194"></a>

## FInputDebuggingEditorModule::StartupModule

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Public/InputDebuggingEditorModule.h, строка 14 · prototype

```
void FInputDebuggingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662186)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-662195"></a>

## FInputDebuggingEditorModule::ShutdownModule

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Public/InputDebuggingEditorModule.h, строка 15 · prototype

```
void FInputDebuggingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662187)

<a id="sym-662196"></a>

## FInputDebuggingEditorModule::ConnectionStateToText

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Public/InputDebuggingEditorModule.h, строка 22 · prototype

```
const FText & FInputDebuggingEditorModule::ConnectionStateToText(const EInputDeviceConnectionState NewConnectionState)
```

[Разбор связанной реализации](symbols-0663.md#sym-662188)

Комментарий исходника

```
Returns an FText label for the given input device connection state
```

<a id="sym-662197"></a>

## FInputDebuggingEditorModule::OnInputDeviceConnectionChange

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/Public/InputDebuggingEditorModule.h, строка 25 · prototype

```
void FInputDebuggingEditorModule::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

[Разбор связанной реализации](symbols-0663.md#sym-662189)

Комментарий исходника

```
Callback for when an input device has a connection state change (New gamepad plugged in, unplugged, etc)
```

<a id="sym-662198"></a>

## UClientInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ClientInstancedActorsSpawnerSubsystem.cpp, строка 16 · function

```
bool UClientInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 16–27

```
18 Если (!Super::ShouldCreateSubsystem(Outer))
20   Возвращает false
25 Объявляет — UWorld* World = Cast<UWorld>(Outer);
26 Возвращает (World != nullptr && World->GetNetMode() == NM_Client)
```

<a id="sym-662199"></a>

## UClientInstancedActorsSpawnerSubsystem::SpawnActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ClientInstancedActorsSpawnerSubsystem.cpp, строка 29 · function

```
ESpawnRequestStatus UClientInstancedActorsSpawnerSubsystem::SpawnActor(const FSpawnArgs & Args,FActorSpawnParameters & InOutSpawnParameters) const
```

AST · строки 29–43

```
40 Вызывает ensureMsgf(false, TEXT("UClientInstancedActorsSpawnerSubsystem::SpawnActor unexpectedly called on client where we shouldn't ever be trying to spawn new actors."))
42 Возвращает ESpawnRequestStatus::Pending
```

<a id="sym-662200"></a>

## UClientInstancedActorsSpawnerSubsystem::ReleaseActorToPool

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ClientInstancedActorsSpawnerSubsystem.cpp, строка 45 · function

```
bool UClientInstancedActorsSpawnerSubsystem::ReleaseActorToPool(AActor * Actor)
```

AST · строки 45–53

```
50 Вызывает ensureMsgf(false, TEXT("UClientInstancedActorsSpawnerSubsystem::ReleaseActorToPool unexpectedly called on client where we shouldn't ever be trying to destroy actors."))
52 Возвращает true
```

<a id="sym-662201"></a>

## UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureActivating

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameFeatureAction_ConfigureInstancedActors.cpp, строка 11 · function

```
void UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

AST · строки 11–16

```
13 Вызывает Super::OnGameFeatureActivating(Context)
15 Вызывает GetMutableDefault<UInstancedActorsProjectSettings>()->RegisterConfigOverride(*this, ConfigOverride)
```

<a id="sym-662202"></a>

## UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureDeactivating

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameFeatureAction_ConfigureInstancedActors.cpp, строка 18 · function

```
void UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 18–23

```
20 Вызывает GetMutableDefault<UInstancedActorsProjectSettings>()->UnregisterConfigOverride(*this)
22 Вызывает Super::OnGameFeatureDeactivating(Context)
```

<a id="sym-662203"></a>

## UE::InstancedActors::Debug::GetEntityFromActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 26 · function

```
FMassEntityHandle UE::InstancedActors::Debug::GetEntityFromActor(const AActor & Actor,const UMassAgentComponent * & OutMassAgentComponent)
```

AST · строки 26–39

```
28 Объявляет — FMassEntityHandle EntityHandle;
29 Если (const UMassAgentComponent* AgentComp = Actor.FindComponentByClass<UMassAgentComponent>())
31   Записывает в EntityHandle значение AgentComp->GetEntityHandle()
32   Записывает в OutMassAgentComponent значение AgentComp
34 Иначе
34   Если (UMassActorSubsystem* ActorSubsystem = UWorld::GetSubsystem<UMassActorSubsystem>(Actor.GetWorld()))
36     Записывает в EntityHandle значение ActorSubsystem->GetEntityHandleFromActor(&Actor)
38 Возвращает EntityHandle
```

<a id="sym-662204"></a>

## FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 46 · function

```
FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors()
```

AST · строки 46–61

```
48 Записывает в bShowOnlyWithDebugActor значение false
50 Записывает в OnEntitySelectedHandle значение FMassDebugger::OnEntitySelectedDelegate.AddRaw(this, &FGameplayDebuggerCategory_InstancedActors::OnEntitySelected)
52 Записывает в ToggleDebugLocalIAMsInputIndex значение GetNumInputHandlers()
53 Вызывает BindKeyPress(EKeys::L.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_InstancedActors::OnToggleDebugLocalIAMs, EGameplayDebuggerInputMode::Local)
55 Если (ConsoleCommands.Num() == 0)
57   Вызывает ConsoleCommands.Emplace(TEXT("gdt.ia.ToggleDebugLocalIAMs"), TEXT(""), FConsoleCommandWithWorldDelegate::CreateLambda([](UWorld* InWorld) { OnToggleDebugLocalIAMsBroadcast.Broadcast(InWorld); }))
60 Вызывает ConsoleCommandHandles.Add(FDelegateHandlePair(&OnToggleDebugLocalIAMsBroadcast, OnToggleDebugLocalIAMsBroadcast.AddLambda([this](UWorld* InWorld) { if (InWorld == GetWorldFromReplicator()) { OnToggleDebugLocalIAMs(); }})))
```

<a id="sym-662205"></a>

## FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors::__anon94e77f430102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 57 · function

```
FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors::__anon94e77f430102(UWorld* InWorld)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Вызывает OnToggleDebugLocalIAMsBroadcast.Broadcast(InWorld)
```

<a id="sym-662206"></a>

## FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors::__anon94e77f430202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 60 · function

```
FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors::__anon94e77f430202(UWorld* InWorld)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Если (InWorld == GetWorldFromReplicator())
60   Вызывает OnToggleDebugLocalIAMs()
```

<a id="sym-662207"></a>

## FGameplayDebuggerCategory_InstancedActors::~FGameplayDebuggerCategory_InstancedActors

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 63 · function

```
FGameplayDebuggerCategory_InstancedActors::~FGameplayDebuggerCategory_InstancedActors()
```

Передаёт управление FMassDebugger::OnEntitySelectedDelegate.Remove с аргументами OnEntitySelectedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает FMassDebugger::OnEntitySelectedDelegate.Remove(OnEntitySelectedHandle)
```

<a id="sym-662208"></a>

## FGameplayDebuggerCategory_InstancedActors::MakeInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 68 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_InstancedActors::MakeInstance()
```

AST · строки 68–71

```
70 Возвращает MakeShareable(new FGameplayDebuggerCategory_InstancedActors())
```

<a id="sym-662209"></a>

## FGameplayDebuggerCategory_InstancedActors::SetCachedEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 73 · function

```
void FGameplayDebuggerCategory_InstancedActors::SetCachedEntity(const FMassEntityHandle Entity,const FMassEntityManager & EntityManager)
```

AST · строки 73–79

```
75 Если (CachedEntity != Entity)
77   Вызывает FMassDebugger::SelectEntity(EntityManager, Entity)
```

<a id="sym-662210"></a>

## FGameplayDebuggerCategory_InstancedActors::ClearCachedEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 81 · function

```
void FGameplayDebuggerCategory_InstancedActors::ClearCachedEntity()
```

AST · строки 81–84

```
83 Записывает в CachedEntity значение FMassEntityHandle()
```

<a id="sym-662211"></a>

## FGameplayDebuggerCategory_InstancedActors::OnEntitySelected

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 86 · function

```
void FGameplayDebuggerCategory_InstancedActors::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

AST · строки 86–116

```
88 Объявляет — UWorld* World = EntityManager.GetWorld();
89 Если (World != GetWorldFromReplicator())
92   Завершает вызов без значения
95 Объявляет — AActor* BestActor = nullptr;
96 Если (EntityHandle.IsSet() && EntityManager.IsEntityValid(EntityHandle) && World)
98   Если (const UMassActorSubsystem* ActorSubsystem = World->GetSubsystem<UMassActorSubsystem>())
100     Записывает в BestActor значение ActorSubsystem->GetActorFromHandle(EntityHandle)
102   Если (BestActor == nullptr)
104     Объявляет — UInstancedActorsData* InstancedActorData = UInstancedActorsData::GetInstanceDataForEntity(EntityManager, EntityHandle);
105     Если (InstancedActorData)
107       Записывает в BestActor значение InstancedActorData->GetManager()
112 Записывает в CachedEntity значение EntityHandle
113 Записывает в CachedDebugActor значение BestActor
114 Вызывает check(GetReplicator())
115 Вызывает GetReplicator()->SetDebugActor(BestActor)
```

<a id="sym-662212"></a>

## FGameplayDebuggerCategory_InstancedActors::OnToggleDebugLocalIAMs

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 118 · function

```
void FGameplayDebuggerCategory_InstancedActors::OnToggleDebugLocalIAMs()
```

AST · строки 118–141

```
122 Если (IsCategoryAuth())
124   Завершает вызов без значения
127 Вызывает ResetReplicatedData()
128 Записывает в bDebugLocalIAMs значение !bDebugLocalIAMs
129 Записывает в bAllowLocalDataCollection значение bDebugLocalIAMs
131 Объявляет — const EGameplayDebuggerInputMode NewInputMode = bDebugLocalIAMs ? EGameplayDebuggerInputMode::Local : EGameplayDebuggerInputMode::Replicated;
132 Цикл — for (int32 HandlerIndex = 0; HandlerIndex < GetNumInputHandlers(); ++HandlerIndex)
134   Если (HandlerIndex != ToggleDebugLocalIAMsInputIndex)
136     Записывает в GetInputHandler(HandlerIndex).Mode значение NewInputMode
140 Вызывает CachedEntity.Reset()
```

<a id="sym-662213"></a>

## FGameplayDebuggerCategory_InstancedActors::CollectData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 143 · function

```
void FGameplayDebuggerCategory_InstancedActors::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 143–232

```
145 Если (bAllowLocalDataCollection)
147   Вызывает ResetReplicatedData()
151 Если (IsCategoryAuth() != IsCategoryLocal())
153   Вызывает AddTextLine(FString::Printf(TEXT("Source: {yellow}%s{white}"), bDebugLocalIAMs ? TEXT("LOCAL") : TEXT("REMOTE")))
156 Объявляет — UWorld* World = GetDataWorld(OwnerPC, DebugActor);
157 Вызывает check(World)
159 Объявляет — UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(World);
160 Если (EntitySubsystem == nullptr)
162   Вызывает AddTextLine(FString::Printf(TEXT("{Red}EntitySubsystem instance is missing")))
163   Завершает вызов без значения
165 Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
167 Объявляет — const UMassAgentComponent* AgentComp = nullptr;
169 Если (bAllowLocalDataCollection)
171   Записывает в DebugActor значение CachedDebugActor
174 Если (DebugActor)
176   Если (!DebugActor->IsA<AInstancedActorsManager>())
178     Объявляет — const FMassEntityHandle EntityHandle = UE::InstancedActors::Debug::GetEntityFromActor(*DebugActor, AgentComp);
179     Вызывает SetCachedEntity(EntityHandle, EntityManager)
181   Записывает в CachedDebugActor значение DebugActor
183 Иначе
183   Если (CachedDebugActor)
185     Вызывает ClearCachedEntity()
186     Записывает в CachedDebugActor значение nullptr
188   Иначе
188     Если (CachedEntity.IsValid() == true && EntityManager.IsEntityValid(CachedEntity) == false)
190       Вызывает ClearCachedEntity()
193 Если (CachedEntity.IsValid() && EntityManager.IsEntityValid(CachedEntity))
195   Объявляет — FMassEntityView EntityView(EntityManager, CachedEntity);
197   Объявляет — FInstancedActorsFragment* InstancedActorFragment = EntityView.GetFragmentDataPtr<FInstancedActorsFragment>();
198   Если (InstancedActorFragment)
200     Вызывает AddTextLine(FString::Printf(TEXT("{Green}IA Entity: {White}%s"), *CachedEntity.DebugGetDescription()))
201     Если (InstancedActorFragment->InstanceData.IsValid())
203       Объявляет — UInstancedActorsData& InstancedActorData = *InstancedActorFragment->InstanceData;
205       Вызывает AddTextLine(FString::Printf(TEXT("{Green}IAM: {White}%s"), *InstancedActorData.GetManagerChecked().GetName()))
206       Вызывает AddTextLine(FString::Printf(TEXT("{Green}IAD: {White}%s"), *InstancedActorData.GetDebugName(/*bCompact*/true)))
208       Если (const FInstancedActorsSettings* Settings = InstancedActorData.GetSettingsPtr<const FInstancedActorsSettings>())
210         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Settings: {White}%s"), *Settings->DebugToString()))
212       Иначе
214         Вызывает AddTextLine(FString::Printf(TEXT("{Green}Settings: {Red}None")))
216       Вызывает InstancedActorData.ForEachVisualization([&](uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization) { FString VisualizationString; FInstancedActorsVisualizationInfo::StaticStruct()->ExportText(VisualizationString, &Visualization, /*Defaults*/nullptr, /*OwnerObject*/&InstancedActorData, PPF_None, /*ExportRootScope*/nullptr); AddTextLine(FString::Printf(TEXT("{Green}Visualization %u: {White}%s"), VisualizationIndex, *VisualizationString)); return true; })
225     Иначе
227       Вызывает AddTextLine(FString::Printf(TEXT("{Green}IAD: {Red}None")))
229     Вызывает AddTextLine(FString::Printf(TEXT("{Green}Index: {White}%s"), *InstancedActorFragment->InstanceIndex.GetDebugName()))
```

<a id="sym-662214"></a>

## FGameplayDebuggerCategory_InstancedActors::CollectData::__anon94e77f430302

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/GameplayDebuggerCategory_InstancedActors.cpp, строка 217 · function

```
FGameplayDebuggerCategory_InstancedActors::CollectData::__anon94e77f430302(uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization)
```

Лямбда AST · строки 217–223

```
216 Захват лямбды — [&]
218 Объявляет — FString VisualizationString;
219 Вызывает FInstancedActorsVisualizationInfo::StaticStruct()->ExportText(VisualizationString, &Visualization, /*Defaults*/nullptr, /*OwnerObject*/&InstancedActorData, PPF_None, /*ExportRootScope*/nullptr)
220 Вызывает AddTextLine(FString::Printf(TEXT("{Green}Visualization %u: {White}%s"), VisualizationIndex, *VisualizationString))
222 Возвращает true
```

<a id="sym-662215"></a>

## UE::InstancedActors::GetDetailedLODTags

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsCommands.cpp, строка 28 · function

```
FMassTagBitSet & UE::InstancedActors::GetDetailedLODTags()
```

Границы Ctags с фрагментами · строки 28–41

```
30 Объявляет — static FMassTagBitSet DetailedLODTags = UE::Mass::Utils::ConstructTagBitSet<EMassCommandCheckTime::CompileTimeCheck , FMassDistanceLODProcessorTag // UMassDistanceLODProcessor requirement , FMassCollectDistanceLODViewerInfoTag // UMassLODDistanceCollectorProcessor requirement , FMassStationaryISMSwitcherProcessorTag // UMassStationaryISMSwitcherProcessor requirement , FInstancedActorsVisualizationProcessorTag // UInstancedActorsVisualizationProcessor requirement #if INSTANCEDACTORS_AS_SMARTOBJECTS , FMassInActiveSmartObjectsRangeTag #endif // INSTANCEDACTORS_AS_SMARTOBJECTS >();
40 Возвращает DetailedLODTags
```

<a id="sym-662216"></a>

## UE::InstancedActors::FBulkLODTagsChangeCommandBase::Add

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsCommands.cpp, строка 43 · function

```
void UE::InstancedActors::FBulkLODTagsChangeCommandBase::Add(TNotNull<UInstancedActorsData * > InstanceData,EInstancedActorsBulkLOD NewLOD)
```

AST · строки 43–47

```
45 Вызывает Super::Add(InstanceData->Entities)
46 Вызывает IADataToNotify.Emplace(InstanceData, NewLOD)
```

<a id="sym-662217"></a>

## UE::InstancedActors::FBulkLODTagsChangeCommandBase::Run

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsCommands.cpp, строка 49 · function

```
void UE::InstancedActors::FBulkLODTagsChangeCommandBase::Run(FMassEntityManager & EntityManager)
```

AST · строки 49–61

```
51 Вызывает Super::Run(EntityManager)
53 Перебор — for (auto Pair : IADataToNotify)
55   Объявляет — UInstancedActorsData* IAData = Pair.Get<0>().Get();
56   Объявляет — const EInstancedActorsBulkLOD LOD = Pair.Get<1>();
59   Вызывает IAData->OnBulkLODChanged(LOD)
```

<a id="sym-662218"></a>

## UE::InstancedActors::FBulkLODTagsChangeCommandBase::Reset

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsCommands.cpp, строка 63 · function

```
void UE::InstancedActors::FBulkLODTagsChangeCommandBase::Reset()
```

AST · строки 63–67

```
65 Вызывает Super::Reset()
66 Вызывает IADataToNotify.Reset()
```

<a id="sym-662219"></a>

## UE::InstancedActors::FEnableDetailedLODCommand::FEnableDetailedLODCommand

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsCommands.cpp, строка 69 · function

```
UE::InstancedActors::FEnableDetailedLODCommand::FEnableDetailedLODCommand()
```

AST · строки 69–75

```
70 Инициализирует — : Super(EMassCommandOperationType::Add , GetDetailedLODTags() , FMassTagBitSet{} DEBUG_NAME("DetailedLODEnable"))
74 Пустое тело функции.
```

<a id="sym-662220"></a>

## UE::InstancedActors::FEnableBatchLODCommand::FEnableBatchLODCommand

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsCommands.cpp, строка 77 · function

```
UE::InstancedActors::FEnableBatchLODCommand::FEnableBatchLODCommand()
```

AST · строки 77–83

```
78 Инициализирует — : Super(EMassCommandOperationType::Remove , FMassTagBitSet{} , GetDetailedLODTags() DEBUG_NAME("BatchLODEnable"))
82 Пустое тело функции.
```

<a id="sym-662221"></a>

## UInstancedActorsComponent::UInstancedActorsComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 14 · function

```
UInstancedActorsComponent::UInstancedActorsComponent()
```

Выполняет присваивание bWantsInitializeComponent из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-662222"></a>

## UInstancedActorsComponent::OnServerPreSpawnInitForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 19 · function

```
void UInstancedActorsComponent::OnServerPreSpawnInitForInstance(FInstancedActorsInstanceHandle InInstanceHandle)
```

Выполняет присваивание InstanceHandle из InInstanceHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в InstanceHandle значение InInstanceHandle
```

<a id="sym-662223"></a>

## UInstancedActorsComponent::InitializeComponentForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 24 · function

```
void UInstancedActorsComponent::InitializeComponentForInstance(FInstancedActorsInstanceHandle InInstanceHandle)
```

Выполняет присваивание InstanceHandle из InInstanceHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в InstanceHandle значение InInstanceHandle
```

<a id="sym-662224"></a>

## UInstancedActorsComponent::GetLifetimeReplicatedProps

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 29 · function

```
void UInstancedActorsComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 29–34

```
31 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
33 Вызывает DOREPLIFETIME_CONDITION_NOTIFY(UInstancedActorsComponent, InstanceHandle, COND_InitialOnly, REPNOTIFY_OnChanged)
```

<a id="sym-662225"></a>

## UInstancedActorsComponent::OnRep_InstanceHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 36 · function

```
void UInstancedActorsComponent::OnRep_InstanceHandle()
```

AST · строки 36–45

```
40 Если (InstanceHandle.IsValid())
42   Вызывает check(GetOwner())
43   Вызывает InstanceHandle.GetInstanceActorDataChecked().SetReplicatedActor(InstanceHandle.GetInstanceIndex(), *GetOwner())
```

<a id="sym-662226"></a>

## UInstancedActorsComponent::InitializeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 47 · function

```
void UInstancedActorsComponent::InitializeComponent()
```

AST · строки 47–61

```
49 Вызывает Super::InitializeComponent()
52 Объявляет — UWorld* World = GetWorld();
53 Если (World && World->GetNetMode() != NM_Client)
55   Объявляет — UServerInstancedActorsSpawnerSubsystem* ServerInstancedActorSpawnerSubystem = UE::InstancedActors::Utils::GetServerInstancedActorsSpawnerSubsystem(*World);
56   Если (IsValid(ServerInstancedActorSpawnerSubystem))
58     Вызывает ServerInstancedActorSpawnerSubystem->OnInstancedActorComponentInitialize(*this)
```

<a id="sym-662227"></a>

## UInstancedActorsComponent::EndPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 63 · function

```
void UInstancedActorsComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 63–79

```
66 Если (GetNetMode() == NM_Client && InstanceHandle.IsValid())
68   Объявляет — AActor* Owner = GetOwner();
69   Если (ensure(Owner))
71     Вызывает InstanceHandle.GetInstanceActorDataChecked().ClearReplicatedActor(InstanceHandle.GetInstanceIndex(), *Owner)
76 Вызывает InstanceHandle.Reset()
78 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-662228"></a>

## UInstancedActorsComponent::GetMassEntityHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 81 · function

```
FMassEntityHandle UInstancedActorsComponent::GetMassEntityHandle() const
```

AST · строки 81–89

```
83 Если (InstanceHandle.IsValid())
85   Возвращает InstanceHandle.GetInstanceActorDataChecked().GetEntity(InstanceHandle.GetInstanceIndex())
88 Возвращает FMassEntityHandle()
```

<a id="sym-662229"></a>

## UInstancedActorsComponent::GetMassEntityManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 91 · function

```
TSharedPtr<FMassEntityManager> UInstancedActorsComponent::GetMassEntityManager() const
```

AST · строки 91–99

```
93 Если (InstanceHandle.IsValid())
95   Возвращает InstanceHandle.GetManagerChecked().GetMassEntityManager()
98 Возвращает TSharedPtr<FMassEntityManager>()
```

<a id="sym-662230"></a>

## UInstancedActorsComponent::GetMassEntityManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsComponent.cpp, строка 101 · function

```
FMassEntityManager & UInstancedActorsComponent::GetMassEntityManagerChecked() const
```

Границы Ctags · строки 101–104

```
103 Возвращает InstanceHandle.GetManagerChecked().GetMassEntityManagerChecked()
```

<a id="sym-662231"></a>

## UE::InstancedActors::Helpers::IsValidInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 195 · function

```
bool UE::InstancedActors::Helpers::IsValidInstanceTransform(const FTransform & InstanceTransform)
```

AST · строки 195–198

```
197 Возвращает !InstanceTransform.GetScale3D().IsZero()
```

<a id="sym-662232"></a>

## UE::InstancedActors::Helpers::InvalidateInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 199 · function

```
void UE::InstancedActors::Helpers::InvalidateInstanceTransform(FTransform & InstanceTransform)
```

Передаёт управление InstanceTransform.SetIdentityZeroScale без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает InstanceTransform.SetIdentityZeroScale()
```

<a id="sym-662233"></a>

## UE::InstancedActors::FExemplarActorData::~FExemplarActorData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 208 · function

```
UE::InstancedActors::FExemplarActorData::~FExemplarActorData()
```

AST · строки 208–219

```
210 Если (CVars::bEnableReleasingEntityTemplatesAndExemplarActors)
212   Объявляет — AActor* ExemplarActor = Actor.Get();
213   Вызывает check(ExemplarActor)
215   Вызывает InstancedActorsSubsystem->UnregisterExemplarActorClass(ExemplarActor->GetClass())
217   Вызывает ExemplarActor->Destroy()
```

<a id="sym-662234"></a>

## UInstancedActorsData::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 225 · function

```
void UInstancedActorsData::Initialize()
```

AST · строки 225–304

```
227 Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
230 Объявляет — UInstancedActorsSubsystem& InstancedActorSubsystem = Manager.GetInstancedActorSubsystemChecked();
231 Записывает в SharedSettings значение InstancedActorSubsystem.GetOrCompileSettingsForActorClass(ActorClass)
232 Объявляет — const FInstancedActorsSettings* Settings = GetSettingsPtr<const FInstancedActorsSettings>();
235 Если (Settings && Settings->bOverride_ActorClass && Settings->ActorClass)
237   Записывает в ActorClass значение Settings->ActorClass
238   Записывает в CachedLocalBounds значение AInstancedActorsManager::CalculateBounds(ActorClass)
239   Вызывает ensure(CachedLocalBounds.IsValid)
245 Если (Settings && Settings->bOverride_ScaleEntityCount && !bHasEverInitialized)
254   Объявляет — const float ScaledNumValidInstances = static_cast<float>(NumValidInstances) * FMath::Clamp(Settings->ScaleEntityCount, 0.0, 1.0);
255   Записывает в NumValidInstances значение FMath::FloorToInt(ScaledNumValidInstances)
256   Объявляет — const float MissingChance = ScaledNumValidInstances - static_cast<float>(NumValidInstances);
257   Если (MissingChance > UE_KINDA_SMALL_NUMBER)
260     Объявляет — const FVector ManagerLocation = Manager.GetActorLocation();
261     Объявляет — const FIntVector IntLocation(ManagerLocation);
262     Объявляет — const int32 NamedSeed = FCrc::StrCrc32(*ActorClass->GetName());
263     Объявляет — const int32 RandomSeed = FCrc::TypeCrc32(IntLocation, NamedSeed);
264     Объявляет — FRandomStream RandomStream(RandomSeed);
265     Если (MissingChance > RandomStream.GetFraction() && NumValidInstances < MAX_uint16)
267       Операция — ++NumValidInstances
272 Записывает в CombinedTags значение AdditionalTags.GetTags()
279 Если (Settings && Settings->bOverride_GameplayTags)
281   Вызывает CombinedTags.AppendTags(Settings->GameplayTags)
285 Вызывает check(!ExemplarActorData.IsValid())
286 Записывает в ExemplarActorData значение InstancedActorSubsystem.GetOrCreateExemplarActor(ActorClass)
287 Объявляет — const AActor* const ExemplarActor = ExemplarActorData->Actor.Get();
288 Вызывает check(ExemplarActor)
292 Объявляет — FInstancedActorsVisualizationDesc DefaultVisualiation = InstancedActorSubsystem.CreateVisualDescriptionFromActor(*ExemplarActor);
293 Объявляет — const uint8 VisualizationIndex = AddVisualization(DefaultVisualiation);
294 Вызывает check(VisualizationIndex == 0)
296 Записывает в bCanHydrate значение (UE::InstancedActors::CVars::bCanHydrateLogicEnabled == false) || (Settings == nullptr) || Settings->MaxActorDistance > 0
299 Вызывает CreateEntityTemplate(*ExemplarActor)
301 Записывает в bHasEverInitialized значение true
303 Вызывает OnInitialize()
```

<a id="sym-662235"></a>

## UInstancedActorsData::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 306 · function

```
void UInstancedActorsData::Deinitialize()
```

AST · строки 306–340

```
311 Объявляет — FMassEntityManager& MassEntityManager = GetMassEntityManagerChecked();
312 Объявляет — FInstancedActorsDataSharedFragment ManagerFragment;
313 Записывает в ManagerFragment.InstanceData значение this
314 Объявляет — FSharedStruct SharedFragmentInstance = MassEntityManager.GetOrCreateSharedFragment(ManagerFragment);
315 Если (FInstancedActorsDataSharedFragment* AsSharedManagerFragment = SharedFragmentInstance.GetPtr<FInstancedActorsDataSharedFragment>())
317   Если (ensure(AsSharedManagerFragment->InstanceData == this))
319     Если (UE::InstancedActors::CVars::bFlagSharedFragmentInsteadOfNullify)
321       Записывает в AsSharedManagerFragment->bInstancedActorsDataDespawnedEntities значение true
323     Иначе
325       Записывает в AsSharedManagerFragment->InstanceData значение nullptr
330 Если (bHasEverInitialized && UE::InstancedActors::CVars::bEnableReleasingEntityTemplatesAndExemplarActors)
332   Вызывает ReleaseEntityTemplate()
334   Вызывает ExemplarActorData.Reset()
337 Вызывает CachedSetReplicatedActorRequests.Empty()
339 Вызывает OnDeinitialize()
```

<a id="sym-662236"></a>

## UInstancedActorsData::CreateEntityTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 342 · function

```
void UInstancedActorsData::CreateEntityTemplate(const AActor & ExemplarActor)
```

AST · строки 342–386

```
344 Объявляет — UWorld* World = GetWorld();
345 Вызывает check(World)
347 Объявляет — FMassEntityManager& MassEntityManager = GetMassEntityManagerChecked();
349 Записывает в EntityConfig значение FMassEntityConfig(*this)
351 Объявляет — UMassDistanceLODCollectorTrait* LODCollectorTrait = NewObject<UMassDistanceLODCollectorTrait>(this);
352 Вызывает EntityConfig.AddTrait(*LODCollectorTrait)
354 Объявляет — UMassStationaryDistanceVisualizationTrait* VisTrait = NewObject<UMassStationaryDistanceVisualizationTrait>(this, GET_INSTANCEDACTORS_CONFIG_VALUE(GetStationaryVisualizationTraitClass()));
355 Если (UInstancedActorsVisualizationTrait* InstancedActorsVisTrait = Cast<UInstancedActorsVisualizationTrait>(VisTrait))
357   Вызывает InstancedActorsVisTrait->InitializeFromInstanceData(*this)
359 Вызывает EntityConfig.AddTrait(*VisTrait)
362 Вызывает ExemplarActor.ForEachComponent<UInstancedActorsComponent>(/*bIncludeFromChildActors*/ false , [this, &MassEntityManager](const UInstancedActorsComponent* InstancedActorComponent) { InstancedActorComponent->ModifyMassEntityConfig(MassEntityManager, this, EntityConfig); })
368 Объявляет — const FMassEntityTemplate& BaseEntityTemplate = EntityConfig.GetOrCreateEntityTemplate(*World);
370 Объявляет — FMassEntityTemplateData ModifiedTemplate(BaseEntityTemplate);
371 Вызывает ModifyEntityTemplate(ModifiedTemplate, ExemplarActor)
374 Вызывает ExemplarActor.ForEachComponent<UInstancedActorsComponent>(/*bIncludeFromChildActors*/ false , [this, &MassEntityManager, &ModifiedTemplate](const UInstancedActorsComponent* InstancedActorComponent) { InstancedActorComponent->ModifyMassEntityTemplate(MassEntityManager, this, ModifiedTemplate); return true; })
381 Объявляет — UMassSpawnerSubsystem* MassSpawnerSubsystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(GetWorld());
382 Объявляет — FMassEntityTemplateRegistry& TemplateRegistry = MassSpawnerSubsystem->GetMutableTemplateRegistryInstance();
384 Объявляет — const TSharedRef<FMassEntityTemplate>& FinalizedTemplate = TemplateRegistry.FindOrAddTemplate(FMassEntityTemplateIDFactory::Make(FGuid::NewGuid()), MoveTemp(ModifiedTemplate));
385 Записывает в EntityTemplateID значение FinalizedTemplate->GetTemplateID()
```

<a id="sym-662237"></a>

## UInstancedActorsData::CreateEntityTemplate::__anon382d17eb0102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 364 · function

```
UInstancedActorsData::CreateEntityTemplate::__anon382d17eb0102(const UInstancedActorsComponent* InstancedActorComponent)
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [this, &MassEntityManager]
365 Вызывает InstancedActorComponent->ModifyMassEntityConfig(MassEntityManager, this, EntityConfig)
```

<a id="sym-662238"></a>

## UInstancedActorsData::CreateEntityTemplate::__anon382d17eb0202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 376 · function

```
UInstancedActorsData::CreateEntityTemplate::__anon382d17eb0202(const UInstancedActorsComponent* InstancedActorComponent)
```

Лямбда AST · строки 376–379

```
375 Захват лямбды — [this, &MassEntityManager, &ModifiedTemplate]
377 Вызывает InstancedActorComponent->ModifyMassEntityTemplate(MassEntityManager, this, ModifiedTemplate)
378 Возвращает true
```

<a id="sym-662239"></a>

## UInstancedActorsData::ModifyEntityTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 388 · function

```
void UInstancedActorsData::ModifyEntityTemplate(FMassEntityTemplateData & ModifiedTemplate,const AActor &)
```

AST · строки 388–393

```
392 Вызывает ModifiedTemplate.GetMutableTags().Remove(UE::InstancedActors::GetDetailedLODTags())
```

<a id="sym-662240"></a>

## UInstancedActorsData::ReleaseEntityTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 395 · function

```
void UInstancedActorsData::ReleaseEntityTemplate()
```

AST · строки 395–405

```
397 Объявляет — UWorld* World = GetWorld();
398 Вызывает check(World)
400 Вызывает EntityConfig.DestroyEntityTemplate(*World)
402 Объявляет — UMassSpawnerSubsystem* MassSpawnerSubsystem = UWorld::GetSubsystem<UMassSpawnerSubsystem>(World);
403 Объявляет — FMassEntityTemplateRegistry& TemplateRegistry = MassSpawnerSubsystem->GetMutableTemplateRegistryInstance();
404 Вызывает TemplateRegistry.DestroyTemplate(EntityTemplateID)
```

<a id="sym-662241"></a>

## UInstancedActorsData::SpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 407 · function

```
void UInstancedActorsData::SpawnEntities()
```

AST · строки 407–478

```
409 Если (NumValidInstances <= 0)
413   Вызывает InstanceTransforms.Empty()
415   Завершает вызов без значения
418 Если (!ensureMsgf(EntityTemplateID.IsValid(), TEXT("No entity template generated for %s, skipping entity creation for these entities"), *ActorClass->GetPathName()))
420   Завершает вызов без значения
423 Объявляет — UWorld* World = GetWorld();
424 Вызывает check(World)
426 Объявляет — UMassSpawnerSubsystem* MassSpawnerSubsystem = World->GetSubsystem<UMassSpawnerSubsystem>();
427 Вызывает check(MassSpawnerSubsystem)
434 Вызывает Entities.Reset()
435 Вызывает Entities.AddDefaulted(InstanceTransforms.Num())
437 Объявляет — FInstancedActorsMassSpawnData SpawnData;
438 Записывает в SpawnData.InstanceData значение this
441 Вызывает UE_LOGF(LogInstancedActors, Verbose, "\t%ls spawning %u entities", *GetDebugName(/*bCompact*/ true), NumValidInstances)
442 Объявляет — FConstStructView SpawnDataView = FConstStructView::Make(SpawnData);
443 Объявляет — TArray<FMassEntityHandle> SpawnedEntities;
444 Вызывает MassSpawnerSubsystem->SpawnEntities(EntityTemplateID, NumValidInstances, SpawnDataView, UInstancedActorsInitializerProcessor::StaticClass(), SpawnedEntities)
445 Вызывает check(SpawnedEntities.Num() == NumValidInstances)
447 Вызывает checkSlow(Algo::CountIf(Entities, [](const auto& EntityHandle) { return EntityHandle.IsValid(); }) == NumValidInstances)
451 Вызывает InstanceTransforms.Empty()
453 Если (UE::InstancedActors::CVars::bUpdateNextTickTimeFragments)
455   Объявляет — FInstancedActorsDataSharedFragment* AsShared = SharedInstancedActorDataStruct.GetPtr<FInstancedActorsDataSharedFragment>();
458   Если (ensure(AsShared) && AsShared->LastTickTime > 0.0)
460     Объявляет — UInstancedActorsSubsystem* InstancedActorSubsystem = UE::InstancedActors::Utils::GetInstancedActorsSubsystem(*World);
461     Вызывает check(InstancedActorSubsystem)
462     Вызывает InstancedActorSubsystem->UpdateAndResetTickTime(SharedInstancedActorDataStruct)
467 Перебор — for (const FSetReplicatedActorRequests& Request : CachedSetReplicatedActorRequests)
469   Если (AActor* Actor = Request.Actor.Get())
471     Вызывает SetReplicatedActor(Request.InstanceIndex, *Actor)
475 Вызывает CachedSetReplicatedActorRequests.Empty()
477 Вызывает OnSpawnEntities()
```

<a id="sym-662242"></a>

## UInstancedActorsData::SpawnEntities::__anon382d17eb0302

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 448 · function

```
UInstancedActorsData::SpawnEntities::__anon382d17eb0302(const auto& EntityHandle)
```

Лямбда AST · строки 448–448

```
447 Захват лямбды — []
448 Возвращает EntityHandle.IsValid()
```

<a id="sym-662243"></a>

## UInstancedActorsData::DespawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 480 · function

```
void UInstancedActorsData::DespawnEntities()
```

AST · строки 480–590

```
482 Объявляет — UWorld* World = GetWorld();
483 Вызывает check(World)
485 Объявляет — FMassEntityManager& MassEntityManager = GetMassEntityManagerChecked();
487 Объявляет — UInstancedActorsRepresentationSubsystem* RepresentationSubsystem = World->GetSubsystem<UInstancedActorsRepresentationSubsystem>();
488 Вызывает check(RepresentationSubsystem)
490 Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
491 Объявляет — const FVector WorldToLocalTranslation = -Manager.GetActorLocation();
492 Объявляет — const FTransform ManagerTransform = Manager.GetActorTransform();
493 Объявляет — const bool bApplyManagerTranslationOnly = (Manager.GetActorQuat().IsIdentity() && Manager.GetActorScale().Equals(FVector::OneVector));
502 Вызывает checkf(InstanceTransforms.IsEmpty(), TEXT("Expected %s InstanceTransforms to have been cleared after having seeding ISMCs in BeginPlay"), *GetDebugName())
503 Вызывает checkf(NumInstances >= Entities.Num(), TEXT("%s has somehow gained more entities that it's source InstanceTransforms"), *GetDebugName())
504 Вызывает InstanceTransforms.SetNumZeroed(NumInstances)
505 Записывает в NumValidInstances значение 0
507 Объявляет — FMassEntityQuery InstancedActorLocationQuery(MassEntityManager.AsShared());
508 Вызывает InstancedActorLocationQuery.AddRequirement<FInstancedActorsFragment>(EMassFragmentAccess::ReadOnly)
509 Вызывает InstancedActorLocationQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
511 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollectionsToDestroy;
512 Вызывает UE::Mass::Utils::CreateEntityCollections(MassEntityManager, Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollectionsToDestroy)
514 Объявляет — FMassExecutionContext ExecutionContext(MassEntityManager);
515 Перебор — for (FMassArchetypeEntityCollection& Collection : EntityCollectionsToDestroy)
517   Вызывает InstancedActorLocationQuery.ForEachEntityChunk(Collection, ExecutionContext, [this, &WorldToLocalTranslation, &ManagerTransform](FMassExecutionContext& Context) { TConstArrayView<FInstancedActorsFragment> InstancedActorFragments = Context.GetFragmentView<FInstancedActorsFragment>(); TConstArrayView<FTransformFragment> TransformsList = Context.GetFragmentView<FTransformFragment>(); check(TransformsList.GetTypeSize() == sizeof(FTransform)); // Re-build InstanceTransforms, being careful to put transforms back into the right index it was created from for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FInstancedActorsInstanceIndex InstanceIndex = InstancedActorFragments[EntityIt].InstanceIndex; InstanceTransforms[InstanceIndex.GetIndex()] = TransformsList[EntityIt].GetTransform(); checkf(UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransforms[InstanceIndex.GetIndex()]), TEXT("Found Mass entity with unexpected Scale 0 'invalid' transform")); ++NumValidInstances; } })
536   Вызывает MassEntityManager.BatchDestroyEntityChunks(Collection)
538 Вызывает Entities.Reset()
540 Вызывает checkSlow(NumValidInstances == Algo::CountIf(InstanceTransforms, [](const FTransform& InstanceTransform) { return UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform); }))
544 Если (bApplyManagerTranslationOnly)
546   Перебор — for (FTransform& InstanceTransform : InstanceTransforms)
548     Если (UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform))
550       Вызывает InstanceTransform.AddToTranslation(WorldToLocalTranslation)
554 Иначе
556   Перебор — for (FTransform& InstanceTransform : InstanceTransforms)
558     Если (UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform))
560       Вызывает InstanceTransform.SetToRelativeTransform(ManagerTransform)
568 Объявляет — FInstancedActorsDataSharedFragment ManagerFragment;
569 Записывает в ManagerFragment.InstanceData значение this
570 Объявляет — FSharedStruct SharedFragmentInstance = MassEntityManager.GetOrCreateSharedFragment(ManagerFragment);
572 Объявляет — FInstancedActorsDataSharedFragment* AsSharedManagerFragment = SharedFragmentInstance.GetPtr<FInstancedActorsDataSharedFragment>();
573 Если (ensure(AsSharedManagerFragment) && AsSharedManagerFragment->InstanceData == this)
576   Вызывает Manager.UpdateInstanceStats(NumInstances, AsSharedManagerFragment->BulkLOD, /*Increment=*/false)
577   Записывает в AsSharedManagerFragment->BulkLOD значение EInstancedActorsBulkLOD::MAX
580 Вызывает DEC_DWORD_STAT_BY(STAT_TotalInstanceCount, NumInstances)
583 Вызывает RemoveAllVisualizations()
587 Вызывает InstanceDeltas.Reset(/*bMarkDirty*/ false)
589 Вызывает OnDespawnEntities()
```

<a id="sym-662244"></a>

## UInstancedActorsData::DespawnEntities::__anon382d17eb0402

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 518 · function

```
UInstancedActorsData::DespawnEntities::__anon382d17eb0402(FMassExecutionContext& Context)
```

Лямбда AST · строки 518–533

```
517 Захват лямбды — [this, &WorldToLocalTranslation, &ManagerTransform]
519 Объявляет — TConstArrayView<FInstancedActorsFragment> InstancedActorFragments = Context.GetFragmentView<FInstancedActorsFragment>();
520 Объявляет — TConstArrayView<FTransformFragment> TransformsList = Context.GetFragmentView<FTransformFragment>();
521 Вызывает check(TransformsList.GetTypeSize() == sizeof(FTransform))
524 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
526   Объявляет — FInstancedActorsInstanceIndex InstanceIndex = InstancedActorFragments[EntityIt].InstanceIndex;
527   Записывает в InstanceTransforms[InstanceIndex.GetIndex()] значение TransformsList[EntityIt].GetTransform()
529   Вызывает checkf(UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransforms[InstanceIndex.GetIndex()]), TEXT("Found Mass entity with unexpected Scale 0 'invalid' transform"))
531   Операция — ++NumValidInstances
```

<a id="sym-662245"></a>

## UInstancedActorsData::DespawnEntities::__anon382d17eb0502

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 541 · function

```
UInstancedActorsData::DespawnEntities::__anon382d17eb0502(const FTransform& InstanceTransform)
```

Лямбда AST · строки 541–541

```
540 Захват лямбды — []
541 Возвращает UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform)
```

<a id="sym-662246"></a>

## UInstancedActorsData::DespawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 592 · function

```
void UInstancedActorsData::DespawnEntities(bool)
```

Передаёт управление DespawnEntities без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 592–595

```
594 Вызывает DespawnEntities()
```

<a id="sym-662247"></a>

## UInstancedActorsData::GetManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 597 · function

```
AInstancedActorsManager * UInstancedActorsData::GetManager() const
```

AST · строки 597–605

```
599 Если (UObject* Outer = GetOuter())
601   Вызывает check(Outer->IsA<AInstancedActorsManager>())
602   Возвращает static_cast<AInstancedActorsManager*>(Outer)
604 Возвращает nullptr
```

<a id="sym-662248"></a>

## UInstancedActorsData::GetManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 607 · function

```
AInstancedActorsManager & UInstancedActorsData::GetManagerChecked() const
```

Границы Ctags · строки 607–612

```
609 Объявляет — AInstancedActorsManager* Manager = GetManager();
610 Вызывает check(Manager)
611 Возвращает *Manager
```

<a id="sym-662249"></a>

## UInstancedActorsData::GetInstanceDataForEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 614 · function

```
UInstancedActorsData * UInstancedActorsData::GetInstanceDataForEntity(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

AST · строки 614–626

```
616 Объявляет — FMassEntityView EntityView(EntityManager, EntityHandle);
617 Если (EntityView.IsSet())
619   Если (FInstancedActorsFragment* InstancedActorFragment = EntityView.GetFragmentDataPtr<FInstancedActorsFragment>())
621     Возвращает InstancedActorFragment->InstanceData.Get()
625 Возвращает nullptr
```

<a id="sym-662250"></a>

## UInstancedActorsData::HasSpawnedEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 628 · function

```
bool UInstancedActorsData::HasSpawnedEntities() const
```

AST · строки 628–631

```
630 Возвращает !Entities.IsEmpty()
```

<a id="sym-662251"></a>

## UInstancedActorsData::GetNumInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 632 · function

```
int32 UInstancedActorsData::GetNumInstances() const
```

AST · строки 632–638

```
637 Возвращает HasSpawnedEntities() ? Entities.Num() : InstanceTransforms.Num()
```

<a id="sym-662252"></a>

## UInstancedActorsData::GetNumFreeInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 640 · function

```
int32 UInstancedActorsData::GetNumFreeInstances() const
```

AST · строки 640–643

```
642 Возвращает GetNumInstances() - NumValidInstances
```

<a id="sym-662253"></a>

## UInstancedActorsData::IsValidInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 645 · function

```
bool UInstancedActorsData::IsValidInstance(const FInstancedActorsInstanceHandle & InstanceHandle) const
```

AST · строки 645–655

```
647 Если (HasSpawnedEntities())
649   Возвращает InstanceHandle.InstancedActorData == this && Entities.IsValidIndex(InstanceHandle.GetIndex()) && Entities[InstanceHandle.GetIndex()].IsValid()
651 Иначе
653   Возвращает InstanceHandle.InstancedActorData == this && InstanceTransforms.IsValidIndex(InstanceHandle.GetIndex()) && UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransforms[InstanceHandle.GetIndex()])
```

<a id="sym-662254"></a>

## UInstancedActorsData::AddInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 658 · function

```
FInstancedActorsInstanceHandle UInstancedActorsData::AddInstance(const FTransform & Transform,const bool bWorldSpace)
```

AST · строки 658–709

```
660 Вызывает checkf(GetManagerChecked().HasActorBegunPlay() == false, TEXT("UInstancedActorsData doesn't yet support runtime addition of instances"))
662 Объявляет — const bool bIsValidInstanceTransform = UE::InstancedActors::Helpers::IsValidInstanceTransform(Transform);
663 Если (!ensureMsgf(bIsValidInstanceTransform, TEXT("Transform must have a non-zero scale. Instanced Actors use Scale = 0 to denote invalid instances")))
665   Возвращает FInstancedActorsInstanceHandle()
669 Объявляет — int32 NewInstanceIndex = UE::InstancedActors::CVars::bRecycleInvalidInstances ? InstanceTransforms.IndexOfByPredicate([](const FTransform& InstanceTransform) { return !UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform); }) : INDEX_NONE;
672 Если (NewInstanceIndex != INDEX_NONE)
674   Записывает в InstanceTransforms[NewInstanceIndex] значение Transform
676   Перебор — for (UInstancedStaticMeshComponent* EditorPreviewISMComponent : EditorPreviewISMComponents)
678     Вызывает EditorPreviewISMComponent->UpdateInstanceTransform(NewInstanceIndex, Transform, bWorldSpace, /*bMarkRenderStateDirty*/ true, /*bTeleport*/ true)
682 Иначе
682   Если (!ensureMsgf(InstanceTransforms.Num() < FInstancedActorsInstanceIndex::INSTANCED_INDEX_MAX, TEXT("Instance Actors do not support more than 65534 instances per cell. Make the cells smaller or lower the density of actors.")))
684     Возвращает FInstancedActorsInstanceHandle()
686   Иначе
688     Записывает в NewInstanceIndex значение InstanceTransforms.Add(Transform)
690     Перебор — for (UInstancedStaticMeshComponent* EditorPreviewISMComponent : EditorPreviewISMComponents)
692       Вызывает EditorPreviewISMComponent->AddInstance(Transform, bWorldSpace)
696 Операция — ++NumValidInstances
697 Вызывает check(NumValidInstances <= InstanceTransforms.Num())
699 Если (bWorldSpace)
701   Объявляет — const FTransform& ManagerTransform = GetManagerChecked().GetActorTransform();
702   Вызывает InstanceTransforms[NewInstanceIndex].SetToRelativeTransform(ManagerTransform)
705 Вызывает ensure(CachedLocalBounds.IsValid)
706 Обновляет Bounds операцией += с CachedLocalBounds.TransformBy(InstanceTransforms[NewInstanceIndex])
708 Возвращает FInstancedActorsInstanceHandle(*this, FInstancedActorsInstanceIndex(NewInstanceIndex))
```

<a id="sym-662255"></a>

## UInstancedActorsData::AddInstance::__anon382d17eb0602

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 670 · function

```
UInstancedActorsData::AddInstance::__anon382d17eb0602(const FTransform& InstanceTransform)
```

Лямбда AST · строки 670–670

```
669 Захват лямбды — []
670 Возвращает !UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform)
```

<a id="sym-662256"></a>

## UInstancedActorsData::RemoveInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 711 · function

```
bool UInstancedActorsData::RemoveInstance(const FInstancedActorsInstanceHandle & InstanceToRemove)
```

AST · строки 711–742

```
713 Если (ensureMsgf(IsValidInstance(InstanceToRemove), TEXT("Attempting to remove invalid instance (%s) from %s"), *InstanceToRemove.GetDebugName(), *GetDebugName()))
716   Вызывает UE::InstancedActors::Helpers::InvalidateInstanceTransform(InstanceTransforms[InstanceToRemove.GetIndex()])
717   Операция — --NumValidInstances
718   Вызывает check(NumValidInstances >= 0)
721   Объявляет — const static FTransform ScaleZeroTransform(FQuat::Identity, FVector::ZeroVector, FVector::ZeroVector);
722   Перебор — for (UInstancedStaticMeshComponent* EditorPreviewISMComponent : EditorPreviewISMComponents)
724     Вызывает EditorPreviewISMComponent->UpdateInstanceTransform(InstanceToRemove.GetIndex(), ScaleZeroTransform, /*bWorldSpace*/ false, /*bMarkRenderStateDirty*/ true, /*bTeleport*/ true)
728   Вызывает ensure(CachedLocalBounds.IsValid)
729   Вызывает Bounds.Init()
730   Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
732     Если (UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform))
734       Обновляет Bounds операцией += с CachedLocalBounds.TransformBy(InstanceTransform)
738   Возвращает true
741 Возвращает false
```

<a id="sym-662257"></a>

## UInstancedActorsData::SetInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 744 · function

```
bool UInstancedActorsData::SetInstanceTransform(const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & Transform,const bool bWorldSpace)
```

AST · строки 744–778

```
746 Вызывает checkf(GetManagerChecked().HasActorBegunPlay() == false, TEXT("UInstancedActorsData doesn't yet support runtime transformation of instances"))
748 Объявляет — const bool bIsValidInstanceTransform = UE::InstancedActors::Helpers::IsValidInstanceTransform(Transform);
749 Если (!ensureMsgf(bIsValidInstanceTransform, TEXT("Transform must have a non-zero scale. Instanced Actors use Scale = 0 to denote invalid instances")))
751   Возвращает false
754 Перебор — for (UInstancedStaticMeshComponent* EditorPreviewISMComponent : EditorPreviewISMComponents)
756   Вызывает EditorPreviewISMComponent->UpdateInstanceTransform(InstanceHandle.GetIndex(), Transform, bWorldSpace, /*bMarkRenderStateDirty*/ true, /*bTeleport*/ true)
759 Записывает в InstanceTransforms[InstanceHandle.GetIndex()] значение Transform
760 Если (bWorldSpace)
762   Объявляет — const FTransform& ManagerTransform = GetManagerChecked().GetActorTransform();
763   Вызывает InstanceTransforms[InstanceHandle.GetIndex()].SetToRelativeTransform(ManagerTransform)
767 Вызывает ensure(CachedLocalBounds.IsValid)
768 Вызывает Bounds.Init()
769 Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
771   Если (UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform))
773     Обновляет Bounds операцией += с CachedLocalBounds.TransformBy(InstanceTransform)
777 Возвращает true
```

<a id="sym-662258"></a>

## UInstancedActorsData::ForEachEditorPreviewISMC

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 780 · function

```
void UInstancedActorsData::ForEachEditorPreviewISMC(TFunctionRef<bool (UInstancedStaticMeshComponent &)> InFunction) const
```

AST · строки 780–794

```
783 Перебор — for (UInstancedStaticMeshComponent* EditorPreviewISMComponent : EditorPreviewISMComponents)
785   Если (IsValid(EditorPreviewISMComponent))
787     Объявляет — const bool bContinue = InFunction(*EditorPreviewISMComponent);
788     Если (!bContinue)
790       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-662259"></a>

## UInstancedActorsData::GetInstanceIndexForEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 797 · function

```
FInstancedActorsInstanceIndex UInstancedActorsData::GetInstanceIndexForEntity(const FMassEntityHandle EntityHandle) const
```

AST · строки 797–810

```
799 Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
800 Если (ensure(EntityManager.IsEntityValid(EntityHandle)))
802   Объявляет — const FInstancedActorsFragment* InstancedActorFragment = EntityManager.GetFragmentDataPtr<FInstancedActorsFragment>(EntityHandle);
803   Если (ensure(InstancedActorFragment != nullptr))
805     Возвращает InstancedActorFragment->InstanceIndex
809 Возвращает FInstancedActorsInstanceIndex()
```

<a id="sym-662260"></a>

## UInstancedActorsData::GetEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 812 · function

```
FMassEntityHandle UInstancedActorsData::GetEntity(FInstancedActorsInstanceIndex InstanceIndex) const
```

AST · строки 812–819

```
814 Если (Entities.IsValidIndex(InstanceIndex.GetIndex()))
816   Возвращает Entities[InstanceIndex.GetIndex()]
818 Возвращает FMassEntityHandle()
```

<a id="sym-662261"></a>

## UInstancedActorsData::SetSharedInstancedActorDataStruct

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 821 · function

```
void UInstancedActorsData::SetSharedInstancedActorDataStruct(FSharedStruct InSharedStruct)
```

AST · строки 821–829

```
823 Вызывает checkf(InSharedStruct.GetPtr<FInstancedActorsDataSharedFragment>(), TEXT("We expect only FInstancedActorsDataSharedFragment-base types here"))
824 Вызывает checkf(SharedInstancedActorDataStruct.IsValid() == false || InSharedStruct.GetMemory() == SharedInstancedActorDataStruct.GetMemory() , TEXT("We don't expect to override this value"))
828 Записывает в SharedInstancedActorDataStruct значение TStructView<FInstancedActorsDataSharedFragment>(InSharedStruct.GetMemory())
```

<a id="sym-662262"></a>

## UInstancedActorsData::GetDebugName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 831 · function

```
FString UInstancedActorsData::GetDebugName(bool bCompact) const
```

AST · строки 831–841

```
833 Если (bCompact)
835   Возвращает FString::Printf(TEXT("%u %s (%p)"), ID, *ActorClass->GetName(), this)
837 Иначе
839   Возвращает FString::Printf(TEXT("%s : %u (%s)"), *GetManagerChecked().GetPathName(), ID, *ActorClass->GetName())
```

<a id="sym-662263"></a>

## UInstancedActorsData::PopAllEntitiesPendingDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 843 · function

```
void UInstancedActorsData::PopAllEntitiesPendingDestruction(TArray<FMassEntityHandle> & InOutEntities)
```

AST · строки 843–847

```
845 Объявляет — FScopeLock Lock(&PendingDestructionCS);
846 Вызывает InOutEntities.Append(MoveTemp(EntitiesPendingDestruction))
```

<a id="sym-662264"></a>

## UInstancedActorsData::PostDuplicate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 849 · function

```
void UInstancedActorsData::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 849–867

```
851 Вызывает Super::PostDuplicate(DuplicateMode)
853 Ветка препроцессора — #if WITH_EDITORONLY_DATA
854   Если (DuplicateMode == EDuplicateMode::PIE)
857     Перебор — for (UInstancedStaticMeshComponent* EditorPreviewISMComponent : EditorPreviewISMComponents)
859       Если (IsValid(EditorPreviewISMComponent))
861         Вызывает EditorPreviewISMComponent->DestroyComponent()
864     Вызывает EditorPreviewISMComponents.Empty()
```

<a id="sym-662265"></a>

## UInstancedActorsData::PostLoad

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 869 · function

```
void UInstancedActorsData::PostLoad()
```

AST · строки 869–874

```
871 Вызывает Super::PostLoad()
873 Вызывает SetupLoadedInstances()
```

<a id="sym-662266"></a>

## UInstancedActorsData::SetupLoadedInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 876 · function

```
void UInstancedActorsData::SetupLoadedInstances()
```

AST · строки 876–939

```
878 Если (bHasSetupLoadedInstances)
880   Завершает вызов без значения
883 Записывает в bHasSetupLoadedInstances значение true
885 Записывает в NumInstances значение InstanceTransforms.Num()
888 Если (!CachedLocalBounds.IsValid)
890   Записывает в CachedLocalBounds значение AInstancedActorsManager::CalculateBounds(ActorClass)
892 Вызывает ensure(CachedLocalBounds.IsValid)
894 Если (!Bounds.IsValid)
897   Если (NumValidInstances > 0)
899     Вызывает Bounds.Init()
900     Перебор — for (const FTransform& InstanceTransform : InstanceTransforms)
902       Если (UE::InstancedActors::Helpers::IsValidInstanceTransform(InstanceTransform))
904         Обновляет Bounds операцией += с CachedLocalBounds.TransformBy(InstanceTransform)
908   Иначе
912     Записывает в Bounds значение FBox(FVector::ZeroVector, FVector::ZeroVector)
915 Вызывает ensure(Bounds.IsValid)
917 Ветка препроцессора — #if WITH_EDITORONLY_DATA
918   Объявляет — UWorld* World = GetWorld();
919   Если (World && World->IsGameWorld())
922     Перебор — for (UInstancedStaticMeshComponent* EditorPreviewISMComponent : EditorPreviewISMComponents)
924       Если (IsValid(EditorPreviewISMComponent))
926         Вызывает EditorPreviewISMComponent->DestroyComponent()
929     Вызывает EditorPreviewISMComponents.Empty()
936 Вызывает InstanceDeltas.Initialize(*this)
938 Вызывает AdditionalTags.CalcHash()
```

<a id="sym-662267"></a>

## UInstancedActorsData::UpdateCullDistance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 941 · function

```
void UInstancedActorsData::UpdateCullDistance()
```

AST · строки 941–1052

```
946 Записывает в MaxDrawDistance значение FLT_MAX
947 Записывает в LowLODDrawDistance значение FLT_MAX
949 Объявляет — double SettingsMaxInstanceDistance = FInstancedActorsSettings::DefaultMaxInstanceDistance;
950 Объявляет — float LODDistanceScale = 1.0f;
951 Объявляет — double GlobalMaxInstanceDistanceScale = 1.0;
953 Объявляет — const FInstancedActorsSettings* Settings = GetSettingsPtr<const FInstancedActorsSettings>();
954 Если (Settings)
956   Вызывает Settings->ComputeLODDistanceData(SettingsMaxInstanceDistance, GlobalMaxInstanceDistanceScale, LODDistanceScale)
959 Перебор — for (FInstancedActorsVisualizationInfo& Visualization : InstanceVisualizations)
961   Перебор — for (UInstancedStaticMeshComponent* ISMComponent : Visualization.ISMComponents)
963     Если (ISMComponent->GetStaticMesh() == nullptr)
965       Переходит к следующей итерации — continue;
970     Объявляет — const FStaticMeshRenderData* RenderData = ISMComponent->GetStaticMesh()->GetRenderData();
971     Если (RenderData == nullptr || RenderData->LODResources.Num() == 0)
973       Переходит к следующей итерации — continue;
976     Объявляет — const FVector AverageScale = FVector::OneVector;
977     Объявляет — const FBoxSphereBounds ScaledBounds = RenderData->Bounds.TransformBy(FTransform(FRotator::ZeroRotator, FVector::ZeroVector, AverageScale));
982     Объявляет — const int32 FarDistanceMaxTriangleCount = UE::InstancedActors::CVars::LowLODMaxTriangleCountForFarDistanceRendering;
983     Объявляет — const int32 MaxLODIndex = RenderData->LODResources.Num() - 1;
984     Объявляет — int32 LowLODTriangleCount = 0;
985     Цикл — for (int32 SectionIndex = 0; SectionIndex < RenderData->LODResources[MaxLODIndex].Sections.Num(); ++SectionIndex)
987       Обновляет LowLODTriangleCount операцией += с RenderData->LODResources[MaxLODIndex].Sections[SectionIndex].NumTriangles
990     Объявляет — bool bScreenSizeDistanceCulled = LowLODTriangleCount > FarDistanceMaxTriangleCount || !UE::InstancedActors::CVars::bEnableFarDistanceRendering;
991     Если (Settings && Settings->bOverride_bDisableAutoDistanceCulling)
993       Записывает в bScreenSizeDistanceCulled значение !Settings->bDisableAutoDistanceCulling
997     Объявляет — float ISMMaxDrawDistance = /*bScreenSizeDistanceCulled ? DistanceCulledMaxDrawDistance : */UE::InstancedActors::CVars::MaxDrawDistance;
1000     Если (Settings && Settings->bOverride_MaxInstanceDistances)
1002       Записывает в ISMMaxDrawDistance значение SettingsMaxInstanceDistance > 0 ? SettingsMaxInstanceDistance : UE::InstancedActors::CVars::MaxDrawDistance
1005     Обновляет ISMMaxDrawDistance операцией *= с GlobalMaxInstanceDistanceScale
1008     Записывает в ISMMaxDrawDistance значение UE::InstancedActors::CVars::ForceMaxDrawDistance ? UE::InstancedActors::CVars::MaxDrawDistance : ISMMaxDrawDistance
1011     Объявляет — const float EndCullDistance = ISMMaxDrawDistance;
1012     Объявляет — const float StartCullDistance = EndCullDistance;
1013     Вызывает ISMComponent->SetCullDistances(StartCullDistance, EndCullDistance)
1020     Вызывает ISMComponent->SetLODDistanceScale(LODDistanceScale)
1024     Объявляет — const float HalfFOV = UE_PI * 0.25f;
1025     Объявляет — const float ScreenWidth = 1920.0f;
1026     Объявляет — const float ScreenHeight = 1080.0f;
1027     Объявляет — const FPerspectiveMatrix ProjMatrix(HalfFOV, ScreenWidth, ScreenHeight, 1.0f);
1029     Объявляет — const float SphereRadius = ScaledBounds.SphereRadius;
1030     Объявляет — const float LowLODScreenSize = RenderData->ScreenSize[MaxLODIndex].GetValue();
1031     Объявляет — float ISMLowLODDrawDistance = ComputeBoundsDrawDistance(LowLODScreenSize, SphereRadius, ProjMatrix);
1034     Записывает в ISMLowLODDrawDistance значение FMath::Min(ISMLowLODDrawDistance, UE::InstancedActors::CVars::ForcedLowLODStartDrawDistance)
1037     Если (Settings && Settings->bOverride_ForceLowRepresentationLODDistance)
1040       Записывает в ISMLowLODDrawDistance значение FMath::Min(ISMLowLODDrawDistance, Settings->ForceLowRepresentationLODDistance)
1045     Записывает в ISMLowLODDrawDistance значение FMath::Min(ISMLowLODDrawDistance, ISMMaxDrawDistance)
1048     Записывает в MaxDrawDistance значение FMath::Min(MaxDrawDistance, ISMMaxDrawDistance)
1049     Записывает в LowLODDrawDistance значение FMath::Min(LowLODDrawDistance, ISMLowLODDrawDistance)
```

<a id="sym-662268"></a>

## UInstancedActorsData::GetMassEntityManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1054 · function

```
FMassEntityManager & UInstancedActorsData::GetMassEntityManagerChecked() const
```

Границы Ctags · строки 1054–1057

```
1056 Возвращает GetManagerChecked().GetMassEntityManagerChecked()
```

<a id="sym-662269"></a>

## UInstancedActorsData::GetLifetimeReplicatedProps

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1059 · function

```
void UInstancedActorsData::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 1059–1067

```
1061 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
1063 Объявляет — FDoRepLifetimeParams RepParams;
1064 Записывает в RepParams.bIsPushBased значение true
1066 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UInstancedActorsData, InstanceDeltas, RepParams)
```

<a id="sym-662270"></a>

## UInstancedActorsData::RegisterReplicationFragments

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1069 · function

```
void UInstancedActorsData::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

Передаёт управление UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject с аргументами this, Context, RegistrationFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1069–1072

```
1071 Вызывает UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(this, Context, RegistrationFlags)
```

<a id="sym-662271"></a>

## UInstancedActorsData::SetInstanceCurrentLifecyclePhase

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1074 · function

```
void UInstancedActorsData::SetInstanceCurrentLifecyclePhase(FInstancedActorsInstanceIndex InstanceIndex,uint8 InCurrentLifecyclePhaseIndex)
```

AST · строки 1074–1086

```
1076 Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
1077 Вызывает check(Manager.HasAuthority())
1079 Вызывает Manager.FlushNetDormancy()
1085 Вызывает InstanceDeltas.SetCurrentLifecyclePhaseIndex(InstanceIndex, InCurrentLifecyclePhaseIndex)
```

<a id="sym-662272"></a>

## UInstancedActorsData::RemoveInstanceLifecyclePhaseDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1088 · function

```
void UInstancedActorsData::RemoveInstanceLifecyclePhaseDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

AST · строки 1088–1100

```
1090 Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
1091 Вызывает check(Manager.HasAuthority())
1093 Вызывает Manager.FlushNetDormancy()
1099 Вызывает InstanceDeltas.RemoveLifecyclePhaseDelta(InstanceIndex)
```

<a id="sym-662273"></a>

## UInstancedActorsData::RemoveInstanceLifecyclePhaseTimeElapsedDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1102 · function

```
void UInstancedActorsData::RemoveInstanceLifecyclePhaseTimeElapsedDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

AST · строки 1102–1113

```
1104 Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
1105 Вызывает check(Manager.HasAuthority())
1107 Ветка препроцессора — #if WITH_SERVER_CODE
1110   Вызывает InstanceDeltas.RemoveLifecyclePhaseTimeElapsedDelta(InstanceIndex)
```

<a id="sym-662274"></a>

## UInstancedActorsData::ApplyInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1115 · function

```
void UInstancedActorsData::ApplyInstanceDeltas()
```

AST · строки 1115–1140

```
1117 Объявляет — const TArray<FInstancedActorsDelta>& Deltas = InstanceDeltas.GetInstanceDeltas();
1119 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
1120   Вызывает UE_LOGF(LogInstancedActors, Verbose, "Applying %d instance deltas (D: %u, L: %u, LT: %u) to %ls", Deltas.Num(), InstanceDeltas.GetNumDestroyedInstanceDeltas(), InstanceDeltas.GetNumLifecyclePhaseDeltas(), InstanceDeltas.GetNumLifecyclePhaseTimeElapsedDeltas(), *GetDebugName())
1123 Если (!HasSpawnedEntities())
1127   Завершает вызов без значения
1130 Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1132 Объявляет — TArray<FInstancedActorsInstanceIndex> EntitiesToRemove;
1134 Перебор — for (const FInstancedActorsDelta& Delta : Deltas)
1136   Вызывает ApplyInstanceDelta(EntityManager, Delta, EntitiesToRemove)
1139 Вызывает RuntimeRemoveInstances(MakeArrayView(EntitiesToRemove))
```

<a id="sym-662275"></a>

## UInstancedActorsData::ApplyInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1142 · function

```
void UInstancedActorsData::ApplyInstanceDeltas(TConstArrayView<int32> InstanceDeltaIndices)
```

AST · строки 1142–1173

```
1144 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
1145   Вызывает UE_LOGF(LogInstancedActors, Verbose, "Applying %d instance deltas to %ls", InstanceDeltaIndices.Num(), *GetDebugName())
1148 Если (!HasSpawnedEntities())
1151   Вызывает ensureMsgf(NumValidInstances == 0, TEXT("Attempting to apply delta changes to entities before they have spawned"))
1152   Завершает вызов без значения
1155 Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1157 Объявляет — TArray<FInstancedActorsInstanceIndex> EntitiesToRemove;
1159 Объявляет — const TArray<FInstancedActorsDelta>& Deltas = InstanceDeltas.GetInstanceDeltas();
1161 Перебор — for (int32 InstanceDeltaIndex : InstanceDeltaIndices)
1163   Если (!ensureMsgf(Deltas.IsValidIndex(InstanceDeltaIndex), TEXT("Invalid InstanceDelta index %d (Num=%d) in ApplyInstanceDeltas"), InstanceDeltaIndex, Deltas.Num()))
1165     Переходит к следующей итерации — continue;
1168   Объявляет — const FInstancedActorsDelta& Delta = Deltas[InstanceDeltaIndex];
1169   Вызывает ApplyInstanceDelta(EntityManager, Delta, EntitiesToRemove)
1172 Вызывает RuntimeRemoveInstances(MakeArrayView(EntitiesToRemove))
```

<a id="sym-662276"></a>

## UInstancedActorsData::RollbackInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1175 · function

```
void UInstancedActorsData::RollbackInstanceDeltas(TConstArrayView<int32> InstanceDeltaIndices)
```

AST · строки 1175–1194

```
1177 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
1178   Вызывает UE_LOGF(LogInstancedActors, Verbose, "Rolling back %d instance deltas on %ls", InstanceDeltaIndices.Num(), *GetDebugName())
1181 Если (!ensureMsgf(HasSpawnedEntities(), TEXT("Attempting to rollback delta changes to entities before they have spawned")))
1183   Завершает вызов без значения
1186 Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1187 Объявляет — const TArray<FInstancedActorsDelta>& Deltas = InstanceDeltas.GetInstanceDeltas();
1188 Перебор — for (int32 InstanceDeltaIndex : InstanceDeltaIndices)
1190   Объявляет — const FInstancedActorsDelta& Delta = Deltas[InstanceDeltaIndex];
1192   Вызывает RollbackInstanceDelta(EntityManager, Delta)
```

<a id="sym-662277"></a>

## UInstancedActorsData::ApplyInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1196 · function

```
void UInstancedActorsData::ApplyInstanceDelta(FMassEntityManager & EntityManager,const FInstancedActorsDelta & InstanceDelta,TArray<FInstancedActorsInstanceIndex> & OutEntitiesToRemove)
```

AST · строки 1196–1217

```
1198 Объявляет — const int32 InstanceIndex = InstanceDelta.GetInstanceIndex().GetIndex();
1203 Если (!ensureMsgf(Entities.IsValidIndex(InstanceIndex), TEXT("Unexpected delta for unknown instance index %d. Have instances been removed and compacted since shipping?"), InstanceIndex))
1205   Завершает вызов без значения
1208 Объявляет — const FMassEntityHandle Entity = Entities[InstanceIndex];
1210 Если (EntityManager.IsEntityValid(Entity))
1212   Если (InstanceDelta.IsDestroyed())
1214     Вызывает OutEntitiesToRemove.Add(FInstancedActorsInstanceIndex(InstanceIndex))
```

<a id="sym-662278"></a>

## UInstancedActorsData::RollbackInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1219 · function

```
void UInstancedActorsData::RollbackInstanceDelta(FMassEntityManager & EntityManager,const FInstancedActorsDelta & InstanceDelta)
```

AST · строки 1219–1235

```
1224 Вызывает check(!GetManagerChecked().IsNetMode(NM_DedicatedServer))
1226 Объявляет — const int32 InstanceIndex = InstanceDelta.GetInstanceIndex().GetIndex();
1228 Вызывает check(Entities.IsValidIndex(InstanceIndex))
1229 Объявляет — const FMassEntityHandle Entity = Entities[InstanceIndex];
1231 Если (EntityManager.IsEntityValid(Entity))
1233   Вызывает ensureMsgf(!InstanceDelta.IsDestroyed(), TEXT("Attempting to rollback instance destruction. Instance destruction is currently a lossy operation and can't be reverted"))
```

<a id="sym-662279"></a>

## UInstancedActorsData::RuntimeRemoveInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1237 · function

```
void UInstancedActorsData::RuntimeRemoveInstances(TConstArrayView<FInstancedActorsInstanceIndex> InstancesToRemove)
```

AST · строки 1237–1305

```
1239 Если (InstancesToRemove.IsEmpty())
1241   Завершает вызов без значения
1244 Вызывает checkSlow(GetManagerChecked().GetWorld()->IsGameWorld())
1246 Объявляет — FMassEntityManager& MassEntityManager = GetMassEntityManagerChecked();
1249 Записывает в bRemovingInstances значение true
1252 Если (HasSpawnedEntities())
1255   Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
1256   Вызывает EntitiesToDestroy.Reserve(InstancesToRemove.Num())
1257   Перебор — for (FInstancedActorsInstanceIndex InstanceToRemove : InstancesToRemove)
1259     Если (ensure(Entities.IsValidIndex(InstanceToRemove.GetIndex())))
1261       Объявляет — FMassEntityHandle& EntityToRemove = Entities[InstanceToRemove.GetIndex()];
1262       Если (EntityToRemove.IsSet())
1264         Вызывает EntitiesToDestroy.Add(EntityToRemove)
1265         Вызывает EntityToRemove.Reset()
1272   Если (UE::InstancedActors::CVars::bDeferRuntimeRemoveInstancesEntityDestruction)
1274     Вызывает QueueEntitiesForDestruction(MoveTemp(EntitiesToDestroy))
1275     Если (UInstancedActorsSubsystem* IASubsystem = GetManagerChecked().GetInstancedActorSubsystem())
1277       Вызывает IASubsystem->MarkIADDirtyWithEntitiesPendingDestruction(*this)
1280   Иначе
1282     Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollectionsToDestroy;
1283     Вызывает UE::Mass::Utils::CreateEntityCollections(MassEntityManager, EntitiesToDestroy, FMassArchetypeEntityCollection::NoDuplicates, EntityCollectionsToDestroy)
1285     Вызывает MassEntityManager.BatchDestroyEntityChunks(EntityCollectionsToDestroy)
1289 Иначе
1291   Объявляет — uint16 InstancedRemoved = 0;
1292   Перебор — for (FInstancedActorsInstanceIndex InstanceToRemove : InstancesToRemove)
1294     Если (ensure(InstanceTransforms.IsValidIndex(InstanceToRemove.GetIndex())))
1296       Вызывает UE::InstancedActors::Helpers::InvalidateInstanceTransform(InstanceTransforms[InstanceToRemove.GetIndex()])
1297       Операция — ++InstancedRemoved
1301   Записывает в NumValidInstances значение FMath::Clamp(NumValidInstances - InstancedRemoved, 0u, NumValidInstances)
1304 Записывает в bRemovingInstances значение false
```

<a id="sym-662280"></a>

## UInstancedActorsData::RuntimeRemoveAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1307 · function

```
void UInstancedActorsData::RuntimeRemoveAllInstances()
```

AST · строки 1307–1351

```
1309 Вызывает checkSlow(GetManagerChecked().GetWorld()->IsGameWorld())
1311 Объявляет — FMassEntityManager& MassEntityManager = GetMassEntityManagerChecked();
1314 Записывает в bRemovingInstances значение true
1317 Если (HasSpawnedEntities())
1319   Если (UE::InstancedActors::CVars::bDeferRuntimeRemoveInstancesEntityDestruction)
1321     Вызывает QueueEntitiesForDestruction(MoveTemp(Entities))
1322     Если (UInstancedActorsSubsystem* IASubsystem = GetManagerChecked().GetInstancedActorSubsystem())
1324       Вызывает IASubsystem->MarkIADDirtyWithEntitiesPendingDestruction(*this)
1327   Иначе
1329     Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollectionsToDestroy;
1330     Вызывает UE::Mass::Utils::CreateEntityCollections(MassEntityManager, Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollectionsToDestroy)
1334     Вызывает MassEntityManager.BatchDestroyEntityChunks(EntityCollectionsToDestroy)
1337     Вызывает FMemory::Memzero(Entities.GetData(), Entities.GetTypeSize() * Entities.Num())
1341 Иначе
1343   Перебор — for (FTransform& InstanceTransform : InstanceTransforms)
1345     Вызывает UE::InstancedActors::Helpers::InvalidateInstanceTransform(InstanceTransform)
1347   Записывает в NumValidInstances значение 0
1350 Записывает в bRemovingInstances значение false
```

<a id="sym-662281"></a>

## UInstancedActorsData::EjectInstanceActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1353 · function

```
void UInstancedActorsData::EjectInstanceActor(FInstancedActorsInstanceIndex InstanceToEject,AActor & ActorToEject)
```

AST · строки 1353–1368

```
1355 Вызывает UE_LOGF(LogInstancedActors, Verbose, "Ejecting instanced actor: %ls", *ActorToEject.GetPathName())
1359 Объявляет — AActor* UnlinkedActor = UnlinkActor(InstanceToEject);
1360 Вызывает ensure(UnlinkedActor == &ActorToEject)
1367 Вызывает DestroyInstance(InstanceToEject)
```

<a id="sym-662282"></a>

## UInstancedActorsData::SetReplicatedActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1370 · function

```
void UInstancedActorsData::SetReplicatedActor(FInstancedActorsInstanceIndex Instance,AActor & ReplicatedActor)
```

AST · строки 1370–1427

```
1372 Вызывает checkf(!ReplicatedActor.HasAuthority(), TEXT("SetReplicatedActor must only be called on clients where we explictly connect actor to entities via UInstancedActorsComponent::OnRep_InstanceHandle"))
1374 Если (HasSpawnedEntities() == false)
1377   Вызывает CachedSetReplicatedActorRequests.Emplace(Instance, &ReplicatedActor)
1378   Завершает вызов без значения
1381 Если (!ensure(Entities.IsValidIndex(Instance.GetIndex())))
1383   Завершает вызов без значения
1386 Объявляет — const FMassEntityHandle& EntityHandle = Entities[Instance.GetIndex()];
1387 Если (!ensure(EntityHandle.IsValid()))
1389   Завершает вызов без значения
1392 Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1393 Если (!ensure(EntityManager.IsEntityValid(EntityHandle)))
1395   Завершает вызов без значения
1398 Объявляет — FMassActorFragment* ActorFragment = EntityManager.GetFragmentDataPtr<FMassActorFragment>(EntityHandle);
1399 Если (!ensure(ActorFragment))
1401   Завершает вызов без значения
1407 Если (ActorFragment->IsValid() && ActorFragment->Get() != &ReplicatedActor)
1409   Вызывает ActorFragment->ResetAndUpdateHandleMap()
1411   Вызывает check(!ActorFragment->IsValid())
1415 Если (ActorFragment->Get() != &ReplicatedActor)
1417   Вызывает ActorFragment->SetAndUpdateHandleMap(EntityHandle, &ReplicatedActor, /*bIsOwnedByMass*/ false)
1422 Если (UInstancedActorsSubsystem* InstancedActorSubsystem = GetManagerChecked().GetInstancedActorSubsystem())
1424   Объявляет — FInstancedActorsInstanceHandle InstanceHandle(*this, Instance);
1425   Вызывает InstancedActorSubsystem->MarkInstanceRepresentationDirty(InstanceHandle)
```

<a id="sym-662283"></a>

## UInstancedActorsData::ClearReplicatedActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1429 · function

```
void UInstancedActorsData::ClearReplicatedActor(FInstancedActorsInstanceIndex Instance,AActor & ExpectedActor)
```

AST с фрагментами · строки 1429–1488

```
1431 Вызывает checkf(!GetManagerChecked().HasAuthority(), TEXT("ClearReplicatedActor must only be called on clients where we explictly disconnect actors from entities via UInstancedActorsComponent::EndPlay"))
1434 Если (!Entities.IsValidIndex(Instance.GetIndex()))
1436   Завершает вызов без значения
1439 Объявляет — const FMassEntityHandle& EntityHandle = Entities[Instance.GetIndex()];
1440 Если (!EntityHandle.IsValid())
1442   Завершает вызов без значения
1445 Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1446 Если (!EntityManager.IsEntityValid(EntityHandle))
1448   Завершает вызов без значения
1452 Объявляет — FMassActorFragment* ActorFragment = EntityManager.GetFragmentDataPtr<FMassActorFragment>(EntityHandle);
1453 Если (!ensure(ActorFragment))
1455   Завершает вызов без значения
1462 Если (LIKELY(ActorFragment->Get(FMassActorFragment::EActorAccess::IncludeUnreachable) == &ExpectedActor))
1464   Вызывает ActorFragment->ResetAndUpdateHandleMap()
1466 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
1467   Операция — else { // Ensure ExpectedActor really was previously removed from Mass UWorld* World = GetManagerChecked().GetWorld()
1471   Вызывает check(World)
1472   Объявляет — UMassActorSubsystem* MassActorSubsystem = World->GetSubsystem<UMassActorSubsystem>();
1473   Если (ensure(MassActorSubsystem))
1475     Объявляет — FMassEntityHandle ExpectedActorEntityHandle = MassActorSubsystem->GetEntityHandleFromActor(&ExpectedActor);
1476     Вызывает ensure(!ExpectedActorEntityHandle.IsValid())
1478   Фрагмент с неоднозначным синтаксисом — }
1483 Если (UInstancedActorsSubsystem* InstancedActorSubsystem = GetManagerChecked().GetInstancedActorSubsystem())
1485   Объявляет — FInstancedActorsInstanceHandle InstanceHandle(*this, Instance);
1486   Вызывает InstancedActorSubsystem->MarkInstanceRepresentationDirty(InstanceHandle)
```

<a id="sym-662284"></a>

## UInstancedActorsData::UnlinkActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1490 · function

```
AActor * UInstancedActorsData::UnlinkActor(FInstancedActorsInstanceIndex InstanceToUnlink)
```

AST · строки 1490–1536

```
1493 Если (!ensure(Entities.IsValidIndex(InstanceToUnlink.GetIndex())))
1495   Возвращает nullptr
1498 Объявляет — const FMassEntityHandle& EntityHandle = Entities[InstanceToUnlink.GetIndex()];
1499 Если (!ensure(EntityHandle.IsValid()))
1501   Возвращает nullptr
1504 Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1505 Объявляет — FMassEntityView EntityView = FMassEntityView::TryMakeView(EntityManager, EntityHandle);
1506 Если (!ensure(EntityView.IsValid()))
1508   Возвращает nullptr
1511 Объявляет — FMassActorFragment* ActorFragment = EntityView.GetFragmentDataPtr<FMassActorFragment>();
1512 Если (!ensure(ActorFragment))
1514   Возвращает nullptr
1517 Объявляет — AActor* Actor = ActorFragment->GetMutable();
1518 Если (!IsValid(Actor))
1520   Возвращает nullptr
1524 Вызывает ActorFragment->ResetAndUpdateHandleMap()
1527 Объявляет — const FMassRepresentationParameters& RepresentationParams = EntityView.GetConstSharedFragmentData<FMassRepresentationParameters>();
1528 Объявляет — UInstancedActorsRepresentationActorManagement* RepresentationActorManagement = Cast<UInstancedActorsRepresentationActorManagement>(RepresentationParams.CachedRepresentationActorManagement);
1529 Если (ensure(RepresentationActorManagement))
1531   Вызывает check(Actor)
1532   Вызывает RepresentationActorManagement->OnActorUnlinked(*Actor)
1535 Возвращает Actor
```

<a id="sym-662285"></a>

## UInstancedActorsData::AllocateVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1538 · function

```
uint8 UInstancedActorsData::AllocateVisualization()
```

AST · строки 1538–1556

```
1541 Объявляет — int32 AllocatedVisualizationIndex = InstanceVisualizationAllocationFlags.FindAndSetFirstZeroBit();
1542 Если (AllocatedVisualizationIndex == INDEX_NONE)
1544   Записывает в AllocatedVisualizationIndex значение InstanceVisualizations.AddDefaulted()
1545   Вызывает InstanceVisualizationAllocationFlags.Add(true)
1547   Вызывает checkf(AllocatedVisualizationIndex < TNumericLimits<uint8>::Max(), TEXT("No more than UINT8_MAX - 1 InstanceVisualizations can be defined for a single UInstancedActorsData as uint8 is used to index InstanceVisualizations and UINT8_MAX is reserved for invalid index"))
1550 Вызывает check(AllocatedVisualizationIndex != INDEX_NONE)
1551 Вызывает check(InstanceVisualizations.IsValidIndex(AllocatedVisualizationIndex))
1552 Вызывает check(InstanceVisualizations.Num() == InstanceVisualizationAllocationFlags.Num())
1553 Вызывает check(InstanceVisualizationAllocationFlags[AllocatedVisualizationIndex] == true)
1555 Возвращает static_cast<uint8>(AllocatedVisualizationIndex)
```

<a id="sym-662286"></a>

## UInstancedActorsData::InitializeVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1558 · function

```
void UInstancedActorsData::InitializeVisualization(uint8 AllocatedVisualizationIndex,const FInstancedActorsVisualizationDesc & VisualizationDesc)
```

AST · строки 1558–1594

```
1560 Вызывает check(InstanceVisualizations.IsValidIndex(AllocatedVisualizationIndex))
1561 Вызывает check(InstanceVisualizationAllocationFlags.IsValidIndex(AllocatedVisualizationIndex))
1562 Вызывает check(InstanceVisualizationAllocationFlags[AllocatedVisualizationIndex] == true)
1563 Объявляет — FInstancedActorsVisualizationInfo& NewVisualization = InstanceVisualizations[AllocatedVisualizationIndex];
1566 Записывает в NewVisualization.VisualizationDesc значение VisualizationDesc
1569 Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
1570 Вызывает Manager.CreateISMComponents(NewVisualization.VisualizationDesc, SharedSettings, NewVisualization.ISMComponents)
1571 Вызывает Manager.RegisterInstanceDatasComponents(*this, NewVisualization.ISMComponents)
1574 Если (NewVisualization.ISMComponents.Num() >= 1)
1576   Вызывает INC_DWORD_STAT_BY(STAT_RegisteredISMs, NewVisualization.ISMComponents.Num())
1581   Объявляет — FStaticMeshInstanceVisualizationDesc MassVisualizationDesc = VisualizationDesc.ToMassVisualizationDesc();
1583   Объявляет — UWorld* World = Manager.GetWorld();
1584   Вызывает check(World)
1585   Объявляет — UInstancedActorsRepresentationSubsystem* RepresentationSubsystem = World->GetSubsystem<UInstancedActorsRepresentationSubsystem>();
1586   Вызывает check(RepresentationSubsystem)
1588   Записывает в NewVisualization.MassStaticMeshDescHandle значение RepresentationSubsystem->AddVisualDescWithISMComponents(MassVisualizationDesc, NewVisualization.ISMComponents)
1590   Вызывает ensureMsgf(NewVisualization.MassStaticMeshDescHandle.IsValid(), TEXT("Couldn't register instance visual description for %s InstanceVisualizations[%d]"), *GetDebugName(), InstanceVisualizations.Num() - 1)
1592   Вызывает UpdateCullDistance()
```

<a id="sym-662287"></a>

## UInstancedActorsData::QueueEntitiesForDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1596 · function

```
void UInstancedActorsData::QueueEntitiesForDestruction(TArray<FMassEntityHandle> && EntitiesToDestroy)
```

AST · строки 1596–1608

```
1598 Если (EntitiesToDestroy.IsEmpty())
1600   Завершает вызов без значения
1603 Если (HasSpawnedEntities())
1605   Объявляет — FScopeLock Lock(&PendingDestructionCS);
1606   Вызывает EntitiesPendingDestruction.Append(MoveTemp(EntitiesToDestroy))
```

<a id="sym-662288"></a>

## UInstancedActorsData::AddVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1610 · function

```
uint8 UInstancedActorsData::AddVisualization(FInstancedActorsVisualizationDesc & InOutVisualizationDesc)
```

AST · строки 1610–1624

```
1613 Объявляет — uint8 NewVisualizationIndex = AllocateVisualization();
1615 Если (ExemplarActorData.IsValid() && ExemplarActorData->Actor)
1617   Вызывает GetManagerChecked().GetInstancedActorSubsystemChecked().ModifyVisualDescriptionForActor(TNotNull<AActor*>(ExemplarActorData->Actor.Get()), InOutVisualizationDesc)
1621 Вызывает InitializeVisualization(NewVisualizationIndex, InOutVisualizationDesc)
1623 Возвращает NewVisualizationIndex
```

<a id="sym-662289"></a>

## UInstancedActorsData::AddVisualizationAsync

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1626 · function

```
uint8 UInstancedActorsData::AddVisualizationAsync(const FInstancedActorsSoftVisualizationDesc & SoftVisualizationDesc)
```

AST · строки 1626–1682

```
1629 Объявляет — TArray<FSoftObjectPath> VisualizationAssetsToLoad;
1630 Вызывает SoftVisualizationDesc.GetAssetsToLoad(VisualizationAssetsToLoad)
1633 Если (UE::InstancedActors::CVars::bForceSyncLoadVisualizations || VisualizationAssetsToLoad.IsEmpty())
1636   Объявляет — FInstancedActorsVisualizationDesc VisualizationDesc(SoftVisualizationDesc);
1637   Объявляет — const uint8 NewVisualizationIndex = AddVisualization(VisualizationDesc);
1638   Возвращает NewVisualizationIndex
1641 Иначе
1644   Объявляет — uint8 ReservedVisualizationIndex = AllocateVisualization();
1646   Вызывает check(InstanceVisualizations.IsValidIndex(ReservedVisualizationIndex))
1647   Объявляет — FInstancedActorsVisualizationInfo& ReservedVisualization = InstanceVisualizations[ReservedVisualizationIndex];
1649   Объявляет — TWeakObjectPtr<UInstancedActorsSubsystem> WeakInstancedActorsSubsystem = GetManagerChecked().GetInstancedActorSubsystem();
1652   Записывает в ReservedVisualization.AssetLoadHandle значение UAssetManager::Get().GetStreamableManager().RequestAsyncLoad(VisualizationAssetsToLoad, FStreamableDelegate::CreateWeakLambda(this, [this, SoftVisualizationDesc, ReservedVisualizationIndex, WeakInstancedActorsSubsystem]() { // Check visualization is still allocated if (!ensure(InstanceVisualizations.IsValidIndex(ReservedVisualizationIndex))) { return; } check(InstanceVisualizationAllocationFlags.IsValidIndex(ReservedVisualizationIndex)); if (!ensure(InstanceVisualizationAllocationFlags[ReservedVisualizationIndex] == true)) { return; } FInstancedActorsVisualizationInfo& Visualization = InstanceVisualizations[ReservedVisualizationIndex]; // Resolve hard visualization description FInstancedActorsVisualizationDesc VisualizationDesc(SoftVisualizationDesc); if (WeakInstancedActorsSubsystem.IsValid() && ExemplarActorData.IsValid() && ExemplarActorData->Actor) { WeakInstancedActorsSubsystem->ModifyVisualDescriptionForActor(TNotNull<AActor*>(ExemplarActorData->Actor.Get()), VisualizationDesc); } // Init reserved visualization InitializeVisualization(ReservedVisualizationIndex, VisualizationDesc); Visualization.AssetLoadHandle.Reset(); }))
1680   Возвращает ReservedVisualizationIndex
```

<a id="sym-662290"></a>

## UInstancedActorsData::AddVisualizationAsync::__anon382d17eb0702

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1653 · function

```
UInstancedActorsData::AddVisualizationAsync::__anon382d17eb0702()
```

Лямбда AST · строки 1653–1678

```
1652 Захват лямбды — [this, SoftVisualizationDesc, ReservedVisualizationIndex, WeakInstancedActorsSubsystem]
1655 Если (!ensure(InstanceVisualizations.IsValidIndex(ReservedVisualizationIndex)))
1657   Завершает вызов без значения
1659 Вызывает check(InstanceVisualizationAllocationFlags.IsValidIndex(ReservedVisualizationIndex))
1660 Если (!ensure(InstanceVisualizationAllocationFlags[ReservedVisualizationIndex] == true))
1662   Завершает вызов без значения
1664 Объявляет — FInstancedActorsVisualizationInfo& Visualization = InstanceVisualizations[ReservedVisualizationIndex];
1667 Объявляет — FInstancedActorsVisualizationDesc VisualizationDesc(SoftVisualizationDesc);
1669 Если (WeakInstancedActorsSubsystem.IsValid() && ExemplarActorData.IsValid() && ExemplarActorData->Actor)
1671   Вызывает WeakInstancedActorsSubsystem->ModifyVisualDescriptionForActor(TNotNull<AActor*>(ExemplarActorData->Actor.Get()), VisualizationDesc)
1675 Вызывает InitializeVisualization(ReservedVisualizationIndex, VisualizationDesc)
1677 Вызывает Visualization.AssetLoadHandle.Reset()
```

<a id="sym-662291"></a>

## UInstancedActorsData::ForEachVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1684 · function

```
void UInstancedActorsData::ForEachVisualization(TFunctionRef<bool (uint8,const FInstancedActorsVisualizationInfo &)> InFunction,const bool bSkipAsyncLoadingVisualizations) const
```

AST · строки 1684–1705

```
1687 Цикл — for (TConstSetBitIterator<> AllocatedVisualizationsIt(InstanceVisualizationAllocationFlags); AllocatedVisualizationsIt; ++AllocatedVisualizationsIt)
1689   Объявляет — uint8 VisualizationIndex = static_cast<uint8>(AllocatedVisualizationsIt.GetIndex());
1691   Вызывает check(InstanceVisualizations.IsValidIndex(VisualizationIndex))
1692   Объявляет — const FInstancedActorsVisualizationInfo& Visualization = InstanceVisualizations[VisualizationIndex];
1694   Если (bSkipAsyncLoadingVisualizations && UNLIKELY(Visualization.IsAsyncLoading()))
1696     Переходит к следующей итерации — continue;
1699   Объявляет — const bool bContinue = InFunction(VisualizationIndex, Visualization);
1700   Если (!bContinue)
1702     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-662292"></a>

## UInstancedActorsData::SwitchInstanceVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1707 · function

```
void UInstancedActorsData::SwitchInstanceVisualization(FInstancedActorsInstanceIndex InstanceToSwitch,uint8 NewVisualizationIndex)
```

AST · строки 1707–1727

```
1709 Если (!ensure(InstanceVisualizations.IsValidIndex(NewVisualizationIndex)) || !ensure(Entities.IsValidIndex(InstanceToSwitch.GetIndex())))
1711   Завершает вызов без значения
1714 Объявляет — FMassEntityManager& MassEntityManager = GetMassEntityManagerChecked();
1715 Объявляет — const FMassEntityHandle& EntityHandle = Entities[InstanceToSwitch.GetIndex()];
1716 Если (!ensure(MassEntityManager.IsEntityValid(EntityHandle)))
1718   Завершает вызов без значения
1721 Объявляет — const FInstancedActorsVisualizationInfo& NewVisualization = InstanceVisualizations[NewVisualizationIndex];
1723 Объявляет — FInstancedActorsMeshSwitchFragment MeshSwitchFragment;
1724 Записывает в MeshSwitchFragment.NewStaticMeshDescHandle значение NewVisualization.MassStaticMeshDescHandle
1726 Вызывает MassEntityManager.Defer().PushCommand<FMassCommandAddFragmentInstances>(EntityHandle, MeshSwitchFragment)
```

<a id="sym-662293"></a>

## UInstancedActorsData::RemoveVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1729 · function

```
void UInstancedActorsData::RemoveVisualization(uint8 VisualizationIndex)
```

AST · строки 1729–1791

```
1731 Если (!ensure(InstanceVisualizations.IsValidIndex(VisualizationIndex)))
1733   Завершает вызов без значения
1736 Вызывает check(InstanceVisualizationAllocationFlags.IsValidIndex(VisualizationIndex))
1737 Объявляет — const bool bIsAllocated = InstanceVisualizationAllocationFlags[VisualizationIndex];
1738 Если (!ensure(bIsAllocated))
1740   Завершает вызов без значения
1743 Объявляет — FInstancedActorsVisualizationInfo& RemovedVisualization = InstanceVisualizations[VisualizationIndex];
1746 Если (RemovedVisualization.AssetLoadHandle.IsValid())
1748   Вызывает RemovedVisualization.AssetLoadHandle->CancelHandle()
1749   Вызывает RemovedVisualization.AssetLoadHandle.Reset()
1753 Если (RemovedVisualization.MassStaticMeshDescHandle.IsValid())
1755   Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
1756   Объявляет — UWorld* World = Manager.GetWorld();
1757   Вызывает check(World)
1758   Объявляет — UInstancedActorsRepresentationSubsystem* RepresentationSubsystem = World->GetSubsystem<UInstancedActorsRepresentationSubsystem>();
1759   Вызывает check(RepresentationSubsystem)
1760   Вызывает RepresentationSubsystem->RemoveVisualDesc(RemovedVisualization.MassStaticMeshDescHandle)
1762   Перебор — for (UInstancedStaticMeshComponent* ISMComponent : RemovedVisualization.ISMComponents)
1764     Если (ensure(IsValid(ISMComponent)))
1766       Вызывает Manager.UnregisterInstanceDatasComponent(*ISMComponent)
1767       Вызывает ISMComponent->DestroyComponent()
1768       Вызывает DEC_DWORD_STAT(STAT_RegisteredISMs)
1774 Записывает в RemovedVisualization значение FInstancedActorsVisualizationInfo()
1775 Вызывает check(InstanceVisualizationAllocationFlags.IsValidIndex(VisualizationIndex))
1776 Записывает в InstanceVisualizationAllocationFlags[VisualizationIndex] значение false
1787 Если (UE::InstancedActors::CVars::bReleaseEntityTemplateWhenRemovingVisualization)
1789   Вызывает ReleaseEntityTemplate()
```

<a id="sym-662294"></a>

## UInstancedActorsData::RemoveAllVisualizations

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1793 · function

```
void UInstancedActorsData::RemoveAllVisualizations()
```

AST · строки 1793–1803

```
1795 Цикл — for (uint8 VisualizationIndex = 0; VisualizationIndex < InstanceVisualizations.Num(); ++VisualizationIndex)
1797   Вызывает RemoveVisualization(VisualizationIndex)
1799 Вызывает check(!InstanceVisualizationAllocationFlags.Contains(true))
1801 Вызывает InstanceVisualizations.Reset()
1802 Вызывает InstanceVisualizationAllocationFlags.Reset()
```

<a id="sym-662295"></a>

## UInstancedActorsData::DestroyInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1805 · function

```
void UInstancedActorsData::DestroyInstance(FInstancedActorsInstanceIndex InstanceToDestroy)
```

AST · строки 1805–1826

```
1807 Объявляет — AInstancedActorsManager& Manager = GetManagerChecked();
1808 Если (Manager.HasAuthority())
1810   Вызывает Manager.FlushNetDormancy()
1813   Вызывает InstanceDeltas.SetInstanceDestroyed(InstanceToDestroy)
1816   Вызывает RuntimeRemoveInstances(MakeArrayView(&InstanceToDestroy, 1))
1818   Вызывает Manager.RequestPersistentDataSave()
1820 Иначе
1824   Вызывает RuntimeRemoveInstances(MakeArrayView(&InstanceToDestroy, 1))
```

<a id="sym-662296"></a>

## UInstancedActorsData::OnInstancedActorDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1828 · function

```
void UInstancedActorsData::OnInstancedActorDestroyed(AActor & DestroyedActor,const FMassEntityHandle EntityHandle)
```

AST · строки 1828–1860

```
1832 Если (bRemovingInstances)
1834   Завершает вызов без значения
1837 Объявляет — FInstancedActorsInstanceIndex DestroyedInstanceIndex = GetInstanceIndexForEntity(EntityHandle);
1838 Если (ensureMsgf(DestroyedInstanceIndex.IsValid(), TEXT("Somehow OnInstancedActorDestroyed was received for an actor which we assume was spawned by InstancedActors but %s isn't tracking this entity"), *GetDebugName()))
1844   Объявляет — AActor* UnlinkedActor = UnlinkActor(DestroyedInstanceIndex);
1845   Вызывает ensureMsgf(UnlinkedActor == &DestroyedActor || UnlinkedActor == nullptr , TEXT("%hs: Unexpected Unlink result. Actor being destroyed: %s, actor unlinked %s") , __FUNCTION__, *DestroyedActor.GetName(), *UnlinkedActor->GetName())
1858   Вызывает DestroyInstance(DestroyedInstanceIndex)
```

<a id="sym-662297"></a>

## UInstancedActorsData::OnInstancedActorMoved

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1862 · function

```
bool UInstancedActorsData::OnInstancedActorMoved(AActor & MovedActor,const FMassEntityHandle EntityHandle)
```

AST · строки 1862–1894

```
1864 Объявляет — const FInstancedActorsSettings& Settings = GetSettings<const FInstancedActorsSettings>();
1867 Если (Settings.bEjectOnActorMoved)
1869   Объявляет — FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1870   Если (ensure(EntityManager.IsEntityValid(EntityHandle)))
1872     Объявляет — FMassEntityView EntityView(EntityManager, EntityHandle);
1873     Объявляет — const FTransformFragment* TransformFragment = EntityView.GetFragmentDataPtr<FTransformFragment>();
1874     Если (ensure(TransformFragment != nullptr))
1876       Объявляет — const float SquareDistanceMoved = FVector::DistSquared(TransformFragment->GetTransform().GetLocation(), MovedActor.GetActorLocation());
1877       Если (SquareDistanceMoved > FMath::Square(Settings.ActorEjectionMovementThreshold))
1879         Объявляет — const FInstancedActorsFragment* InstancedActorFragment = EntityView.GetFragmentDataPtr<FInstancedActorsFragment>();
1880         Если (ensure(InstancedActorFragment != nullptr))
1882           Вызывает EjectInstanceActor(InstancedActorFragment->InstanceIndex, MovedActor)
1885           Возвращает true
1893 Возвращает false
```

<a id="sym-662298"></a>

## UInstancedActorsData::OnPersistentDataRestored

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1896 · function

```
void UInstancedActorsData::OnPersistentDataRestored()
```

Передаёт управление ApplyInstanceDeltas без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1896–1901

```
1900 Вызывает ApplyInstanceDeltas()
```

<a id="sym-662299"></a>

## UInstancedActorsData::OnRep_InstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1903 · function

```
void UInstancedActorsData::OnRep_InstanceDeltas(TConstArrayView<int32> UpdatedInstanceDeltaIndices)
```

Передаёт управление ApplyInstanceDeltas с аргументами UpdatedInstanceDeltaIndices. Сам вызов записан как отдельная инструкция.

AST · строки 1903–1906

```
1905 Вызывает ApplyInstanceDeltas(UpdatedInstanceDeltaIndices)
```

<a id="sym-662300"></a>

## UInstancedActorsData::OnRep_PreRemoveInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1908 · function

```
void UInstancedActorsData::OnRep_PreRemoveInstanceDeltas(TConstArrayView<int32> RemovedInstanceDeltaIndices)
```

Передаёт управление RollbackInstanceDeltas с аргументами RemovedInstanceDeltaIndices. Сам вызов записан как отдельная инструкция.

AST · строки 1908–1911

```
1910 Вызывает RollbackInstanceDeltas(RemovedInstanceDeltaIndices)
```

<a id="sym-662301"></a>

## UInstancedActorsData::GetEntityIndexFromCollisionIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsData.cpp, строка 1913 · function

```
int32 UInstancedActorsData::GetEntityIndexFromCollisionIndex(const UInstancedStaticMeshComponent & ISMComponent,const int32 CollisionIndex) const
```

AST с фрагментами · строки 1913–2041

```
1915 Объявляет — const UInstancedActorsRepresentationSubsystem* RepresentationSubsystem = UWorld::GetSubsystem<UInstancedActorsRepresentationSubsystem>(GetWorld());
1916 Если (!ensure(RepresentationSubsystem))
1918   Возвращает INDEX_NONE
1921 Ветка препроцессора — #if DO_COLLISION_INDEX_DEBUG
1922   Объявляет — const FMassEntityManager& EntityManager = UWorld::GetSubsystem<UMassEntitySubsystem>(GetWorld())->GetEntityManager();
1923   Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("%s collision index to entity, looking for %d"), *GetNameSafe(ActorClass), CollisionIndex)
1926 Объявляет — TArray<int32>* RelevantIdMap = nullptr;
1928 Перебор — for (const FInstancedActorsVisualizationInfo& IAVisualization : InstanceVisualizations)
1930   Объявляет — const int32 ISMComponentIndex = IAVisualization.ISMComponents.Find(const_cast<UInstancedStaticMeshComponent*>(&ISMComponent));
1931   Если (ISMComponentIndex != INDEX_NONE)
1934     Объявляет — const FMassISMCSharedData* RelevantISMCData = RepresentationSubsystem->GetISMCSharedDataForInstancedStaticMesh(&ISMComponent);
1936     Вызывает ensureMsgf(RelevantISMCData && RelevantISMCData->GetISMComponent() == &ISMComponent, TEXT("We never expect to hit this ensure. Failing the test indicates serious mis-setup."))
1940     Если (RelevantISMCData && (RelevantISMCData->GetComponentInstanceIdTouchCounter() != IAVisualization.CachedTouchCounter))
1942       Вызывает QUICK_SCOPE_CYCLE_COUNTER(IA_EntityIndexCaching)
1943       Объявляет — const FMassISMCSharedData::FEntityToPrimitiveIdMap& IdMap = RelevantISMCData->GetEntityPrimitiveToIdMap();
1945       Ветка препроцессора — #if DO_COLLISION_INDEX_DEBUG
1946         Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("\tRecaching map. Stored touch %d, current %d"), IAVisualization.CachedTouchCounter, RelevantISMCData->GetComponentInstanceIdTouchCounter())
1947         Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("\t\t(initial) Valid entities: %d; ISM collision map size: %d"), NumValidInstances, IdMap.Num())
1948         Вызывает CVLOG_COLLISIONINDEX(ISMComponent.GetNumInstances() != IdMap.Num(), this, LogInstancedActors, Error, TEXT("\t\tMismatch with num ISM instances: %d"), ISMComponent.GetNumInstances())
1950         Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("\t\tISM map:"))
1951         Перебор — for (auto Pair : IdMap)
1953           Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("\t\t\t%s -> %d"), *Pair.Key.DebugGetDescription(), ISMComponent.GetInstanceIndexForId(Pair.Value))
1957       Вызывает IAVisualization.CollisionIndexToEntityIndexMap.Reset()
1958       Объявляет — int32 MaxIndex = INDEX_NONE;
1960       Вызывает IAVisualization.CollisionIndexToEntityIndexMap.Init(INDEX_NONE, ISMComponent.GetNumInstances())
1962       Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("\t\tResulting mapping:"))
1963       Цикл — for (int32 EntityIndex = 0; EntityIndex < Entities.Num(); ++EntityIndex)
1965         Если (Entities[EntityIndex].IsValid() == false)
1967           Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("\t\t\t%d: --- "), EntityIndex)
1968           Переходит к следующей итерации — continue;
1970         Объявляет — const FMassEntityHandle EntityHandle = Entities[EntityIndex];
1972         Если (const FPrimitiveInstanceId* PrimitiveInstanceId = IdMap.Find(EntityHandle))
1974           Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Verbose, TEXT("\t\t\t%d: %s collision index: %d"), EntityIndex, *EntityHandle.DebugGetDescription(), ISMComponent.GetInstanceIndexForId(*PrimitiveInstanceId))
1976           Объявляет — const int32 InstanceIndex = ISMComponent.GetInstanceIndexForId(*PrimitiveInstanceId);
1977           Вызывает check(InstanceIndex >= 0)
1978           Записывает в MaxIndex значение FMath::Max(MaxIndex, InstanceIndex)
1979           Если (IAVisualization.CollisionIndexToEntityIndexMap.Num() <= InstanceIndex)
1981             Объявляет — const int32 FirstNewIndex = IAVisualization.CollisionIndexToEntityIndexMap.Num();
1982             Вызывает IAVisualization.CollisionIndexToEntityIndexMap.AddUninitialized(InstanceIndex - IAVisualization.CollisionIndexToEntityIndexMap.Num() + 1)
1984             Цикл — for (int32 NewElementIndex = FirstNewIndex; NewElementIndex < IAVisualization.CollisionIndexToEntityIndexMap.Num() - 1; ++NewElementIndex)
1986               Записывает в IAVisualization.CollisionIndexToEntityIndexMap[NewElementIndex] значение INDEX_NONE
1989           Записывает в IAVisualization.CollisionIndexToEntityIndexMap[InstanceIndex] значение EntityIndex
1991         Ветка препроцессора — #if DO_COLLISION_INDEX_DEBUG
1992           Фрагмент с неоднозначным синтаксисом — else { if (const bool bIsValidEntity = EntityManager.IsEntityValid(EntityHandle)) {
1996           Объявляет — const FMassActorFragment* ActorInfo = EntityManager.GetFragmentDataPtr<FMassActorFragment>(EntityHandle);
1997           Если (const bool bIsActor = ActorInfo && (ActorInfo->Get() != nullptr))
1999             Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, VeryVerbose, TEXT("\t\t\t%d: %s collision index: none, is an ACTOR"), EntityIndex, *EntityHandle.DebugGetDescription())
2001           Иначе
2003             Вызывает VLOG_COLLISIONINDEX(this, LogInstancedActors, Error, TEXT("\t\t\t%d: %s collision index: NOT FOUND!"), EntityIndex, *EntityHandle.DebugGetDescription())
2006       Операция — else { VLOG_COLLISIONINDEX(this, LogInstancedActors, Warning, TEXT("\t\t\t%d: %s NO collision index - STALE handle"), EntityIndex, *EntityHandle.DebugGetDescription())
2011   Операция — #endif // DO_COLLISION_INDEX_DEBUG
2017 Вызывает IAVisualization.CollisionIndexToEntityIndexMap.SetNum(MaxIndex + 1)
2018 Записывает в IAVisualization.CachedTouchCounter значение RelevantISMCData->GetComponentInstanceIdTouchCounter()
```

<a id="sym-662302"></a>

## UE::InstancedActors::Debug::Cmds::AuditInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 52 · prototype

```
void UE::InstancedActors::Debug::Cmds::AuditInstances(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0663.md#sym-662304)

<a id="sym-662303"></a>

## UE::InstancedActors::Debug::Cmds::AuditPersistence

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 53 · prototype

```
void UE::InstancedActors::Debug::Cmds::AuditPersistence(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0663.md#sym-662305)

<a id="sym-662304"></a>

## UE::InstancedActors::Debug::Cmds::AuditInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 70 · function

```
void UE::InstancedActors::Debug::Cmds::AuditInstances(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

AST · строки 70–88

```
72 Объявляет — bool bDebugDraw = Args.Num() ? FCString::ToBool(*Args[0]) : false;
73 Объявляет — float DebugDrawDuration = Args.Num() > 1 ? FCString::Atof(*Args[1]) : 10.0f;
75 Объявляет — int32 InstanceCountGrandTotal = 0;
77 Цикл — for (TActorIterator<AInstancedActorsManager> MangerIt(World); MangerIt; ++MangerIt)
79   Объявляет — AInstancedActorsManager* Manager = *MangerIt;
80   Вызывает check(Manager)
82   Вызывает Manager->AuditInstances(Ar, bDebugDraw, DebugDrawDuration)
84   Обновляет InstanceCountGrandTotal операцией += с Manager->GetNumValidInstances()
87 Вызывает Ar.Logf(TEXT("Total Num Instances: %d"), InstanceCountGrandTotal)
```

<a id="sym-662305"></a>

## UE::InstancedActors::Debug::Cmds::AuditPersistence

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 91 · function

```
void UE::InstancedActors::Debug::Cmds::AuditPersistence(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

AST · строки 91–139

```
93 Если (!ensureMsgf(World->IsGameWorld(), TEXT("IA.AuditPersistence called for non-game world")))
95   Завершает вызов без значения
98 Объявляет — FString IAMPersistenceAuditFilename = FPaths::CreateTempFilename(*FPaths::ProjectLogDir(), TEXT("IAMPersistenceAudit"), TEXT(".json"));
99 Объявляет — TUniquePtr<FArchive> IAMPersistenceAuditFileAr(IFileManager::Get().CreateFileWriter(*IAMPersistenceAuditFilename));
100 Если (!ensureMsgf(IAMPersistenceAuditFileAr.IsValid(), TEXT("Couldn't create IAM Persistence Audit File at %s"), *IAMPersistenceAuditFilename))
102   Завершает вызов без значения
104 Записывает в IAMPersistenceAuditFileAr->ArIsSaveGame значение true
105 Объявляет — FJsonArchiveOutputFormatter JsonFormatter(*IAMPersistenceAuditFileAr);
106 Объявляет — FStructuredArchive StructuredArchive(JsonFormatter);
107 Объявляет — FStructuredArchiveSlot RootSlot = StructuredArchive.Open();
108 Объявляет — FStructuredArchiveStream Stream = RootSlot.EnterStream();
110 Объявляет — TArray<uint8> ScratchMem;
112 Цикл — for (TActorIterator<AInstancedActorsManager> MangerIt(World); MangerIt; ++MangerIt)
114   Объявляет — AInstancedActorsManager* Manager = *MangerIt;
115   Вызывает check(Manager)
117   Объявляет — FStructuredArchiveSlot StreamElement = Stream.EnterElement();
118   Объявляет — FStructuredArchiveRecord Record = StreamElement.EnterRecord();
120   Ветка препроцессора — #if WITH_EDITOR
121     Объявляет — FString Label = Manager->GetActorLabel();
122     Операция — Record << SA_VALUE(TEXT("Label"), Label)
124   Объявляет — FString Name = Manager->GetPathName();
125   Операция — Record << SA_VALUE(TEXT("Name"), Name)
128   Вызывает ScratchMem.Reset()
129   Объявляет — FMemoryWriter MemWriter(ScratchMem);
130   Записывает в MemWriter.ArIsSaveGame значение true
131   Вызывает Manager->Serialize(MemWriter)
132   Объявляет — int32 BinarySize = ScratchMem.Num();
133   Операция — Record << SA_VALUE(TEXT("BinarySize"), BinarySize)
135   Вызывает Manager->Serialize(Record)
138 Вызывает Ar.Logf(ELogVerbosity::Display, TEXT("IAM Persistence Audit saved to:\n\t%s"), *IAMPersistenceAuditFilename)
```

<a id="sym-662306"></a>

## UE::InstancedActors::Debug::DebugDrawManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 143 · function

```
void UE::InstancedActors::Debug::DebugDrawManager(const int32 & DebugDrawMode,const AInstancedActorsManager & Manager)
```

AST · строки 143–156

```
145 Объявляет — const FBox ManagerBounds = Manager.GetInstanceBounds();
146 Вызывает UE::InstancedActors::Debug::DrawDebugSolidBox(DebugDrawMode, Manager.GetWorld(), /*LogOwner*/&Manager, "LogInstancedActors", ELogVerbosity::Display, ManagerBounds, FColor::Purple, TEXT("%s"), *Manager.GetName())
148 Ветка препроцессора — #if ENABLE_VISUAL_LOG
149   Если (UE::InstancedActors::Debug::ShouldVisLog(DebugDrawMode))
151     Объявляет — FStringOutputDevice InstanceAudit;
152     Вызывает Manager.AuditInstances(InstanceAudit)
153     Вызывает UE_VLOG(&Manager, LogInstancedActors, Display, TEXT("%s"), *InstanceAudit)
```

<a id="sym-662307"></a>

## UE::InstancedActors::Debug::LogInstanceCountsOnScreen

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 158 · function

```
void UE::InstancedActors::Debug::LogInstanceCountsOnScreen(const int32 & DebugDrawMode,const AInstancedActorsManager & Manager,float TimeToDisplay,FColor Color)
```

AST · строки 158–169

```
160 Если (ShouldDebugDraw(DebugDrawMode))
162   Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, TimeToDisplay, Color, FString::Printf(TEXT("%s:"), *Manager.GetPathName()))
163   Перебор — for (UInstancedActorsData* InstanceData : Manager.GetAllInstanceData())
165     Вызывает check(IsValid(InstanceData))
166     Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, TimeToDisplay, Color, FString::Printf(TEXT("\t%d %s"), InstanceData->GetNumInstances(), *InstanceData->ActorClass->GetName()))
```

<a id="sym-662308"></a>

## UE::InstancedActors::Debug::DebugDrawAllInstanceLocations

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 171 · function

```
void UE::InstancedActors::Debug::DebugDrawAllInstanceLocations(const int32 & DebugDrawMode,ELogVerbosity::Type Verbosity,const AInstancedActorsManager & Manager,const TOptional<FColor> Color,const UObject * LogOwner,const FName & CategoryName)
```

AST · строки 171–190

```
173 Если (DebugDrawMode <= UE::InstancedActors::Debug::DrawMode::None)
175   Завершает вызов без значения
178 Объявляет — auto MakeRandomColorForInstanceActorClass = [](const FInstancedActorsInstanceHandle& InstanceHandle) { return FColor::MakeRandomSeededColor(GetTypeHash(InstanceHandle.GetInstanceActorDataChecked().ActorClass->GetFName())); };
183 Вызывает Manager.ForEachInstance([&](const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext) { const FColor InstanceColor = Color.IsSet() ? *Color : MakeRandomColorForInstanceActorClass(InstanceHandle); UE::InstancedActors::Debug::DebugDrawLocation(DebugDrawMode, InstanceHandle.GetManager()->GetWorld(), /*LogOwner*/LogOwner, CategoryName, Verbosity, InstanceTransform.GetLocation(), /*Size*/30.0f, InstanceColor, TEXT("%d"), InstanceHandle.GetIndex()); return true; })
```

<a id="sym-662309"></a>

## UE::InstancedActors::Debug::DebugDrawAllInstanceLocations::__anonb7d07d980102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 179 · function

```
UE::InstancedActors::Debug::DebugDrawAllInstanceLocations::__anonb7d07d980102(const FInstancedActorsInstanceHandle& InstanceHandle)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — []
180 Возвращает FColor::MakeRandomSeededColor(GetTypeHash(InstanceHandle.GetInstanceActorDataChecked().ActorClass->GetFName()))
```

<a id="sym-662310"></a>

## UE::InstancedActors::Debug::DebugDrawAllInstanceLocations::__anonb7d07d980202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 184 · function

```
UE::InstancedActors::Debug::DebugDrawAllInstanceLocations::__anonb7d07d980202(const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext)
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [&]
185 Объявляет — const FColor InstanceColor = Color.IsSet() ? *Color : MakeRandomColorForInstanceActorClass(InstanceHandle);
186 Вызывает UE::InstancedActors::Debug::DebugDrawLocation(DebugDrawMode, InstanceHandle.GetManager()->GetWorld(), /*LogOwner*/LogOwner, CategoryName, Verbosity, InstanceTransform.GetLocation(), /*Size*/30.0f, InstanceColor, TEXT("%d"), InstanceHandle.GetIndex())
188 Возвращает true
```

<a id="sym-662311"></a>

## UE::InstancedActors::Debug::DebugDrawModifierVolumeBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 192 · function

```
void UE::InstancedActors::Debug::DebugDrawModifierVolumeBounds(const int32 & DebugDrawMode,const UInstancedActorsModifierVolumeComponent & ModifierVolume,const FColor & Color)
```

AST · строки 192–211

```
194 Выбор ветви — switch (ModifierVolume.Shape)
196   Ветка EInstancedActorsVolumeShape::Box
198     Объявляет — const FBox BoxBounds = ModifierVolume.Bounds.GetBox();
199     Вызывает UE::InstancedActors::Debug::DrawDebugSolidBox(DebugDrawMode, ModifierVolume.GetWorld(), /*LogOwner*/ModifierVolume.GetWorld(), "LogInstancedActors", ELogVerbosity::Display, BoxBounds, Color, TEXT(""))
200     Выходит из ближайшего цикла или switch — break;
202   Ветка EInstancedActorsVolumeShape::Sphere
204     Объявляет — const FSphere SphereBounds = ModifierVolume.Bounds.GetSphere();
205     Вызывает UE::InstancedActors::Debug::DebugDrawSphere(DebugDrawMode, ModifierVolume.GetWorld(), /*LogOwner*/ModifierVolume.GetWorld(), "LogInstancedActors", ELogVerbosity::Display, SphereBounds, Color, TEXT(""))
206     Выходит из ближайшего цикла или switch — break;
208   Ветка default
209     Вызывает checkNoEntry()
```

<a id="sym-662312"></a>

## UE::InstancedActors::Debug::DebugDrawModifierVolumeAddedToManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebug.cpp, строка 213 · function

```
void UE::InstancedActors::Debug::DebugDrawModifierVolumeAddedToManager(const int32 & DebugDrawMode,const AInstancedActorsManager & Manager,const UInstancedActorsModifierVolumeComponent & AddedModifierVolume)
```

AST · строки 213–227

```
215 Если (ShouldDebugDraw(DebugDrawMode))
217   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
218     Вызывает DrawDebugDirectionalArrow(Manager.GetWorld(), AddedModifierVolume.GetComponentLocation(), Manager.GetActorLocation(), /*ArrowSize*/30.0f, FColorList::LightBlue, /*bPersistentLines*/true)
221 Если (ShouldVisLog(DebugDrawMode))
223   Ветка препроцессора — #if ENABLE_VISUAL_LOG
224     Вызывает UE_VLOG_ARROW(AddedModifierVolume.GetWorld(), "LogInstancedActors", Display, AddedModifierVolume.GetComponentLocation(), Manager.GetActorLocation(), FColorList::LightBlue, TEXT("%s"), *Manager.GetName())
```

<a id="sym-662313"></a>

## UE::InstancedActors::Debug::ShouldDebugDraw

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 34 · function

```
bool UE::InstancedActors::Debug::ShouldDebugDraw()
```

AST · строки 34–37

```
36 Возвращает bDebugDrawMissingActors || bDebugDrawDetailedCurrentRepresentation || bDebugDrawAllEntities
```

<a id="sym-662314"></a>

## UE::InstancedActors::Debug::GetDetailedColor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 65 · function

```
FColor UE::InstancedActors::Debug::GetDetailedColor(const EMassRepresentationType Representation)
```

AST · строки 65–85

```
68 Объявляет — FColor DrawColor = FColor::Red;
69 Выбор ветви — switch (Representation)
71   Ветка EMassRepresentationType::HighResSpawnedActor
72     Записывает в DrawColor значение FColor::Green
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EMassRepresentationType::LowResSpawnedActor
75     Записывает в DrawColor значение FColorList::DarkOliveGreen
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EMassRepresentationType::SkinnedMeshInstance
78     Записывает в DrawColor значение FColor::Purple
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EMassRepresentationType::StaticMeshInstance
81     Записывает в DrawColor значение FColor::Magenta
82     Выходит из ближайшего цикла или switch — break;
84 Возвращает DrawColor
```

<a id="sym-662315"></a>

## UE::InstancedActors::Debug::GetBatchColor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 87 · function

```
FColor UE::InstancedActors::Debug::GetBatchColor(const EMassRepresentationType Representation)
```

AST · строки 87–107

```
90 Объявляет — FColor DrawColor = FColor::Red;
91 Выбор ветви — switch (Representation)
93   Ветка EMassRepresentationType::HighResSpawnedActor
94     Записывает в DrawColor значение FColorList::Yellow
95     Выходит из ближайшего цикла или switch — break;
96   Ветка EMassRepresentationType::LowResSpawnedActor
97     Записывает в DrawColor значение FColorList::Orange
98     Выходит из ближайшего цикла или switch — break;
99   Ветка EMassRepresentationType::SkinnedMeshInstance
100     Записывает в DrawColor значение FColorList::CadetBlue
101     Выходит из ближайшего цикла или switch — break;
102   Ветка EMassRepresentationType::StaticMeshInstance
103     Записывает в DrawColor значение FColorList::NeonPink
104     Выходит из ближайшего цикла или switch — break;
106 Возвращает DrawColor
```

<a id="sym-662316"></a>

## UE::InstancedActors::Debug::__anon7619e6580202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 117 · function

```
UE::InstancedActors::Debug::__anon7619e6580202(const TArray<FString>& InParams, UWorld* InWorld)
```

Лямбда AST · строки 117–160

```
116 Захват лямбды — []
118 Если (!InWorld)
120   Завершает вызов без значения
123 Если (UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(InWorld))
125   Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
127   Объявляет — FMassEntityQuery DetailedLODEntityQuery(EntityManager.AsShared());
128   Вызывает DetailedLODEntityQuery.AddRequirement<FInstancedActorsFragment>(EMassFragmentAccess::None)
129   Вызывает DetailedLODEntityQuery.AddRequirement<FMassActorFragment>(EMassFragmentAccess::ReadOnly)
130   Вызывает DetailedLODEntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
131   Вызывает DetailedLODEntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadOnly)
133   Объявляет — FMassExecutionContext Context = EntityManager.CreateExecutionContext(0);
134   Вызывает DetailedLODEntityQuery.ForEachEntityChunk(Context, [World = InWorld](FMassExecutionContext& Context) { const TConstArrayView<FMassActorFragment> ActorFragmentsList = Context.GetFragmentView<FMassActorFragment>(); const TArrayView<FMassRepresentationFragment> RepresentationsList = Context.GetMutableFragmentView<FMassRepresentationFragment>(); const UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; if (ensure(RepresentationSubsystem)) { for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (ActorFragmentsList[EntityIt].IsValid()) { continue; } FMassRepresentationFragment& Representation = RepresentationsList[EntityIt]; if (Representation.ActorSpawnRequestHandle.IsValid() && ensure(RepresentationSubsystem->GetActorSpawnerSubsystem())) { RepresentationSubsystem->GetActorSpawnerSubsystem()->RemoveActorSpawnRequest(Representation.ActorSpawnRequestHandle); } } } })
```

<a id="sym-662317"></a>

## UE::InstancedActors::Debug::__anon7619e6580202::__anon7619e6580302

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 135 · function

```
UE::InstancedActors::Debug::__anon7619e6580202::__anon7619e6580302(FMassExecutionContext& Context)
```

Лямбда AST · строки 135–158

```
134 Захват лямбды — [World = InWorld]
136 Объявляет — const TConstArrayView<FMassActorFragment> ActorFragmentsList = Context.GetFragmentView<FMassActorFragment>();
137 Объявляет — const TArrayView<FMassRepresentationFragment> RepresentationsList = Context.GetMutableFragmentView<FMassRepresentationFragment>();
138 Объявляет — const UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
140 Если (ensure(RepresentationSubsystem))
142   Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
144     Если (ActorFragmentsList[EntityIt].IsValid())
146       Переходит к следующей итерации — continue;
149     Объявляет — FMassRepresentationFragment& Representation = RepresentationsList[EntityIt];
151     Если (Representation.ActorSpawnRequestHandle.IsValid() && ensure(RepresentationSubsystem->GetActorSpawnerSubsystem()))
154       Вызывает RepresentationSubsystem->GetActorSpawnerSubsystem()->RemoveActorSpawnRequest(Representation.ActorSpawnRequestHandle)
```

<a id="sym-662318"></a>

## UInstancedActorsDebugProcessor::UInstancedActorsDebugProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 167 · function

```
UInstancedActorsDebugProcessor::UInstancedActorsDebugProcessor()
```

AST · строки 167–178

```
168 Инициализирует — : DetailedLODEntityQuery(*this) , DebugAllEntityQuery(*this)
171 Записывает в bAutoRegisterWithProcessingPhases значение true
174 Записывает в ProcessingPhase значение EMassProcessingPhase::StartPhysics
175 Записывает в ExecutionFlags значение (int32)(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
177 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-662319"></a>

## UInstancedActorsDebugProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 180 · function

```
void UInstancedActorsDebugProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 180–195

```
182 Вызывает DebugAllEntityQuery.AddRequirement<FInstancedActorsFragment>(EMassFragmentAccess::None)
183 Вызывает DebugAllEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
184 Вызывает DebugAllEntityQuery.AddRequirement<FMassActorFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
185 Вызывает DebugAllEntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
186 Вызывает DebugAllEntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
187 Вызывает DebugAllEntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadOnly)
189 Записывает в DetailedLODEntityQuery значение DebugAllEntityQuery
190 Вызывает DetailedLODEntityQuery.AddTagRequirement<FMassDistanceLODProcessorTag>(EMassFragmentPresence::All)
191 Вызывает DetailedLODEntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadOnly)
193 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassDebuggerSubsystem>(EMassFragmentAccess::ReadOnly)
194 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-662320"></a>

## UInstancedActorsDebugProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 197 · function

```
void UInstancedActorsDebugProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 197–307

```
199 Объявляет — constexpr double BoxSize = 30.;
201 Если (UE::InstancedActors::Debug::ShouldDebugDraw() == false)
203   Завершает вызов без значения
206 Объявляет — UWorld* World = GetWorld();
207 Если (World == nullptr)
209   Завершает вызов без значения
212 Объявляет — const UMassDebuggerSubsystem* Debugger = Context.GetSubsystem<UMassDebuggerSubsystem>();
213 Если (Debugger == nullptr)
215   Завершает вызов без значения
218 Объявляет — const UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
220 Объявляет — TArray<FViewerInfo> Viewers = LODSubsystem.GetViewers();
223 Цикл — for (int32 ViewerIndex = Viewers.Num() - 1; ViewerIndex >= 0; --ViewerIndex)
225   Если (Viewers[ViewerIndex].StreamingSourceName.IsNone() == false)
227     Вызывает Viewers.RemoveAtSwap(ViewerIndex, EAllowShrinking::No)
231 Объявляет — const FVector ReferenceLocation = Viewers.Num() ? Viewers[0].Location : FVector(0);
233 Объявляет — auto ExecFunction = [this, Debugger, World = World, ReferenceLocation](FMassExecutionContext& Context) { const TConstArrayView<FTransformFragment> TransformsList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassActorFragment> ActorFragmentsList = Context.GetFragmentView<FMassActorFragment>(); const TConstArrayView<FMassRepresentationFragment> RepresentationsList = Context.GetFragmentView<FMassRepresentationFragment>(); const UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; const bool bFullyRepresented = !ActorFragmentsList.IsEmpty() && !RepresentationsList.IsEmpty() && RepresentationSubsystem; const bool bDetailedLOD = (UE::InstancedActors::Debug::bDebugDrawAllEntities == false) || Context.DoesArchetypeHaveTag<FMassDistanceLODProcessorTag>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); const FTransformFragment& Transform = TransformsList[EntityIt]; const FMassRepresentationFragment& Representation = RepresentationsList[EntityIt]; FVector Offset(0, 0, 150); if (bFullyRepresented) { if (UE::InstancedActors::Debug::bDebugDrawMissingActors) { if (const AActor* RepresentationActor = ActorFragmentsList[EntityIt].Get()) { DrawDebugSolidBox(World, RepresentationActor->GetActorLocation() + Offset, FVector(BoxSize), IsValid(RepresentationActor) ? FColor::Green : FColor::Red); } else { Offset.Z += BoxSize * 2; FColor DrawColor = FColor::Red; if (Representation.ActorSpawnRequestHandle.IsValid() == false) { Offset.Z += BoxSize * 2; DrawColor = FColor::Magenta; } else if (ensure(RepresentationSubsystem) && ensure(RepresentationSubsystem->GetActorSpawnerSubsystem()) && RepresentationSubsystem->GetActorSpawnerSubsystem()->IsSpawnRequestHandleValid(Representation.ActorSpawnRequestHandle)) { Offset.Z += BoxSize * 4; DrawColor = FColor::Blue; } DrawDebugSolidBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize), DrawColor); } } if (UE::InstancedActors::Debug::bDebugDrawDetailedCurrentRepresentation || UE::InstancedActors::Debug::bDebugDrawAllEntities) { DrawDebugBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize * 1.5) , bDetailedLOD ? UE::InstancedActors::Debug::GetDetailedColor(Representation.CurrentRepresentation) : UE::InstancedActors::Debug::GetBatchColor(Representation.CurrentRepresentation)); } if (UE::InstancedActors::Debug::bDebugDrawPrevRepresentation && (Representation.PrevRepresentation != Representation.CurrentRepresentation)) { DrawDebugBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize * 2.) , bDetailedLOD ? UE::InstancedActors::Debug::GetDetailedColor(Representation.PrevRepresentation) : UE::InstancedActors::Debug::GetBatchColor(Representation.PrevRepresentation)); } } else { // only a Transform is available DrawDebugBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize * 1.5), UE::InstancedActors::Debug::NotRepresentedColor); } } };
299 Если (UE::InstancedActors::Debug::bDebugDrawAllEntities)
301   Вызывает DebugAllEntityQuery.ForEachEntityChunk(Context, ExecFunction)
303 Иначе
305   Вызывает DetailedLODEntityQuery.ForEachEntityChunk(Context, ExecFunction)
```

<a id="sym-662321"></a>

## UInstancedActorsDebugProcessor::Execute::__anon7619e6580402

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsDebugProcessor.cpp, строка 234 · function

```
UInstancedActorsDebugProcessor::Execute::__anon7619e6580402(FMassExecutionContext& Context)
```

Лямбда AST · строки 234–297

```
233 Захват лямбды — [this, Debugger, World = World, ReferenceLocation]
235 Объявляет — const TConstArrayView<FTransformFragment> TransformsList = Context.GetFragmentView<FTransformFragment>();
236 Объявляет — const TConstArrayView<FMassActorFragment> ActorFragmentsList = Context.GetFragmentView<FMassActorFragment>();
237 Объявляет — const TConstArrayView<FMassRepresentationFragment> RepresentationsList = Context.GetFragmentView<FMassRepresentationFragment>();
238 Объявляет — const UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
239 Объявляет — const bool bFullyRepresented = !ActorFragmentsList.IsEmpty() && !RepresentationsList.IsEmpty() && RepresentationSubsystem;
240 Объявляет — const bool bDetailedLOD = (UE::InstancedActors::Debug::bDebugDrawAllEntities == false) || Context.DoesArchetypeHaveTag<FMassDistanceLODProcessorTag>();
242 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
244   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
245   Объявляет — const FTransformFragment& Transform = TransformsList[EntityIt];
246   Объявляет — const FMassRepresentationFragment& Representation = RepresentationsList[EntityIt];
248   Объявляет — FVector Offset(0, 0, 150);
249   Если (bFullyRepresented)
251     Если (UE::InstancedActors::Debug::bDebugDrawMissingActors)
253       Если (const AActor* RepresentationActor = ActorFragmentsList[EntityIt].Get())
255         Вызывает DrawDebugSolidBox(World, RepresentationActor->GetActorLocation() + Offset, FVector(BoxSize), IsValid(RepresentationActor) ? FColor::Green : FColor::Red)
257       Иначе
259         Обновляет Offset.Z операцией += с BoxSize * 2
260         Объявляет — FColor DrawColor = FColor::Red;
261         Если (Representation.ActorSpawnRequestHandle.IsValid() == false)
263           Обновляет Offset.Z операцией += с BoxSize * 2
264           Записывает в DrawColor значение FColor::Magenta
266         Иначе
266           Если (ensure(RepresentationSubsystem) && ensure(RepresentationSubsystem->GetActorSpawnerSubsystem()) && RepresentationSubsystem->GetActorSpawnerSubsystem()->IsSpawnRequestHandleValid(Representation.ActorSpawnRequestHandle))
269             Обновляет Offset.Z операцией += с BoxSize * 4
270             Записывает в DrawColor значение FColor::Blue
273         Вызывает DrawDebugSolidBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize), DrawColor)
276     Если (UE::InstancedActors::Debug::bDebugDrawDetailedCurrentRepresentation || UE::InstancedActors::Debug::bDebugDrawAllEntities)
278       Вызывает DrawDebugBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize * 1.5) , bDetailedLOD ? UE::InstancedActors::Debug::GetDetailedColor(Representation.CurrentRepresentation) : UE::InstancedActors::Debug::GetBatchColor(Representation.CurrentRepresentation))
283     Если (UE::InstancedActors::Debug::bDebugDrawPrevRepresentation && (Representation.PrevRepresentation != Representation.CurrentRepresentation))
285       Вызывает DrawDebugBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize * 2.) , bDetailedLOD ? UE::InstancedActors::Debug::GetDetailedColor(Representation.PrevRepresentation) : UE::InstancedActors::Debug::GetBatchColor(Representation.PrevRepresentation))
291   Иначе
294     Вызывает DrawDebugBox(World, Transform.GetTransform().GetLocation() + Offset, FVector(BoxSize * 1.5), UE::InstancedActors::Debug::NotRepresentedColor)
```

<a id="sym-662322"></a>

## FInstancedActorsInstanceHandle::FInstancedActorsInstanceHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 10 · function

```
FInstancedActorsInstanceHandle::FInstancedActorsInstanceHandle(UInstancedActorsData & InInstancedActorData,FInstancedActorsInstanceIndex InIndex)
```

AST · строки 10–14

```
11 Инициализирует — : InstancedActorData(&InInstancedActorData) , Index(InIndex)
13 Пустое тело функции.
```

<a id="sym-662323"></a>

## FInstancedActorsInstanceIndex::GetDebugName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 16 · function

```
FString FInstancedActorsInstanceIndex::GetDebugName() const
```

AST · строки 16–19

```
18 Возвращает FString::Printf(TEXT("%d"), Index)
```

<a id="sym-662324"></a>

## FInstancedActorsInstanceHandle::IsValid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 21 · function

```
bool FInstancedActorsInstanceHandle::IsValid() const
```

AST · строки 21–24

```
23 Возвращает InstancedActorData.IsValid() && Index.IsValid()
```

<a id="sym-662325"></a>

## FInstancedActorsInstanceHandle::GetInstanceActorDataChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 26 · function

```
UInstancedActorsData & FInstancedActorsInstanceHandle::GetInstanceActorDataChecked() const
```

Границы Ctags · строки 26–31

```
28 Объявляет — UInstancedActorsData* RawInstancedActorData = InstancedActorData.Get();
29 Вызывает check(RawInstancedActorData)
30 Возвращает *InstancedActorData
```

<a id="sym-662326"></a>

## FInstancedActorsInstanceHandle::GetManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 33 · function

```
AInstancedActorsManager * FInstancedActorsInstanceHandle::GetManager() const
```

AST · строки 33–41

```
35 Если (UInstancedActorsData* RawInstancedActorData = InstancedActorData.Get())
37   Возвращает RawInstancedActorData->GetManager()
40 Возвращает nullptr
```

<a id="sym-662327"></a>

## FInstancedActorsInstanceHandle::GetManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 43 · function

```
AInstancedActorsManager & FInstancedActorsInstanceHandle::GetManagerChecked() const
```

Границы Ctags · строки 43–46

```
45 Возвращает GetInstanceActorDataChecked().GetManagerChecked()
```

<a id="sym-662328"></a>

## FInstancedActorsInstanceHandle::GetDebugName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 48 · function

```
FString FInstancedActorsInstanceHandle::GetDebugName() const
```

AST · строки 48–52

```
50 Объявляет — UInstancedActorsData* RawInstancedActorData = InstancedActorData.Get();
51 Возвращает FString::Printf(TEXT("%s : %s"), RawInstancedActorData ? *RawInstancedActorData->GetDebugName() : TEXT("null"), *Index.GetDebugName())
```

<a id="sym-662329"></a>

## GetTypeHash

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIndex.cpp, строка 54 · function

```
uint32 GetTypeHash(const FInstancedActorsInstanceHandle & Handle)
```

AST · строки 54–64

```
56 Объявляет — uint32 Hash = 0;
57 Если (UInstancedActorsData* RawInstancedActorData = Handle.InstancedActorData.Get())
59   Записывает в Hash значение GetTypeHash(RawInstancedActorData)
61 Записывает в Hash значение HashCombine(Hash, Handle.GetIndex())
63 Возвращает Hash
```

<a id="sym-662330"></a>

## UInstancedActorsInitializerProcessor::UInstancedActorsInitializerProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsInitializerProcessor.cpp, строка 18 · function

```
UInstancedActorsInitializerProcessor::UInstancedActorsInitializerProcessor()
```

AST · строки 18–22

```
19 Инициализирует — : EntityQuery(*this)
21 Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-662331"></a>

## UInstancedActorsInitializerProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsInitializerProcessor.cpp, строка 24 · function

```
void UInstancedActorsInitializerProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 24–32

```
26 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
28 Вызывает EntityQuery.AddRequirement<FMassActorInstanceFragment>(EMassFragmentAccess::ReadWrite)
29 Вызывает EntityQuery.AddRequirement<FInstancedActorsFragment>(EMassFragmentAccess::ReadWrite)
30 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
31 Вызывает EntityQuery.AddRequirement<FMassGuidFragment>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
```

<a id="sym-662332"></a>

## InitInstanceFragments

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsInitializerProcessor.cpp, строка 40 · function

```
void InitInstanceFragments(UInstancedActorsData * InstanceData,int32 & NextInstanceIndex,const FVector & ManagerLocation,const FTransform & ManagerTransform,FMassExecutionContext & Context,TArray<FMassEntityHandle> & InOutEntitiesToSignal)
```

AST · строки 40–107

```
43 Объявляет — const int32 NumEntities = Context.GetNumEntities();
44 Вызывает InOutEntitiesToSignal.Reserve(InOutEntitiesToSignal.Num() + NumEntities)
46 Объявляет — TArrayView<FMassActorInstanceFragment> MassActorInstanceFragments = Context.GetMutableFragmentView<FMassActorInstanceFragment>();
47 Объявляет — TArrayView<FInstancedActorsFragment> InstancedActorFragments = Context.GetMutableFragmentView<FInstancedActorsFragment>();
48 Объявляет — TArrayView<FTransformFragment> TransformFragments = Context.GetMutableFragmentView<FTransformFragment>();
49 Объявляет — TArrayView<FMassGuidFragment> GuidFragments = Context.GetMutableFragmentView<FMassGuidFragment>();
52 Если (!bFilterInstanceTransforms)
54   Вызывает check(NextInstanceIndex + NumEntities <= InstanceData->InstanceTransforms.Num())
55   Вызывает check(TransformFragments.GetTypeSize() == InstanceData->InstanceTransforms.GetTypeSize())
56   Вызывает FMemory::Memcpy(TransformFragments.GetData(), &InstanceData->InstanceTransforms[NextInstanceIndex], NumEntities * TransformFragments.GetTypeSize())
59 Объявляет — AInstancedActorsManager& Manager = InstanceData->GetManagerChecked();
60 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
62   Объявляет — FMassActorInstanceFragment& MassActorInstanceFragment = MassActorInstanceFragments[EntityIt];
63   Объявляет — FInstancedActorsFragment& InstancedActorFragment = InstancedActorFragments[EntityIt];
64   Объявляет — FTransformFragment& TransformFragment = TransformFragments[EntityIt];
65   Объявляет — const FMassEntityHandle EntityHandle(Context.GetEntity(EntityIt));
66   Вызывает InOutEntitiesToSignal.Add(EntityHandle)
68   Если (bFilterInstanceTransforms)
71     Цикл с условием — while (InstanceData->InstanceTransforms[NextInstanceIndex].GetScale3D().IsZero())
73       Операция — ++NextInstanceIndex
74       Вызывает check(InstanceData->InstanceTransforms.IsValidIndex(NextInstanceIndex))
78     Записывает в TransformFragment.GetMutableTransform() значение InstanceData->InstanceTransforms[NextInstanceIndex]
81   Записывает в InstancedActorFragment.InstanceIndex значение FInstancedActorsInstanceIndex(NextInstanceIndex)
82   Записывает в InstanceData->Entities[NextInstanceIndex] значение EntityHandle
84   Объявляет — const int32 InstanceDataId = Manager.GetAllInstanceData().Find(InstanceData);
85   Вызывает check(InstanceDataId != INDEX_NONE)
86   Записывает в MassActorInstanceFragment.Handle значение FActorInstanceHandle::MakeDehydratedActorHandle(Manager , FInstancedActorsInstanceIndex::BuildCompositeIndex(InstanceDataId, NextInstanceIndex))
90   Если (GuidFragments.Num())
92     Записывает в GuidFragments[EntityIt].Guid.D значение NextInstanceIndex
96   Если (bApplyManagerTranslationOnly)
98     Вызывает TransformFragment.GetMutableTransform().AddToTranslation(ManagerLocation)
100   Иначе
102     Обновляет TransformFragment.GetMutableTransform() операцией *= с ManagerTransform
105   Операция — ++NextInstanceIndex
```

<a id="sym-662333"></a>

## UInstancedActorsInitializerProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsInitializerProcessor.cpp, строка 109 · function

```
void UInstancedActorsInitializerProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 109–171

```
111 Если (!ensureMsgf(Context.ValidateAuxDataType<FInstancedActorsMassSpawnData>(), TEXT("Execution context has invalid AuxData or it's not FInstancedActorsMassSpawnData. Entity transforms won't be initialized.")))
113   Завершает вызов без значения
116 Объявляет — FInstancedActorsMassSpawnData& AuxData = Context.GetMutableAuxData().GetMutable<FInstancedActorsMassSpawnData>();
117 Объявляет — UInstancedActorsData* InstanceData = AuxData.InstanceData.Get();
118 Вызывает check(InstanceData)
121 Объявляет — const AInstancedActorsManager& Manager = InstanceData->GetManagerChecked();
122 Объявляет — const FVector ManagerLocation = Manager.GetActorLocation();
123 Объявляет — const FTransform& ManagerTransform = Manager.GetActorTransform();
124 Объявляет — const bool bApplyManagerTranslationOnly = (Manager.GetActorQuat().IsIdentity() && Manager.GetActorScale().Equals(FVector::OneVector));
125 Объявляет — const bool bFilterInstanceTransforms = InstanceData->GetNumFreeInstances() > 0;
127 Объявляет — int32 NumInitializedEntities = 0;
128 Объявляет — int32 NextInstanceIndex = 0;
130 Объявляет — TArray<FMassEntityHandle> EntitiesToSignal;
132 Вызывает EntityQuery.ForEachEntityChunk(Context, [InstanceData, &NumInitializedEntities, &NextInstanceIndex, &ManagerLocation, &ManagerTransform, bApplyManagerTranslationOnly, bFilterInstanceTransforms, &EntitiesToSignal](FMassExecutionContext& Context) { if (bApplyManagerTranslationOnly) { if (bFilterInstanceTransforms) { InitInstanceFragments<true, true>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal); } else { InitInstanceFragments<true, false>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal); } } else { if (bFilterInstanceTransforms) { InitInstanceFragments<false, true>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal); } else { InitInstanceFragments<false, false>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal); } } NumInitializedEntities += Context.GetNumEntities(); })
161 Если (EntitiesToSignal.Num())
163   Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetMutableSubsystemChecked<UMassSignalSubsystem>();
164   Вызывает SignalSubsystem.SignalEntities(UE::Mass::Signals::ActorInstanceHandleChanged, EntitiesToSignal)
167 Ветка препроцессора — #if DO_CHECK
168   Вызывает checkf(NumInitializedEntities == InstanceData->NumValidInstances , TEXT("UInstancedActorsInitializerProcessor expects to initialize all spawned entities at once and to have the same number of valid transforms to assign"))
```

<a id="sym-662334"></a>

## UInstancedActorsInitializerProcessor::Execute::__anone0fcbe750102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsInitializerProcessor.cpp, строка 133 · function

```
UInstancedActorsInitializerProcessor::Execute::__anone0fcbe750102(FMassExecutionContext& Context)
```

Лямбда AST · строки 133–158

```
132 Захват лямбды — [InstanceData, &NumInitializedEntities, &NextInstanceIndex, &ManagerLocation, &ManagerTransform, bApplyManagerTranslationOnly, bFilterInstanceTransforms, &EntitiesToSignal]
134 Если (bApplyManagerTranslationOnly)
136   Если (bFilterInstanceTransforms)
138     Вызывает InitInstanceFragments<true, true>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal)
140   Иначе
142     Вызывает InitInstanceFragments<true, false>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal)
145 Иначе
147   Если (bFilterInstanceTransforms)
149     Вызывает InitInstanceFragments<false, true>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal)
151   Иначе
153     Вызывает InitInstanceFragments<false, false>(InstanceData, NextInstanceIndex, ManagerLocation, ManagerTransform, Context, EntitiesToSignal)
157 Обновляет NumInitializedEntities операцией += с Context.GetNumEntities()
```

<a id="sym-662335"></a>

## FInstancedActorsIterationContext::~FInstancedActorsIterationContext

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIteration.cpp, строка 11 · function

```
FInstancedActorsIterationContext::~FInstancedActorsIterationContext()
```

AST · строки 11–15

```
13 Вызывает ensureMsgf(InstancesToRemove.IsEmpty(), TEXT("FInstancedActorsIterationContext destructing with dangling / un-flushed InstancesToRemove. FlushDeferredActions must be called once iteration completes, to perform deferred actions."))
14 Вызывает ensureMsgf(RemoveAllInstancesIAMs.IsEmpty(), TEXT("FInstancedActorsIterationContext destructing with dangling / un-flushed RemoveAllInstancesIAMs. FlushDeferredActions must be called once iteration completes, to perform deferred actions."))
```

<a id="sym-662336"></a>

## FInstancedActorsIterationContext::RemoveInstanceDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIteration.cpp, строка 17 · function

```
void FInstancedActorsIterationContext::RemoveInstanceDeferred(const FInstancedActorsInstanceHandle & InstanceHandle)
```

AST · строки 17–23

```
19 Если (ensure(InstanceHandle.IsValid()))
21   Вызывает InstancesToRemove.FindOrAdd(InstanceHandle.GetInstanceActorData()).Add(InstanceHandle.GetInstanceIndex())
```

<a id="sym-662337"></a>

## FInstancedActorsIterationContext::RemoveAllInstancesDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIteration.cpp, строка 25 · function

```
void FInstancedActorsIterationContext::RemoveAllInstancesDeferred(UInstancedActorsData & InstanceData)
```

Передаёт управление RemoveAllInstancesIADs.Add с аргументами &InstanceData. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает RemoveAllInstancesIADs.Add(&InstanceData)
```

<a id="sym-662338"></a>

## FInstancedActorsIterationContext::RemoveAllInstancesDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIteration.cpp, строка 30 · function

```
void FInstancedActorsIterationContext::RemoveAllInstancesDeferred(AInstancedActorsManager & Manager)
```

Передаёт управление RemoveAllInstancesIAMs.Add с аргументами &Manager. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RemoveAllInstancesIAMs.Add(&Manager)
```

<a id="sym-662339"></a>

## FInstancedActorsIterationContext::FlushDeferredActions

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsIteration.cpp, строка 35 · function

```
void FInstancedActorsIterationContext::FlushDeferredActions()
```

AST · строки 35–58

```
37 Перебор — for (auto& InstancesToRemoveItem : InstancesToRemove)
39   Объявляет — TObjectPtr<UInstancedActorsData> InstanceData = InstancesToRemoveItem.Key;
40   Если (ensure(IsValid(InstanceData)))
42     Вызывает InstanceData->RuntimeRemoveInstances(MakeArrayView(InstancesToRemoveItem.Value))
45 Вызывает InstancesToRemove.Empty()
47 Перебор — for (TObjectPtr<UInstancedActorsData> InstanceData : RemoveAllInstancesIADs)
49   Вызывает InstanceData->RuntimeRemoveAllInstances()
51 Вызывает RemoveAllInstancesIADs.Empty()
53 Перебор — for (TObjectPtr<AInstancedActorsManager> Manager : RemoveAllInstancesIAMs)
55   Вызывает Manager->RuntimeRemoveAllInstances()
57 Вызывает RemoveAllInstancesIAMs.Empty()
```

<a id="sym-662340"></a>

## UE::InstancedActors::Cmds::CompactInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 106 · function

```
void UE::InstancedActors::Cmds::CompactInstances(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

AST · строки 106–115

```
108 Цикл — for (TActorIterator<AInstancedActorsManager> MangerIt(World); MangerIt; ++MangerIt)
110   Объявляет — AInstancedActorsManager* Manager = *MangerIt;
111   Вызывает check(Manager)
113   Вызывает Manager->CompactInstances(Ar)
```

<a id="sym-662341"></a>

## UE::InstancedActors::__anon0fe5d98c0111::IsValidInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 130 · function

```
bool UE::InstancedActors::__anon0fe5d98c0111::IsValidInstanceTransform(const FTransform & InstanceTransform)
```

AST · строки 130–133

```
132 Возвращает !InstanceTransform.GetScale3D().IsZero()
```

<a id="sym-662342"></a>

## UE::InstancedActors::PassesBoundsTest

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 137 · function

```
bool UE::InstancedActors::PassesBoundsTest(const FSphere & QueryBounds,EBoundsTestType BoundsTestType,const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform)
```

AST · строки 137–171

```
139 Выбор ветви — switch (BoundsTestType)
141   Ветка EBoundsTestType::Intersect
144     Если (QueryBounds.IsInside(InstanceTransform.GetLocation()))
146       Возвращает true
149     Объявляет — const FBox& InstancedActorBounds = InstanceHandle.GetInstanceActorData()->GetCachedLocalBounds();
150     Объявляет — const FSphere TransformedSphere = QueryBounds.TransformBy(InstanceTransform.Inverse());
151     Возвращает FMath::SphereAABBIntersection(TransformedSphere, InstancedActorBounds)
153   Ветка EBoundsTestType::Enclosed
156     Если (!QueryBounds.IsInside(InstanceTransform.GetLocation()))
158       Возвращает false
161     Объявляет — const FBox& InstancedActorBounds = InstanceHandle.GetInstanceActorData()->GetCachedLocalBounds();
162     Объявляет — const FSphere TransformedSphere = QueryBounds.TransformBy(InstanceTransform.Inverse());
163     Возвращает QueryBounds.IsInside(InstancedActorBounds.Min) && QueryBounds.IsInside(InstancedActorBounds.Max)
165   Ветка default
166     Вызывает ensureMsgf(false, TEXT("Unexpected BoundsTestType: %i"), (int)BoundsTestType)
167     Выходит из ближайшего цикла или switch — break;
170 Возвращает false
```

<a id="sym-662343"></a>

## UE::InstancedActors::PassesBoundsTest

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 174 · function

```
bool UE::InstancedActors::PassesBoundsTest(const FBox & QueryBounds,EBoundsTestType BoundsTestType,const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform)
```

AST · строки 174–206

```
176 Выбор ветви — switch (BoundsTestType)
178   Ветка EBoundsTestType::Intersect
181     Если (QueryBounds.IsInside(InstanceTransform.GetLocation()))
183       Возвращает true
186     Объявляет — const FBox InstancedActorBounds = InstanceHandle.GetInstanceActorData()->GetCachedLocalBounds().TransformBy(InstanceTransform);
187     Возвращает QueryBounds.Intersect(InstancedActorBounds)
189   Ветка EBoundsTestType::Enclosed
192     Если (!QueryBounds.IsInside(InstanceTransform.GetLocation()))
194       Возвращает false
197     Объявляет — const FBox InstancedActorBounds = InstanceHandle.GetInstanceActorData()->GetCachedLocalBounds().TransformBy(InstanceTransform);
198     Возвращает QueryBounds.IsInside(InstancedActorBounds)
200   Ветка default
201     Вызывает ensureMsgf(false, TEXT("Unexpected BoundsTestType: %i"), (int)BoundsTestType)
202     Выходит из ближайшего цикла или switch — break;
205 Возвращает false
```

<a id="sym-662344"></a>

## AInstancedActorsManager::AInstancedActorsManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 213 · function

```
AInstancedActorsManager::AInstancedActorsManager()
```

AST · строки 213–220

```
215 Записывает в InstancedActorsDataClass значение UInstancedActorsData::StaticClass()
216 Записывает в bReplicateUsingRegisteredSubObjectList значение true
217 Записывает в bReplicates значение true
218 Вызывает SetNetDormancy(DORM_DormantAll)
```

<a id="sym-662345"></a>

## AInstancedActorsManager::OnReplicationStartedForIris

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 222 · function

```
void AInstancedActorsManager::OnReplicationStartedForIris(const FOnReplicationStartedParams & Params)
```

AST · строки 222–236

```
224 Вызывает Super::OnReplicationStartedForIris(Params)
235 Вызывает UE::Net::FReplicationSystemUtil::SetStaticPriority(this, 1.0f)
```

<a id="sym-662346"></a>

## AInstancedActorsManager::BeginPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 238 · function

```
void AInstancedActorsManager::BeginPlay()
```

AST · строки 238–282

```
240 Объявляет — UWorld* World = GetWorld();
241 Вызывает check(World)
243 Ветка препроцессора — #if WITH_EDITORONLY_DATA
244   Если (bIsEditorOnlyActor && World && World->IsPlayInEditor())
246     Вызывает Destroy()
247     Завершает вызов без значения
251 Вызывает Super::BeginPlay()
253 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AInstancedActorsManager::BeginPlay)
255 Вызывает UE_LOGF(LogInstancedActors, Verbose, "%ls (%d instances) BeginPlay", *GetPathName(), GetNumValidInstances())
256 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
257 Если (!ensure(EntitySubsystem))
259   Вызывает UE_LOGF(LogInstancedActors, Error, "%ls BeginPlay fail due to missing UMassEntitySubsystem", *GetPathName())
260   Завершает вызов без значения
262 Записывает в MassEntityManager значение EntitySubsystem->GetMutableEntityManager().AsShared()
266 Вызывает checkf(ManagerHandle.IsValid() == false, TEXT("We don't expect IAMs to be registered before their BeginPlay."))
272 Записывает в InstanceBounds значение CalculateLocalInstanceBounds().TransformBy(GetActorTransform())
276 Объявляет — UInstancedActorsSubsystem* PreinitializedInstancedActorSubsystem = UE::InstancedActors::Utils::GetInstancedActorsSubsystem(*World);
277 Если (PreinitializedInstancedActorSubsystem)
280   Вызывает PreinitializedInstancedActorSubsystem->AddManager(*this)
```

<a id="sym-662347"></a>

## AInstancedActorsManager::OnAddedToSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 284 · function

```
void AInstancedActorsManager::OnAddedToSubsystem(UInstancedActorsSubsystem & InInstancedActorSubsystem,FInstancedActorsManagerHandle InManagerHandle)
```

AST · строки 284–329

```
286 Если (IsValid(InstancedActorSubsystem) && (InstancedActorSubsystem != &InInstancedActorSubsystem))
289   Вызывает DespawnAllEntities()
291   Вызывает RemoveAllModifierVolumes()
295   Перебор — for (TObjectPtr<UInstancedActorsData>& InstanceData : PerActorClassInstanceData)
297     Вызывает check(InstanceData)
298     Вызывает InstanceData->ExemplarActorData.Reset()
301   Вызывает InstancedActorSubsystem->RemoveManager(ManagerHandle)
302   Записывает в InstancedActorSubsystem значение nullptr
303   Вызывает ManagerHandle.Reset()
306 Вызывает checkf(!IsValid(InstancedActorSubsystem), TEXT("Manager %s has already been added to a %s"), *GetPathName(), *InstancedActorSubsystem->GetName())
307 Вызывает checkf(!ManagerHandle.IsValid(), TEXT("Manager %s has already been added to a UInstancedActorsSubsystem"), *GetPathName())
308 Вызывает check(InManagerHandle.IsValid())
310 Записывает в InstancedActorSubsystem значение &InInstancedActorSubsystem
311 Записывает в ManagerHandle значение InManagerHandle
315 Вызывает InstancedActorSubsystem->ForEachModifierVolume(InstanceBounds, [this](UInstancedActorsModifierVolumeComponent& ModifierVolume) { AddModifierVolume(ModifierVolume); return true; })
321 Если (UE::InstancedActors::CVars::bDeferSpawnEntities)
323   Вызывает InstancedActorSubsystem->RequestDeferredSpawnEntities(ManagerHandle)
325 Иначе
327   Вызывает InitializeModifyAndSpawnEntities()
```

<a id="sym-662348"></a>

## AInstancedActorsManager::OnAddedToSubsystem::__anon0fe5d98c0202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 316 · function

```
AInstancedActorsManager::OnAddedToSubsystem::__anon0fe5d98c0202(UInstancedActorsModifierVolumeComponent& ModifierVolume)
```

Лямбда AST · строки 316–319

```
315 Захват лямбды — [this]
317 Вызывает AddModifierVolume(ModifierVolume)
318 Возвращает true
```

<a id="sym-662349"></a>

## AInstancedActorsManager::InitializeModifyAndSpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 331 · function

```
void AInstancedActorsManager::InitializeModifyAndSpawnEntities()
```

AST · строки 331–383

```
333 Вызывает check(IsValid(InstancedActorSubsystem))
335 Если (InstancedActorLocationQuery.IsInitialized() == false && ensure(MassEntityManager))
337   Вызывает InstancedActorLocationQuery.Initialize(MassEntityManager.ToSharedRef())
338   Вызывает InstancedActorLocationQuery.AddRequirement<FInstancedActorsFragment>(EMassFragmentAccess::ReadOnly)
339   Вызывает InstancedActorLocationQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
343 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
344   Вызывает UE::InstancedActors::Debug::DebugDrawManager(UE::InstancedActors::Debug::CVars::DebugManagerLoading, *this)
345   Вызывает UE::InstancedActors::Debug::DebugDrawAllInstanceLocations(UE::InstancedActors::Debug::CVars::DebugInstanceLoading, ELogVerbosity::Verbose, *this, TOptional<FColor>(), /*LogOwner*/ this)
346   Вызывает UE::InstancedActors::Debug::LogInstanceCountsOnScreen(UE::InstancedActors::Debug::CVars::DebugInstanceLoading, *this)
353 Перебор — for (TObjectPtr<UInstancedActorsData>& InstanceData : PerActorClassInstanceData)
355   Вызывает check(InstanceData)
356   Вызывает InstanceData->Initialize()
360 Вызывает TryRunPendingModifiers()
363 Перебор — for (TObjectPtr<UInstancedActorsData>& InstanceData : PerActorClassInstanceData)
365   Вызывает check(InstanceData)
366   Вызывает InstanceData->SpawnEntities()
368 Записывает в bHasSpawnedEntities значение true
371 Вызывает TryRunPendingModifiers()
375 Перебор — for (TObjectPtr<UInstancedActorsData>& InstanceData : PerActorClassInstanceData)
377   Вызывает check(InstanceData)
378   Вызывает InstanceData->ApplyInstanceDeltas()
382 Вызывает OnInitializeModifyAndSpawnEntities()
```

<a id="sym-662350"></a>

## AInstancedActorsManager::EndPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 385 · function

```
void AInstancedActorsManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 385–420

```
387 Вызывает DespawnAllEntities()
389 Перебор — for (TObjectPtr<UInstancedActorsData>& InstanceData : PerActorClassInstanceData)
391   Вызывает check(InstanceData)
392   Вызывает InstanceData->Deinitialize()
396 Если (InstancedActorSubsystem)
398   Вызывает check(ManagerHandle.IsValid())
399   Вызывает InstancedActorSubsystem->RemoveManager(ManagerHandle)
400   Вызывает ManagerHandle.Reset()
401   Записывает в InstancedActorSubsystem значение nullptr
403 Вызывает check(!ManagerHandle.IsValid())
406 Перебор — for (TWeakObjectPtr<UInstancedActorsModifierVolumeComponent>& WeakModifierVolume : ModifierVolumes)
408   Если (UInstancedActorsModifierVolumeComponent* ModifierVolume = WeakModifierVolume.Get())
410     Вызывает ModifierVolume->OnRemovedFromManager(*this)
413 Вызывает ModifierVolumes.Reset()
414 Вызывает PendingModifierVolumes.Reset()
415 Вызывает PendingModifierVolumeModifiers.Reset()
417 Вызывает MassEntityManager.Reset()
419 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-662351"></a>

## AInstancedActorsManager::IsHLODRelevant

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 422 · function

```
bool AInstancedActorsManager::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 422–425

```
424 Возвращает false
```

<a id="sym-662352"></a>

## AInstancedActorsManager::PostLoad

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 427 · function

```
void AInstancedActorsManager::PostLoad()
```

AST · строки 427–432

```
429 Вызывает Super::PostLoad()
431 Вызывает SetupLoadedInstances()
```

<a id="sym-662353"></a>

## AInstancedActorsManager::SetupLoadedInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 434 · function

```
void AInstancedActorsManager::SetupLoadedInstances()
```

AST · строки 434–451

```
436 Если (bHasSetupLoadedInstances)
438   Завершает вызов без значения
441 Записывает в bHasSetupLoadedInstances значение true
445 Перебор — for (UInstancedActorsData* InstanceData : PerActorClassInstanceData)
447   Вызывает REDIRECT_OBJECT_TO_VLOG(InstanceData, this)
449   Вызывает AddReplicatedSubObject(InstanceData)
```

<a id="sym-662354"></a>

## AInstancedActorsManager::Serialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 453 · function

```
void AInstancedActorsManager::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 453–543

```
455 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AInstancedActorsManager::Serialize)
457 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
459 Вызывает UnderlyingArchive.UsingCustomVersion(FInstancedActorsCustomVersion::GUID)
462 Если (UnderlyingArchive.IsSaveGame())
464   Если (!UE::InstancedActors::CVars::bEnablePersistence)
466     Завершает вызов без значения
469   Вызывает check(HasAuthority())
471   Если (!UnderlyingArchive.IsLoading() && !UnderlyingArchive.IsSaving() && UnderlyingArchive.IsObjectReferenceCollector())
475     Завершает вызов без значения
478   Вызывает UE_CLOGF(UnderlyingArchive.IsLoading(), LogInstancedActors, Verbose, "%ls loading persistent data", *GetPathName())
479   Вызывает UE_CLOGF(!UnderlyingArchive.IsLoading(), LogInstancedActors, Verbose, "%ls saving persistent data", *GetPathName())
481   Если (UnderlyingArchive.IsLoading())
483     Вызывает FlushNetDormancy()
487   Объявляет — UWorld* World = GetWorld();
488   Вызывает check(World)
489   Объявляет — const FDateTime TimeNow = FDateTime::UtcNow();
490   Объявляет — FDateTime SerializedTime = TimeNow;
491   Операция — Record << SA_VALUE(TEXT("Time"), SerializedTime)
493   Объявляет — int64 TimeDelta = UnderlyingArchive.IsLoading() ? (TimeNow - SerializedTime).GetTotalSeconds() : 0;
494   Если (!ensure(TimeDelta >= 0))
496     Записывает в TimeDelta значение 0
500   Объявляет — int32 NumInstanceDatas = PerActorClassInstanceData.Num();
501   Объявляет — FStructuredArchiveArray InstanceDataArray = Record.EnterArray(TEXT("InstanceData"), NumInstanceDatas);
503   Цикл — for (int32 InstanceDataIndex = 0; InstanceDataIndex < NumInstanceDatas; ++InstanceDataIndex)
505     Объявляет — FStructuredArchiveRecord InstanceDataRecord = InstanceDataArray.EnterElement().EnterRecord();
507     Объявляет — UInstancedActorsData* InstanceData = nullptr;
508     Если (UnderlyingArchive.IsLoading())
511       Объявляет — uint16 InstanceDataID;
512       Операция — InstanceDataRecord << SA_VALUE(TEXT("ID"), InstanceDataID)
513       Записывает в InstanceData значение FindInstanceDataByID(InstanceDataID)
515       Если (InstanceData == nullptr)
517         Вызывает UE_LOGF(LogInstancedActors, Warning, "%ls - no IAD found with ID %u to restore persistent data. Data will be ignored and expunged on re-save", *GetPathName(), InstanceDataID)
520     Иначе
523       Вызывает check(PerActorClassInstanceData.IsValidIndex(InstanceDataIndex))
524       Записывает в InstanceData значение PerActorClassInstanceData[InstanceDataIndex]
525       Вызывает check(IsValid(InstanceData))
526       Операция — InstanceDataRecord << SA_VALUE(TEXT("ID"), InstanceData->ID)
531     Вызывает SerializeInstancePersistenceData(InstanceDataRecord, InstanceData, TimeDelta)
533     Если (UnderlyingArchive.IsError())
535       Завершает вызов без значения
539 Иначе
541   Вызывает Super::Serialize(Record)
```

<a id="sym-662355"></a>

## AInstancedActorsManager::SerializeInstancePersistenceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 545 · function

```
void AInstancedActorsManager::SerializeInstancePersistenceData(FStructuredArchive::FRecord Record,UInstancedActorsData * InstanceData,int64 TimeDelta) const
```

AST · строки 545–730

```
547 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AInstancedActorsManager::SerializeInstancePersistenceData)
549 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
550 Вызывает check(UnderlyingArchive.IsSaveGame())
554 Если (InstanceData == nullptr)
556   Вызывает check(UnderlyingArchive.IsLoading())
566 Объявляет — int32 NumDestroyedInstances = InstanceData ? InstanceData->InstanceDeltas.GetNumDestroyedInstanceDeltas() : 0;
567 Объявляет — FStructuredArchive::FArray DestroyedInstancesArray = Record.EnterArray(TEXT("DestroyedInstances"), NumDestroyedInstances);
569 Если (UnderlyingArchive.IsLoading())
571   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < NumDestroyedInstances; ++ArrayIndex)
573     Объявляет — const int32 NumInstances = InstanceData ? InstanceData->GetNumInstances() : 0;
574     Если (!ensureMsgf(InstanceData && ArrayIndex < NumInstances, TEXT("Attempting to destroy more instances (%d) than actually exist (%d). Aborting corrupted persistence archive read. Persistence data may be lost as a result."), NumDestroyedInstances, NumInstances))
578       Вызывает UnderlyingArchive.SetError()
579       Завершает вызов без значения
582     Объявляет — FInstancedActorsInstanceIndex DestroyedInstanceIndex;
583     Операция — DestroyedInstancesArray << DestroyedInstanceIndex
585     Если (!ensureMsgf(!UnderlyingArchive.GetError(), TEXT("Error reading DestroyedInstancesArray element. Aborting corrupted persistence archive read. Persistence data may be lost as a result.")))
587       Завершает вызов без значения
590     Если (InstanceData)
592       Вызывает InstanceData->InstanceDeltas.SetInstanceDestroyed(DestroyedInstanceIndex)
596 Иначе
598   Вызывает check(InstanceData)
600   Объявляет — int32 NumDestroyedInstancesWritten = 0;
601   Объявляет — const TArray<FInstancedActorsDelta>& InstanceDeltas = InstanceData->InstanceDeltas.GetInstanceDeltas();
602   Перебор — for (const FInstancedActorsDelta& Delta : InstanceDeltas)
604     Если (Delta.IsDestroyed())
606       Объявляет — FInstancedActorsInstanceIndex DestroyedInstanceIndex = Delta.GetInstanceIndex();
607       Операция — DestroyedInstancesArray << DestroyedInstanceIndex
608       Операция — ++NumDestroyedInstancesWritten
611   Вызывает ensureMsgf(NumDestroyedInstancesWritten == NumDestroyedInstances, TEXT("AInstancedActorsManager::SerializeInstancePersistenceData: Expectations are for the Number of Instances destroyed to match the number of Instances marked to be destroyed in serialization"))
619 Объявляет — TMap<uint32, UInstancedActorsComponent*, TInlineSetAllocator<2>> IACsByPersistenceID;
620 Объявляет — TMap<UInstancedActorsComponent*, uint32, TInlineSetAllocator<2>> IACPersistenceIDs;
621 Объявляет — int32 NumPersistedIACs = 0;
622 Если (InstanceData)
624   Объявляет — TSharedPtr<UE::InstancedActors::FExemplarActorData> ExemplarActorData = GetInstancedActorSubsystemChecked().GetOrCreateExemplarActor(InstanceData->ActorClass);
625   Объявляет — const AActor* const ExemplarActor = ExemplarActorData->Actor.Get();
626   Вызывает check(ExemplarActor)
627   Вызывает ExemplarActor->ForEachComponent<UInstancedActorsComponent>(/*bIncludeFromChildActors*/ false, [&](UInstancedActorsComponent* InstancedActorComponent) { // Skip IAC's that don't want / need serialization. When writing this ensures we don't waste space by writing empty entries. if (InstancedActorComponent->ShouldSerializeInstancePersistenceData(UnderlyingArchive, InstanceData, TimeDelta)) { const uint32 IACPersistenceID = InstancedActorComponent->GetInstancePersistenceDataID(); if (ensureMsgf(IACPersistenceID != 0, TEXT("UInstancedActorsComponent classes implementing ShouldSerializeInstancePersistenceData (%s) must also implement GetInstancePersistenceDataID and return a non-zero value"), *InstancedActorComponent->GetClass()->GetPathName())) { IACsByPersistenceID.Add(IACPersistenceID, InstancedActorComponent); IACPersistenceIDs.Add(InstancedActorComponent, IACPersistenceID); ++NumPersistedIACs; } } })
641 Объявляет — FStructuredArchiveArray InstancedActorComponentDataArray = Record.EnterArray(TEXT("InstancedActorComponentData"), NumPersistedIACs);
642 Если (UnderlyingArchive.IsLoading())
644   Цикл — for (int32 IACIndex = 0; IACIndex < NumPersistedIACs; ++IACIndex)
646     Объявляет — FStructuredArchiveRecord InstancedActorComponentDataRecord = InstancedActorComponentDataArray.EnterElement().EnterRecord();
649     Объявляет — uint32 IACPersistenceID = 0;
650     Объявляет — int32 IACPersistenceDataSize = -1;
651     Операция — InstancedActorComponentDataRecord << SA_VALUE(TEXT("IACPersistenceID"), IACPersistenceID)
652     Операция — InstancedActorComponentDataRecord << SA_VALUE(TEXT("IACPersistenceDataSize"), IACPersistenceDataSize)
655     Если (UInstancedActorsComponent** InstancedActorComponent = IACsByPersistenceID.Find(IACPersistenceID))
657       Вызывает check(InstanceData)
659       Объявляет — const int64 IACPersistenceDataStartOffset = UnderlyingArchive.Tell();
662       Вызывает (*InstancedActorComponent)->SerializeInstancePersistenceData(InstancedActorComponentDataRecord, InstanceData, TimeDelta)
664       Объявляет — const int64 IACPersistenceDataEndOffset = UnderlyingArchive.Tell();
665       Объявляет — const int32 IACPersistenceDataSizeRead = IntCastChecked<int32>(IACPersistenceDataEndOffset - IACPersistenceDataStartOffset);
668       Если (!ensure(IACPersistenceDataSizeRead == IACPersistenceDataSize))
670         Вызывает UnderlyingArchive.Seek(IACPersistenceDataStartOffset + IACPersistenceDataSize)
673     Иначе
675       Если (!ensureMsgf(IACPersistenceDataSize >= 0, TEXT("Expected valid positive data size in bytes >= 0. Found: %d. Aborting persistence archive read. Persistence data may be lost as a result."), IACPersistenceDataSize))
677         Вызывает UnderlyingArchive.SetError()
678         Завершает вызов без значения
682       Вызывает UE_CLOGF(!InstanceData, LogInstancedActors, Error, "No UInstancedActorComponent with PersistenceID %u found due to no IAD found to get exemplar for! Skipping this IAC data block which will be lost on resave!", IACPersistenceID)
683       Вызывает UE_CLOGF(InstanceData, LogInstancedActors, Error, "No UInstancedActorComponent with PersistenceID %u found in %ls ExemplarActor. Skipping this IAC data block which will be lost on resave!", IACPersistenceID, *InstanceData->ActorClass->GetPathName())
684       Вызывает UnderlyingArchive.Seek(UnderlyingArchive.Tell() + IACPersistenceDataSize)
687     Если (UnderlyingArchive.IsError())
689       Завершает вызов без значения
693 Иначе
695   Объявляет — int32 NumPersistedIACWritten = 0;
696   Перебор — for (const auto& IACPersistenceIDsItem : IACPersistenceIDs)
698     Объявляет — UInstancedActorsComponent* InstancedActorComponent = IACPersistenceIDsItem.Key;
699     Объявляет — uint32 IACPersistenceID = IACPersistenceIDsItem.Value;
701     Объявляет — FStructuredArchiveRecord InstancedActorComponentDataRecord = InstancedActorComponentDataArray.EnterElement().EnterRecord();
704     Операция — InstancedActorComponentDataRecord << SA_VALUE(TEXT("IACPersistenceID"), IACPersistenceID)
707     Объявляет — const int64 IACPersistenceDataSizeOffset = UnderlyingArchive.Tell();
708     Объявляет — int32 IACPersistenceDataSize = 0;
709     Операция — InstancedActorComponentDataRecord << SA_VALUE(TEXT("IACPersistenceDataSize"), IACPersistenceDataSize)
712     Объявляет — const int64 IACPersistenceDataStartOffset = UnderlyingArchive.Tell();
713     Вызывает InstancedActorComponent->SerializeInstancePersistenceData(InstancedActorComponentDataRecord, InstanceData, TimeDelta)
714     Объявляет — const int64 IACPersistenceDataEndOffset = UnderlyingArchive.Tell();
715     Записывает в IACPersistenceDataSize значение IntCastChecked<int32>(IACPersistenceDataEndOffset - IACPersistenceDataStartOffset)
716     Вызывает ensure(IACPersistenceDataSize >= 0)
719     Если (!UnderlyingArchive.IsTextFormat())
721       Вызывает UnderlyingArchive.Seek(IACPersistenceDataSizeOffset)
722       Операция — UnderlyingArchive << IACPersistenceDataSize
723       Вызывает UnderlyingArchive.Seek(IACPersistenceDataEndOffset)
726     Операция — ++NumPersistedIACWritten
728   Вызывает check(NumPersistedIACWritten == NumPersistedIACs)
```

<a id="sym-662356"></a>

## AInstancedActorsManager::SerializeInstancePersistenceData::__anon0fe5d98c0302

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 628 · function

```
AInstancedActorsManager::SerializeInstancePersistenceData::__anon0fe5d98c0302(UInstancedActorsComponent* InstancedActorComponent)
```

Лямбда AST · строки 628–639

```
627 Захват лямбды — [&]
630 Если (InstancedActorComponent->ShouldSerializeInstancePersistenceData(UnderlyingArchive, InstanceData, TimeDelta))
632   Объявляет — const uint32 IACPersistenceID = InstancedActorComponent->GetInstancePersistenceDataID();
633   Если (ensureMsgf(IACPersistenceID != 0, TEXT("UInstancedActorsComponent classes implementing ShouldSerializeInstancePersistenceData (%s) must also implement GetInstancePersistenceDataID and return a non-zero value"), *InstancedActorComponent->GetClass()->GetPathName()))
635     Вызывает IACsByPersistenceID.Add(IACPersistenceID, InstancedActorComponent)
636     Вызывает IACPersistenceIDs.Add(InstancedActorComponent, IACPersistenceID)
637     Операция — ++NumPersistedIACs
```

<a id="sym-662357"></a>

## AInstancedActorsManager::GetStreamingBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 733 · function

```
void AInstancedActorsManager::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 733–747

```
735 Объявляет — UWorld* World = GetWorld();
736 Вызывает check(World)
738 Если (World->IsPartitionedWorld())
740   Объявляет — UActorPartitionSubsystem::FCellCoord CellCoord = UActorPartitionSubsystem::FCellCoord::GetCellCoord(GetActorLocation(), GetLevel(), GetGridSize());
741   Записывает в OutRuntimeBounds значение OutEditorBounds = UActorPartitionSubsystem::FCellCoord::GetCellBounds(CellCoord, GetGridSize())
743 Иначе
745   Записывает в OutRuntimeBounds значение OutEditorBounds = FBox(FVector(-HALF_WORLD_MAX), FVector(HALF_WORLD_MAX))
```

<a id="sym-662358"></a>

## AInstancedActorsManager::GetDefaultGridSize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 749 · function

```
uint32 AInstancedActorsManager::GetDefaultGridSize(UWorld * InWorld) const
```

AST · строки 749–752

```
751 Возвращает GetDefault<UInstancedActorsProjectSettings>()->GridSize
```

<a id="sym-662359"></a>

## AInstancedActorsManager::GetGridGuid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 754 · function

```
FGuid AInstancedActorsManager::GetGridGuid() const
```

AST · строки 754–757

```
756 Возвращает ManagerGridGuid
```

<a id="sym-662360"></a>

## AInstancedActorsManager::SetGridGuid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 759 · function

```
void AInstancedActorsManager::SetGridGuid(const FGuid & InGuid)
```

Выполняет присваивание ManagerGridGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 759–762

```
761 Записывает в ManagerGridGuid значение InGuid
```

<a id="sym-662361"></a>

## AInstancedActorsManager::CreateNextInstanceActorData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 764 · function

```
UInstancedActorsData * AInstancedActorsManager::CreateNextInstanceActorData(TSubclassOf<AActor> ActorClass,const FInstancedActorsTagSet & AdditionalInstanceTags)
```

AST · строки 764–781

```
766 Вызывает check(InstancedActorsDataClass)
768 Объявляет — const FString InstanceDataNameStr = FString::Printf(TEXT("InstancedActorsData_%s"), *ActorClass->GetFName().ToString());
769 Объявляет — const FName UniqueName = MakeUniqueObjectName(this, InstancedActorsDataClass, FName(InstanceDataNameStr));
770 Объявляет — UInstancedActorsData* NewInstanceData = NewObject<UInstancedActorsData>(this, InstancedActorsDataClass, UniqueName);
772 Записывает в NewInstanceData->ID значение NextInstanceDataID++
773 Записывает в NewInstanceData->ActorClass значение ActorClass
774 Записывает в NewInstanceData->AdditionalTags значение AdditionalInstanceTags
775 Вызывает check(Algo::NoneOf(PerActorClassInstanceData, [NewInstanceData](UInstancedActorsData* InstanceData) { return InstanceData->ID == NewInstanceData->ID; }))
780 Возвращает NewInstanceData
```

<a id="sym-662362"></a>

## AInstancedActorsManager::CreateNextInstanceActorData::__anon0fe5d98c0402

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 776 · function

```
AInstancedActorsManager::CreateNextInstanceActorData::__anon0fe5d98c0402(UInstancedActorsData* InstanceData)
```

Лямбда AST · строки 776–778

```
775 Захват лямбды — [NewInstanceData]
777 Возвращает InstanceData->ID == NewInstanceData->ID
```

<a id="sym-662363"></a>

## AInstancedActorsManager::GetOrCreateActorInstanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 783 · function

```
UInstancedActorsData & AInstancedActorsManager::GetOrCreateActorInstanceData(TSubclassOf<AActor> ActorClass,const FInstancedActorsTagSet & AdditionalInstanceTags,bool bCreateEditorPreviewISMCs)
```

Границы Ctags · строки 783–836

```
785 Вызывает checkf(HasActorBegunPlay() == false, TEXT("AInstancedActorsManager doesn't yet support runtime addition of instances"))
787 Объявляет — TObjectPtr<UInstancedActorsData>* InstanceData = PerActorClassInstanceData.FindByPredicate([ActorClass, AdditionalInstanceTags](TObjectPtr<UInstancedActorsData> InstanceData) { return InstanceData->ActorClass == ActorClass && InstanceData->AdditionalTags == AdditionalInstanceTags; });
792 Если (InstanceData != nullptr)
794   Вызывает check(IsValid(*InstanceData))
795   Возвращает **InstanceData
798 Объявляет — UInstancedActorsData* NewInstanceData = CreateNextInstanceActorData(ActorClass, AdditionalInstanceTags);
799 Вызывает PerActorClassInstanceData.Add(NewInstanceData)
801 Если (bCreateEditorPreviewISMCs)
804   Объявляет — UWorld* World = GetWorld();
805   Вызывает check(World)
806   Объявляет — UInstancedActorsSubsystem* EditorInstancedActorSubsystem = UE::InstancedActors::Utils::GetInstancedActorsSubsystem(*World);
807   Вызывает check(EditorInstancedActorSubsystem)
812   Объявляет — TSharedPtr<UE::InstancedActors::FExemplarActorData> ExemplarActorData = EditorInstancedActorSubsystem->GetOrCreateExemplarActor(ActorClass);
813   Объявляет — const AActor* const ExemplarActor = ExemplarActorData->Actor.Get();
814   Вызывает check(ExemplarActor)
818   Объявляет — FInstancedActorsVisualizationDesc DefaultVisualiation = EditorInstancedActorSubsystem->CreateVisualDescriptionFromActor(*ExemplarActor);
819   Вызывает CreateISMComponents(DefaultVisualiation, NewInstanceData->SharedSettings, NewInstanceData->EditorPreviewISMComponents, /*bEditorPreviewISMCs*/ true)
825   Вызывает RegisterInstanceDatasComponents(*NewInstanceData, NewInstanceData->EditorPreviewISMComponents)
828   Вызывает NewInstanceData->OnEditorPreviewISMCsCreated()
832 Записывает в NewInstanceData->CachedLocalBounds значение CalculateBounds(ActorClass)
833 Вызывает ensure(NewInstanceData->CachedLocalBounds.IsValid)
835 Возвращает *NewInstanceData
```

<a id="sym-662364"></a>

## AInstancedActorsManager::GetOrCreateActorInstanceData::__anon0fe5d98c0502

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 788 · function

```
AInstancedActorsManager::GetOrCreateActorInstanceData::__anon0fe5d98c0502(TObjectPtr<UInstancedActorsData> InstanceData)
```

Лямбда AST · строки 788–790

```
787 Захват лямбды — [ActorClass, AdditionalInstanceTags]
789 Возвращает InstanceData->ActorClass == ActorClass && InstanceData->AdditionalTags == AdditionalInstanceTags
```

<a id="sym-662365"></a>

## AInstancedActorsManager::PreRegisterAllComponents

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 838 · function

```
void AInstancedActorsManager::PreRegisterAllComponents()
```

AST · строки 838–862

```
840 Вызывает Super::PreRegisterAllComponents()
842 Перебор — for (UInstancedActorsData* InstanceData : PerActorClassInstanceData)
845   Перебор — for (TObjectPtr<UInstancedStaticMeshComponent> ISMComponent : InstanceData->EditorPreviewISMComponents)
847     Если (ISMComponent == nullptr)
849       Вызывает ensureAlwaysMsgf(false, TEXT("UInstancedActorsData has a null EditorPreviewISMComponents element: %s"), *InstanceData->GetDebugName(/*bCompact*/ false))
850       Переходит к следующей итерации — continue;
853     Вызывает SetUpEditorPreviewISMComponent(ISMComponent)
860   Вызывает RegisterInstanceDatasComponents(*InstanceData, InstanceData->EditorPreviewISMComponents)
```

<a id="sym-662366"></a>

## AInstancedActorsManager::AddActorInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 864 · function

```
FInstancedActorsInstanceHandle AInstancedActorsManager::AddActorInstance(TSubclassOf<AActor> ActorClass,FTransform InstanceTransform,bool bWorldSpace,const FInstancedActorsTagSet & AdditionalInstanceTags)
```

AST · строки 864–868

```
866 Объявляет — UInstancedActorsData& InstanceData = GetOrCreateActorInstanceData(ActorClass, AdditionalInstanceTags);
867 Возвращает InstanceData.AddInstance(InstanceTransform, bWorldSpace)
```

<a id="sym-662367"></a>

## AInstancedActorsManager::RemoveActorInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 870 · function

```
bool AInstancedActorsManager::RemoveActorInstance(const FInstancedActorsInstanceHandle & InstanceToRemove)
```

AST · строки 870–878

```
872 Если (ensureMsgf(IsValidInstance(InstanceToRemove), TEXT("DeleteActorInstance called for invalid InstanceHandle (%s) for this manager (%s)"), *InstanceToRemove.GetDebugName(), *GetName()))
874   Возвращает InstanceToRemove.InstancedActorData->RemoveInstance(InstanceToRemove)
877 Возвращает false
```

<a id="sym-662368"></a>

## AInstancedActorsManager::FindInstanceDataByID

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 881 · function

```
UInstancedActorsData * AInstancedActorsManager::FindInstanceDataByID(uint16 InstanceDataID) const
```

AST · строки 881–907

```
884 Если (PerActorClassInstanceData.IsValidIndex(InstanceDataID))
886   Объявляет — UInstancedActorsData* InstanceData = PerActorClassInstanceData[InstanceDataID];
887   Вызывает check(IsValid(InstanceData))
889   Если (InstanceData->ID == InstanceDataID)
891     Возвращает InstanceData
896 Перебор — for (UInstancedActorsData* InstanceData : PerActorClassInstanceData)
898   Вызывает check(IsValid(InstanceData))
900   Если (InstanceData->ID == InstanceDataID)
902     Возвращает InstanceData
906 Возвращает nullptr
```

<a id="sym-662369"></a>

## AInstancedActorsManager::RuntimeRemoveAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 909 · function

```
void AInstancedActorsManager::RuntimeRemoveAllInstances()
```

AST · строки 909–915

```
911 Перебор — for (TObjectPtr<UInstancedActorsData> InstanceData : PerActorClassInstanceData)
913   Вызывает InstanceData->RuntimeRemoveAllInstances()
```

<a id="sym-662370"></a>

## AInstancedActorsManager::DespawnAllEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 917 · function

```
void AInstancedActorsManager::DespawnAllEntities()
```

AST · строки 917–928

```
919 Если (HasSpawnedEntities())
922   Перебор — for (TObjectPtr<UInstancedActorsData> InstanceData : PerActorClassInstanceData)
924     Вызывает InstanceData->DespawnEntities()
926   Записывает в bHasSpawnedEntities значение false
```

<a id="sym-662371"></a>

## AInstancedActorsManager::DespawnAllEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 930 · function

```
void AInstancedActorsManager::DespawnAllEntities(bool)
```

Передаёт управление DespawnAllEntities без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 930–933

```
932 Вызывает DespawnAllEntities()
```

<a id="sym-662372"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 935 · function

```
bool AInstancedActorsManager::ForEachInstance(FInstanceOperationFunc Operation) const
```

AST · строки 935–940

```
937 Объявляет — FScopedInstancedActorsIterationContext IterationContext;
939 Возвращает ForEachInstance(Operation, IterationContext)
```

<a id="sym-662373"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 942 · function

```
bool AInstancedActorsManager::ForEachInstance(FInstanceOperationFunc Operation,FInstancedActorsIterationContext & IterationContext,TOptional<FInstancedActorDataPredicateFunc> InstancedActorDataPredicate) const
```

AST · строки 942–1062

```
944 Объявляет — FInstancedActorsInstanceHandle InstanceHandle;
946 Объявляет — bool bContinue = true;
949 Если (HasSpawnedEntities())
951   Вызывает check(MassEntityManager.IsValid())
953   Перебор — for (TObjectPtr<UInstancedActorsData> InstanceData : PerActorClassInstanceData)
956     Вызывает check(IsValid(InstanceData))
957     Если (InstancedActorDataPredicate.IsSet())
959       Объявляет — const bool bPassedPredicate = ::Invoke(*InstancedActorDataPredicate, *InstanceData);
960       Если (!bPassedPredicate)
962         Переходит к следующей итерации — continue;
966     Записывает в InstanceHandle.InstancedActorData значение InstanceData
968     Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
969     Вызывает UE::Mass::Utils::CreateEntityCollections(*MassEntityManager, InstanceData->Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
971     Объявляет — FMassExecutionContext ExecutionContext(*MassEntityManager);
972     Вызывает InstancedActorLocationQuery.ForEachEntityChunkInCollections(EntityCollections, ExecutionContext, [&IterationContext, &InstanceHandle, &Operation, &bContinue](FMassExecutionContext& Context) { if (!bContinue) { return; } TConstArrayView<FInstancedActorsFragment> InstancedActorFragments = Context.GetFragmentView<FInstancedActorsFragment>(); TConstArrayView<FTransformFragment> TransformsFragments = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FTransformFragment& TransformFragment = TransformsFragments[EntityIt]; const FInstancedActorsFragment& InstancedActorFragment = InstancedActorFragments[EntityIt]; InstanceHandle.Index = InstancedActorFragment.InstanceIndex; // Execute operation bContinue = Operation(InstanceHandle, TransformFragment.GetTransform(), IterationContext); if (!bContinue) { return; } } })
997     Если (!bContinue)
999       Выходит из ближайшего цикла или switch — break;
1004 Иначе
1006   Объявляет — const FVector ManagerLocation = GetActorLocation();
1007   Объявляет — const FTransform& ManagerTransform = GetActorTransform();
1008   Объявляет — const bool bApplyManagerTranslationOnly = (GetActorQuat().IsIdentity() && GetActorScale().Equals(FVector::OneVector));
1010   Перебор — for (TObjectPtr<UInstancedActorsData> InstanceData : PerActorClassInstanceData)
1013     Вызывает check(IsValid(InstanceData))
1014     Если (InstancedActorDataPredicate.IsSet())
1016       Объявляет — const bool bPassedPredicate = ::Invoke(*InstancedActorDataPredicate, *InstanceData);
1017       Если (!bPassedPredicate)
1019         Переходит к следующей итерации — continue;
1023     Записывает в InstanceHandle.InstancedActorData значение InstanceData
1025     Объявляет — uint16 InstanceIndex = 0;
1026     Перебор — for (const FTransform& InstanceTransform : InstanceData->InstanceTransforms)
1028       Если (UE::InstancedActors::IsValidInstanceTransform(InstanceTransform))
1030         Записывает в InstanceHandle.Index значение FInstancedActorsInstanceIndex(InstanceIndex)
1033         Объявляет — FTransform WorldSpaceInstanceTransform = InstanceTransform;
1034         Если (bApplyManagerTranslationOnly)
1036           Вызывает WorldSpaceInstanceTransform.AddToTranslation(ManagerLocation)
1038         Иначе
1040           Обновляет WorldSpaceInstanceTransform операцией *= с ManagerTransform
1044         Записывает в bContinue значение Operation(InstanceHandle, WorldSpaceInstanceTransform, IterationContext)
1045         Если (!bContinue)
1047           Выходит из ближайшего цикла или switch — break;
1051       Операция — ++InstanceIndex
1054     Если (!bContinue)
1056       Выходит из ближайшего цикла или switch — break;
1061 Возвращает bContinue
```

<a id="sym-662374"></a>

## AInstancedActorsManager::ForEachInstance::__anon0fe5d98c0602

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 973 · function

```
AInstancedActorsManager::ForEachInstance::__anon0fe5d98c0602(FMassExecutionContext& Context)
```

Лямбда AST · строки 973–995

```
972 Захват лямбды — [&IterationContext, &InstanceHandle, &Operation, &bContinue]
974 Если (!bContinue)
976   Завершает вызов без значения
979 Объявляет — TConstArrayView<FInstancedActorsFragment> InstancedActorFragments = Context.GetFragmentView<FInstancedActorsFragment>();
980 Объявляет — TConstArrayView<FTransformFragment> TransformsFragments = Context.GetFragmentView<FTransformFragment>();
981 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
983   Объявляет — const FTransformFragment& TransformFragment = TransformsFragments[EntityIt];
985   Объявляет — const FInstancedActorsFragment& InstancedActorFragment = InstancedActorFragments[EntityIt];
986   Записывает в InstanceHandle.Index значение InstancedActorFragment.InstanceIndex
989   Записывает в bContinue значение Operation(InstanceHandle, TransformFragment.GetTransform(), IterationContext)
990   Если (!bContinue)
992     Завершает вызов без значения
```

<a id="sym-662375"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1065 · function

```
bool AInstancedActorsManager::ForEachInstance(const TBoundsType & QueryBounds,FInstanceOperationFunc Operation) const
```

AST · строки 1065–1070

```
1067 Объявляет — FScopedInstancedActorsIterationContext IterationContext;
1069 Возвращает ForEachInstance(QueryBounds, Operation, IterationContext)
```

<a id="sym-662376"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1073 · function

```
bool AInstancedActorsManager::ForEachInstance(const TBoundsType & QueryBounds,FInstanceOperationFunc Operation,FInstancedActorsIterationContext & IterationContext,TOptional<FInstancedActorDataPredicateFunc> InstancedActorDataPredicate) const
```

AST · строки 1073–1084

```
1075 Возвращает ForEachInstance([&QueryBounds, &Operation](const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext) { if (UE::InstancedActors::PassesBoundsTest(QueryBounds, UE::InstancedActors::EBoundsTestType::Intersect, InstanceHandle, InstanceTransform)) { return Operation(InstanceHandle, InstanceTransform, IterationContext); } return true; }, IterationContext, InstancedActorDataPredicate)
```

<a id="sym-662377"></a>

## AInstancedActorsManager::ForEachInstance::__anon0fe5d98c0702

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1076 · function

```
AInstancedActorsManager::ForEachInstance::__anon0fe5d98c0702(const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext)
```

Лямбда AST · строки 1076–1082

```
1075 Захват лямбды — [&QueryBounds, &Operation]
1077 Если (UE::InstancedActors::PassesBoundsTest(QueryBounds, UE::InstancedActors::EBoundsTestType::Intersect, InstanceHandle, InstanceTransform))
1079   Возвращает Operation(InstanceHandle, InstanceTransform, IterationContext)
1081 Возвращает true
```

<a id="sym-662378"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1087 · prototype

```
bool AInstancedActorsManager::ForEachInstance(const FBox & QueryBounds,AInstancedActorsManager::FInstanceOperationFunc Operation) const
```

Употребления имени в той же области · [строка 1161](symbols-0663.md#sym-662382)

Комментарий исходника

```
Instantiate FBox and FSphere implementations
```

<a id="sym-662379"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1088 · prototype

```
bool AInstancedActorsManager::ForEachInstance(const FSphere & QueryBounds,AInstancedActorsManager::FInstanceOperationFunc Operation) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1161](symbols-0663.md#sym-662382)

<a id="sym-662380"></a>

## AInstancedActorsManager::IsInstanceInsideBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1091 · function

```
UE::InstancedActors::EInsideBoundsTestResult AInstancedActorsManager::IsInstanceInsideBounds(const FBox & QueryBounds,const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform)
```

Границы Ctags · строки 1091–1107

```
1094 Если (QueryBounds.IsInside(InstanceTransform.GetLocation()))
1096   Возвращает UE::InstancedActors::EInsideBoundsTestResult::OverlapLocation
1100 Объявляет — const FBox InstancedActorBounds = InstanceHandle.InstancedActorData->CachedLocalBounds.TransformBy(InstanceTransform);
1101 Если (QueryBounds.Intersect(InstancedActorBounds))
1103   Возвращает UE::InstancedActors::EInsideBoundsTestResult::OverlapBounds
1106 Возвращает UE::InstancedActors::EInsideBoundsTestResult::NotInside
```

<a id="sym-662381"></a>

## AInstancedActorsManager::IsInstanceInsideBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1110 · function

```
UE::InstancedActors::EInsideBoundsTestResult AInstancedActorsManager::IsInstanceInsideBounds(const FSphere & QueryBounds,const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform)
```

Границы Ctags · строки 1110–1126

```
1112 Если (QueryBounds.IsInside(InstanceTransform.GetLocation()))
1114   Возвращает UE::InstancedActors::EInsideBoundsTestResult::OverlapLocation
1118 Объявляет — const FBox& InstancedActorBounds = InstanceHandle.InstancedActorData->CachedLocalBounds;
1119 Объявляет — const FSphere TransformedSphere = QueryBounds.TransformBy(InstanceTransform.Inverse());
1120 Если (FMath::SphereAABBIntersection(TransformedSphere, InstancedActorBounds))
1122   Возвращает UE::InstancedActors::EInsideBoundsTestResult::OverlapBounds
1125 Возвращает UE::InstancedActors::EInsideBoundsTestResult::NotInside
```

<a id="sym-662382"></a>

## AInstancedActorsManager::HasInstancesOfClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1128 · function

```
bool AInstancedActorsManager::HasInstancesOfClass(const FBox & InQueryBounds,TSubclassOf<AActor> ActorClass,const bool bTestActorsIfSpawned,const EInstancedActorsBulkLODMask AllowedLODs) const
```

AST с фрагментами · строки 1128–1212

```
1131 Объявляет — using UE::InstancedActors::EInsideBoundsTestResult;
1133 Вызывает ensure(ActorClass)
1134 Вызывает check(InstancedActorSubsystem)
1136 Объявляет — FScopedInstancedActorsIterationContext IterationContext;
1137 Объявляет — bool bHasInstance = false;
1139 Объявляет — auto InstancedActorDataMask = TOptional<AInstancedActorsManager::FInstancedActorDataPredicateFunc>([=](const UInstancedActorsData& InstancedActorData) { return ((int(AllowedLODs) & (1 << int(InstancedActorData.GetBulkLOD()))) != 0) && InstancedActorData.ActorClass->IsChildOf(ActorClass); });
1145 Операция — struct FQueryBounds { FBox QueryBounds; FVector Center; FVector Extent; FCollisionShape CollistionShape; FQueryBounds(const FBox& InQueryBounds) : QueryBounds(InQueryBounds) { InQueryBounds.GetCenterAndExtents(Center, Extent); CollistionShape = FCollisionShape::MakeBox(Extent); } }
1159 Объявляет — FQueryBounds CachedQueryBounds(InQueryBounds);
1161 Вызывает ForEachInstance([Manager = this, CachedQueryBounds, ActorClass, &bHasInstance, InstancedActorSubsystem=InstancedActorSubsystem, bTestActorsIfSpawned](const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext) { const EInsideBoundsTestResult OverlapResult = Manager->IsInstanceInsideBounds(CachedQueryBounds.QueryBounds, InstanceHandle, InstanceTransform); // the only case we care about, representation bounds overlap without overlapping the actual instance location if (OverlapResult == EInsideBoundsTestResult::OverlapBounds && bTestActorsIfSpawned) { // we want to check if the given entity has an actor representation, and if so then test the actor itself UInstancedActorsData& OwningInstanceData = InstanceHandle.GetInstanceActorDataChecked(); if (AActor* Actor = Manager->GetActorForInstance(OwningInstanceData, InstanceHandle.GetIndex())) { bHasInstance = false; TArray<UPrimitiveComponent*> OutComponents; Actor->GetComponents(UPrimitiveComponent::StaticClass(), OutComponents, /*bIncludeFromChildActors=*/true); for (UPrimitiveComponent* Component : OutComponents) { if (Component->OverlapComponent(CachedQueryBounds.Center, FQuat::Identity, CachedQueryBounds.CollistionShape)) { bHasInstance = true; break; } } } else { // if the bounds overlap but there's no actor we need to say it's a hit, since we cannot rule that out. bHasInstance = true; } } else { bHasInstance = (OverlapResult != EInsideBoundsTestResult::NotInside); } UE_IFVLOG ( if (bHasInstance || OverlapResult == EInsideBoundsTestResult::OverlapBounds) { const FBox InstancedActorBounds = InstanceHandle.InstancedActorData->CachedLocalBounds.TransformBy(InstanceTransform); UE_VLOG_BOX(Manager, LogInstancedActors, Log, InstancedActorBounds, bHasInstance ? FColor::Red : FColor::Green , TEXT("Instance of class %s"), *GetNameSafe(InstanceHandle.InstancedActorData->ActorClass)); } ); const bool bContinue = !bHasInstance; return bContinue; } , IterationContext, InstancedActorDataMask)
1211 Возвращает bHasInstance
```

<a id="sym-662383"></a>

## AInstancedActorsManager::HasInstancesOfClass::__anon0fe5d98c0802

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1140 · function

```
AInstancedActorsManager::HasInstancesOfClass::__anon0fe5d98c0802(const UInstancedActorsData& InstancedActorData)
```

Лямбда AST · строки 1140–1143

```
1139 Захват лямбды — [=]
1141 Возвращает ((int(AllowedLODs) & (1 << int(InstancedActorData.GetBulkLOD()))) != 0) && InstancedActorData.ActorClass->IsChildOf(ActorClass)
```

<a id="sym-662384"></a>

## AInstancedActorsManager::HasInstancesOfClass::FQueryBounds::FQueryBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1152 · function

```
AInstancedActorsManager::HasInstancesOfClass::FQueryBounds::FQueryBounds(const FBox & InQueryBounds)
```

AST · строки 1152–1157

```
1153 Инициализирует — : QueryBounds(InQueryBounds)
1155 Вызывает InQueryBounds.GetCenterAndExtents(Center, Extent)
1156 Записывает в CollistionShape значение FCollisionShape::MakeBox(Extent)
```

<a id="sym-662385"></a>

## AInstancedActorsManager::HasInstancesOfClass::__anon0fe5d98c0902

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1162 · function

```
AInstancedActorsManager::HasInstancesOfClass::__anon0fe5d98c0902(const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext)
```

Лямбда AST с фрагментами · строки 1162–1208

```
1161 Захват лямбды — [Manager = this, CachedQueryBounds, ActorClass, &bHasInstance, InstancedActorSubsystem=InstancedActorSubsystem, bTestActorsIfSpawned]
1163 Объявляет — const EInsideBoundsTestResult OverlapResult = Manager->IsInstanceInsideBounds(CachedQueryBounds.QueryBounds, InstanceHandle, InstanceTransform);
1166 Если (OverlapResult == EInsideBoundsTestResult::OverlapBounds && bTestActorsIfSpawned)
1169   Объявляет — UInstancedActorsData& OwningInstanceData = InstanceHandle.GetInstanceActorDataChecked();
1170   Если (AActor* Actor = Manager->GetActorForInstance(OwningInstanceData, InstanceHandle.GetIndex()))
1172     Записывает в bHasInstance значение false
1174     Объявляет — TArray<UPrimitiveComponent*> OutComponents;
1175     Вызывает Actor->GetComponents(UPrimitiveComponent::StaticClass(), OutComponents, /*bIncludeFromChildActors=*/true)
1176     Перебор — for (UPrimitiveComponent* Component : OutComponents)
1178       Если (Component->OverlapComponent(CachedQueryBounds.Center, FQuat::Identity, CachedQueryBounds.CollistionShape))
1180         Записывает в bHasInstance значение true
1181         Выходит из ближайшего цикла или switch — break;
1185   Иначе
1188     Записывает в bHasInstance значение true
1191 Иначе
1193   Записывает в bHasInstance значение (OverlapResult != EInsideBoundsTestResult::NotInside)
1196 Вызывает UE_IFVLOG ( if (bHasInstance || OverlapResult == EInsideBoundsTestResult::OverlapBounds) { const FBox InstancedActorBounds = InstanceHandle.InstancedActorData->CachedLocalBounds.TransformBy(InstanceTransform); UE_VLOG_BOX(Manager, LogInstancedActors, Log, InstancedActorBounds, bHasInstance ? FColor::Red : FColor::Green , TEXT("Instance of class %s"), *GetNameSafe(InstanceHandle.InstancedActorData->ActorClass)); } )
1206 Объявляет — const bool bContinue = !bHasInstance;
1207 Возвращает bContinue
```

<a id="sym-662386"></a>

## AInstancedActorsManager::AuditInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1214 · function

```
void AInstancedActorsManager::AuditInstances(FOutputDevice & Ar,bool bDebugDraw,float DebugDrawDuration) const
```

AST · строки 1214–1316

```
1216 Объявляет — UWorld* World = GetWorld();
1217 Объявляет — const bool bInGameWorld = World->IsGameWorld();
1219 Объявляет — FRandomStream RandomStream(GetUniqueID());
1221 Ветка препроцессора — #if WITH_EDITOR
1222   Вызывает Ar.Logf(TEXT("%s (%s)"), *GetActorLabel(), *GetName())
1223   Ветка препроцессора — #else
1224     Вызывает Ar.Logf(TEXT("%s"), *GetName())
1227 Вызывает Ar.Logf(TEXT("\tLevel: %s"), *GetLevel()->GetPathName())
1228 Вызывает Ar.Logf(TEXT("\tLevel Transform: %s"), *GetLevelTransform().ToString())
1229 Вызывает Ar.Logf(TEXT("\tLocation: %s"), *GetActorLocation().ToString())
1230 Вызывает Ar.Logf(TEXT("\tNum Instances: %d"), GetNumValidInstances())
1231 Ветка препроцессора — #if WITH_EDITOR
1232   Вызывает Ar.Logf(TEXT("\tRuntime grid: %s"), *GetRuntimeGrid().ToString())
1235 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
1236   Если (bDebugDraw)
1239     Объявляет — FVector BoundsCenter;
1240     Объявляет — FVector BoundsExtent;
1241     Вызывает GetActorBounds(/*bOnlyCollidingComponents*/ false, BoundsCenter, BoundsExtent)
1242     Вызывает DrawDebugBox(World, BoundsCenter, BoundsExtent, FColor::White, /*bPersistentLines*/ DebugDrawDuration == -1.0f, DebugDrawDuration)
1243     Вызывает DrawDebugPoint(World, GetActorLocation(), 100.0f, FColor::White, /*bPersistentLines*/ DebugDrawDuration == -1.0f, DebugDrawDuration)
1245     Ветка препроцессора — #if WITH_EDITOR
1247       Объявляет — FBox RuntimeBounds;
1248       Объявляет — FBox EditorBounds;
1249       Вызывает GetStreamingBounds(RuntimeBounds, EditorBounds)
1250       Вызывает DrawDebugBox(World, RuntimeBounds.GetCenter(), RuntimeBounds.GetExtent(), FColor::Orange, /*bPersistentLines*/ DebugDrawDuration == -1.0f, DebugDrawDuration)
1255 Объявляет — const FVector ManagerLocation = GetActorLocation();
1256 Объявляет — const FTransform& ManagerTransform = GetActorTransform();
1257 Объявляет — const bool bApplyManagerTranslationOnly = (GetActorQuat().IsIdentity() && GetActorScale().Equals(FVector::OneVector));
1258 Перебор — for (UInstancedActorsData* InstanceData : PerActorClassInstanceData)
1260   Вызывает Ar.Logf(TEXT("\t%s"), *InstanceData->GetDebugName(/*bCompact*/ true))
1261   Если (bInGameWorld)
1263     Объявляет — const FInstancedActorsSettings* Settings = InstanceData->GetSettingsPtr<const FInstancedActorsSettings>();
1264     Вызывает Ar.Logf(TEXT("\t\tSettings: %s"), Settings ? *Settings->DebugToString() : TEXT("?"))
1266   Вызывает Ar.Logf(InstanceData->NumValidInstances > 0 ? ELogVerbosity::Log : ELogVerbosity::Warning, TEXT("\t\tNum Instances: %u"), InstanceData->NumValidInstances)
1267   Если (InstanceData->GetNumFreeInstances() > 0)
1269     Вызывает Ar.Logf(ELogVerbosity::Warning, TEXT("\t\tNum Free Instances: %d - these incur extra runtime cost! Consider running IA.CompactInstances console command"), InstanceData->GetNumFreeInstances())
1271   Если (!InstanceData->Bounds.IsValid)
1273     Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("\t\t%s has invalid bounds (%s)"), *InstanceData->GetDebugName(/*bCompact*/ false), *InstanceData->Bounds.ToString())
1275   Иначе
1277     Вызывает Ar.Logf(TEXT("\t\tLocal Bounds: %s"), *InstanceData->Bounds.ToString())
1280   Цикл — for (uint8 VisualizationIndex = 0; VisualizationIndex < InstanceData->InstanceVisualizations.Num(); ++VisualizationIndex)
1282     Если (const FInstancedActorsVisualizationInfo* Visualization = InstanceData->GetVisualization(VisualizationIndex))
1284       Объявляет — FString VisualizationString;
1285       Вызывает FInstancedActorsVisualizationInfo::StaticStruct()->ExportText(VisualizationString, Visualization, /*Defaults*/ nullptr, /*OwnerObject*/ InstanceData, PPF_None, /*ExportRootScope*/ nullptr)
1286       Вызывает Ar.Logf(TEXT("\t\tVisualization %u: %s"), VisualizationIndex, *VisualizationString)
1290   Объявляет — const int32 NumDeltas = InstanceData->InstanceDeltas.GetInstanceDeltas().Num();
1291   Если (NumDeltas > 0)
1293     Вызывает Ar.Logf(TEXT("\t\tNum Deltas: %d (Destroyed: %u, Lifecycle Phases: %u)"), NumDeltas, InstanceData->InstanceDeltas.GetNumDestroyedInstanceDeltas(), InstanceData->InstanceDeltas.GetNumLifecyclePhaseDeltas())
1296   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
1297     Если (bDebugDraw)
1299       Объявляет — FColor InstanceTypeColor = InstanceData->ActorClass ? FColor::MakeRandomSeededColor(InstanceData->ActorClass->GetUniqueID()) : FColor::Black;
1302       Перебор — for (const FTransform& InstanceTransform : InstanceData->InstanceTransforms)
1304         Если (UE::InstancedActors::IsValidInstanceTransform(InstanceTransform))
1306           Объявляет — FVector WorldLocation = bApplyManagerTranslationOnly ? ManagerLocation + InstanceTransform.GetLocation() : ManagerTransform.TransformPosition(InstanceTransform.GetLocation());
1307           Объявляет — FVector JitteredWorldLocation = WorldLocation + RandomStream.VRand() * 20.0f;
1308           Объявляет — FColor InstanceColor = FLinearColor(RandomStream.GetFraction(), RandomStream.GetFraction(), RandomStream.GetFraction()).ToFColor(true);
1309           Вызывает DrawDebugLine(World, WorldLocation, JitteredWorldLocation, InstanceColor, /*bPersistentLines*/ DebugDrawDuration == -1.0f, DebugDrawDuration)
1310           Вызывает DrawDebugPoint(World, JitteredWorldLocation, 50.0f, InstanceTypeColor, /*bPersistentLines*/ DebugDrawDuration == -1.0f, DebugDrawDuration)
```

<a id="sym-662387"></a>

## AInstancedActorsManager::CompactInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1318 · function

```
void AInstancedActorsManager::CompactInstances(FOutputDevice & Ar)
```

AST · строки 1318–1356

```
1320 Вызывает Modify()
1322 Перебор — for (UInstancedActorsData* InstanceData : PerActorClassInstanceData)
1324   Объявляет — const int32 NumFreeInstances = InstanceData->GetNumFreeInstances();
1325   Если (NumFreeInstances > 0)
1327     Вызывает Ar.Logf(TEXT("Compacting %s by fully removing %d free indices"), *InstanceData->GetDebugName(), InstanceData->GetNumFreeInstances())
1329     Объявляет — int32 NumInstancesRemoved = 0;
1330     Цикл — for (int32 Index = 0; Index < InstanceData->InstanceTransforms.Num();)
1332       Если (!UE::InstancedActors::IsValidInstanceTransform(InstanceData->InstanceTransforms[Index]))
1334         Вызывает InstanceData->InstanceTransforms.RemoveAtSwap(Index)
1335         Операция — ++NumInstancesRemoved
1337       Иначе
1339         Операция — ++Index
1342     Вызывает check(NumInstancesRemoved == NumFreeInstances)
1344     Записывает в InstanceData->NumValidInstances значение InstanceData->InstanceTransforms.Num()
1346     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1348       Перебор — for (TObjectPtr<UInstancedStaticMeshComponent> ISMComponent : InstanceData->EditorPreviewISMComponents)
1350         Вызывает ISMComponent->ClearInstances()
1351         Вызывает ISMComponent->AddInstances(InstanceData->InstanceTransforms, false, false, false)
```

<a id="sym-662388"></a>

## AInstancedActorsManager::GetNumValidInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1358 · function

```
int32 AInstancedActorsManager::GetNumValidInstances() const
```

AST · строки 1358–1367

```
1360 Объявляет — int32 InstanceCountTotal = 0;
1361 Перебор — for (UInstancedActorsData* InstanceData : PerActorClassInstanceData)
1363   Обновляет InstanceCountTotal операцией += с InstanceData->NumValidInstances
1366 Возвращает InstanceCountTotal
```

<a id="sym-662389"></a>

## AInstancedActorsManager::HasAnyValidInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1369 · function

```
bool AInstancedActorsManager::HasAnyValidInstances() const
```

AST · строки 1369–1380

```
1371 Перебор — for (UInstancedActorsData* InstanceData : PerActorClassInstanceData)
1373   Если (InstanceData->NumValidInstances > 0)
1375     Возвращает true
1379 Возвращает false
```

<a id="sym-662390"></a>

## AInstancedActorsManager::IsValidInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1382 · function

```
bool AInstancedActorsManager::IsValidInstance(const FInstancedActorsInstanceHandle & InstanceHandle) const
```

AST · строки 1382–1385

```
1384 Возвращает InstanceHandle.IsValid() && InstanceHandle.GetManager() == this && InstanceHandle.InstancedActorData->IsValidInstance(InstanceHandle)
```

<a id="sym-662391"></a>

## AInstancedActorsManager::AddModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1387 · function

```
void AInstancedActorsManager::AddModifierVolume(UInstancedActorsModifierVolumeComponent & ModifierVolume)
```

AST · строки 1387–1408

```
1389 Вызывает check(!ModifierVolumes.Contains(&ModifierVolume))
1391 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1392   Вызывает UE_LOGF(LogInstancedActors, Verbose, "%ls @ %ls adding modifier volume %ls @ %ls", *GetPathName(), *GetActorLocation().ToString(), *ModifierVolume.GetReadableName(), *ModifierVolume.GetComponentLocation().ToString())
1395 Вызывает ModifierVolumes.Add(&ModifierVolume)
1396 Вызывает PendingModifierVolumes.Add(true)
1397 Вызывает PendingModifierVolumeModifiers.Add(TBitArray<>(true, ModifierVolume.Modifiers.Num()))
1399 Вызывает ModifierVolume.OnAddedToManager(*this)
1404 Если (HasSpawnedEntities())
1406   Вызывает TryRunPendingModifiers()
```

<a id="sym-662392"></a>

## AInstancedActorsManager::RemoveModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1410 · function

```
void AInstancedActorsManager::RemoveModifierVolume(UInstancedActorsModifierVolumeComponent & ModifierVolume)
```

AST · строки 1410–1424

```
1412 Вызывает check(ModifierVolumes.Contains(&ModifierVolume))
1414 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
1415   Вызывает UE_LOGF(LogInstancedActors, Verbose, "%ls @ %ls removing modifier volume %ls @ %ls", *GetPathName(), *GetActorLocation().ToString(), *ModifierVolume.GetReadableName(), *ModifierVolume.GetComponentLocation().ToString())
1418 Объявляет — int32 ModifierVolumeIndex = ModifierVolumes.IndexOfByKey(&ModifierVolume);
1419 Вызывает ModifierVolumes.RemoveAtSwap(ModifierVolumeIndex)
1420 Вызывает PendingModifierVolumes.RemoveAtSwap(ModifierVolumeIndex)
1421 Вызывает PendingModifierVolumeModifiers.RemoveAtSwap(ModifierVolumeIndex)
1423 Вызывает ModifierVolume.OnRemovedFromManager(*this)
```

<a id="sym-662393"></a>

## AInstancedActorsManager::RemoveAllModifierVolumes

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1426 · function

```
void AInstancedActorsManager::RemoveAllModifierVolumes()
```

AST · строки 1426–1439

```
1428 Перебор — for (TWeakObjectPtr<UInstancedActorsModifierVolumeComponent> WeakVolumeComponent : ModifierVolumes)
1430   Если (UInstancedActorsModifierVolumeComponent* VolumeComponent = WeakVolumeComponent.Get())
1432     Вызывает VolumeComponent->OnRemovedFromManager(*this)
1436 Вызывает ModifierVolumes.Reset()
1437 Вызывает PendingModifierVolumes.Reset()
1438 Вызывает PendingModifierVolumeModifiers.Reset()
```

<a id="sym-662394"></a>

## AInstancedActorsManager::TryRunPendingModifiers

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1441 · function

```
void AInstancedActorsManager::TryRunPendingModifiers()
```

AST · строки 1441–1462

```
1443 Цикл — for (TBitArray<>::FIterator PendingModifierVolumeIt(PendingModifierVolumes); PendingModifierVolumeIt; ++PendingModifierVolumeIt)
1445   Если (PendingModifierVolumeIt)
1447     Объявляет — const int32 ModifierVolumeIndex = PendingModifierVolumeIt.GetIndex();
1448     Вызывает check(ModifierVolumes.IsValidIndex(ModifierVolumeIndex))
1449     Объявляет — UInstancedActorsModifierVolumeComponent* PendingModifierVolume = ModifierVolumes[ModifierVolumeIndex].Get();
1450     Если (ensure(IsValid(PendingModifierVolume)))
1452       Вызывает check(PendingModifierVolumeModifiers.IsValidIndex(ModifierVolumeIndex))
1453       Объявляет — TBitArray<>& PendingModifiers = PendingModifierVolumeModifiers[ModifierVolumeIndex];
1455       Объявляет — const bool bRanAllPendingModifiers = PendingModifierVolume->TryRunPendingModifiers(*this, PendingModifiers);
1458       Записывает в PendingModifierVolumeIt.GetValue() значение !bRanAllPendingModifiers
```

<a id="sym-662395"></a>

## AInstancedActorsManager::CalculateBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1464 · function

```
FBox AInstancedActorsManager::CalculateBounds(TSubclassOf<AActor> ActorClass)
```

AST · строки 1464–1477

```
1466 Если (const UStaticMeshComponent* SourceStaticMeshComponent = AActor::GetActorClassDefaultComponent<UStaticMeshComponent>(ActorClass))
1468   Если (UStaticMesh* StaticMesh = SourceStaticMeshComponent->GetStaticMesh())
1470     Возвращает StaticMesh->GetBoundingBox()
1476 Возвращает FBox(FVector::ZeroVector, FVector::ZeroVector)
```

<a id="sym-662396"></a>

## AInstancedActorsManager::UpdateInstanceStats

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1479 · function

```
void AInstancedActorsManager::UpdateInstanceStats(int32 InstanceCount,EInstancedActorsBulkLOD LODMode,bool Increment)
```

AST · строки 1479–1509

```
1481 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1482   Записывает в InstanceCount значение Increment ? InstanceCount : -InstanceCount
1485   Выбор ветви — switch (LODMode)
1487     Ветка EInstancedActorsBulkLOD::Detailed
1489       Вызывает INC_DWORD_STAT_BY(STAT_DetailedInstanceCount, InstanceCount)
1490       Выходит из ближайшего цикла или switch — break;
1492     Ветка EInstancedActorsBulkLOD::Medium
1494       Вызывает INC_DWORD_STAT_BY(STAT_MediumInstanceCount, InstanceCount)
1495       Выходит из ближайшего цикла или switch — break;
1497     Ветка EInstancedActorsBulkLOD::Low
1499       Вызывает INC_DWORD_STAT_BY(STAT_LowLODInstanceCount, InstanceCount)
1500       Выходит из ближайшего цикла или switch — break;
1502     Ветка EInstancedActorsBulkLOD::Off
1504       Вызывает INC_DWORD_STAT_BY(STAT_OffInstanceCount, InstanceCount)
1505       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-662397"></a>

## AInstancedActorsManager::RequestPersistentDataSave

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1511 · function

```
void AInstancedActorsManager::RequestPersistentDataSave()
```

AST · строки 1511–1519

```
1513 Если (!UE::InstancedActors::CVars::bEnablePersistence)
1515   Завершает вызов без значения
1518 Вызывает RequestActorSave(this)
```

<a id="sym-662398"></a>

## AInstancedActorsManager::OnPersistentDataRestored

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1521 · function

```
void AInstancedActorsManager::OnPersistentDataRestored()
```

AST · строки 1521–1536

```
1523 Если (!UE::InstancedActors::CVars::bEnablePersistence)
1525   Завершает вызов без значения
1528 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AInstancedActorsManager::OnPersistentDataRestored)
1530 Перебор — for (TObjectPtr<UInstancedActorsData> InstanceData : PerActorClassInstanceData)
1532   Вызывает check(InstanceData)
1534   Вызывает InstanceData->OnPersistentDataRestored()
```

<a id="sym-662399"></a>

## AInstancedActorsManager::CalculateLocalInstanceBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1538 · function

```
FBox AInstancedActorsManager::CalculateLocalInstanceBounds() const
```

AST · строки 1538–1546

```
1540 Объявляет — FBox Bounds(ForceInit);
1541 Перебор — for (TObjectPtr<UInstancedActorsData> InstanceData : PerActorClassInstanceData)
1543   Обновляет Bounds операцией += с InstanceData->Bounds
1545 Возвращает Bounds
```

<a id="sym-662400"></a>

## AInstancedActorsManager::RegisterInstanceDatasComponents

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1548 · function

```
void AInstancedActorsManager::RegisterInstanceDatasComponents(const UInstancedActorsData & InstanceData,TConstArrayView<TObjectPtr<UInstancedStaticMeshComponent>> Components)
```

AST · строки 1548–1554

```
1550 Перебор — for (TObjectPtr<UInstancedStaticMeshComponent> Component : Components)
1552   Вызывает ISMComponentToInstanceDataMap.Add(Component, InstanceData.GetInstanceDataID())
```

<a id="sym-662401"></a>

## AInstancedActorsManager::UnregisterInstanceDatasComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1556 · function

```
void AInstancedActorsManager::UnregisterInstanceDatasComponent(UInstancedStaticMeshComponent & Component)
```

AST · строки 1556–1559

```
1558 Вызывает ensureMsgf(ISMComponentToInstanceDataMap.Remove(&Component) > 0, TEXT("Trying to unregister %s but it's cannot be found in ISMComponentToInstanceDataMap"), *Component.GetPathName())
```

<a id="sym-662402"></a>

## AInstancedActorsManager::CreateISMComponents

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1561 · function

```
void AInstancedActorsManager::CreateISMComponents(const FInstancedActorsVisualizationDesc & VisualizationDesc,FConstSharedStruct SharedSettings,TArray<TObjectPtr<UInstancedStaticMeshComponent>> & OutComponents,const bool bEditorPreviewISMCs)
```

AST · строки 1561–1651

```
1564 Объявляет — const bool bEnableInstanceCollision = (GetNetMode() == NM_Client) ? UE::InstancedActors::CVars::bInstanceCollisionsOnClient : UE::InstancedActors::CVars::bInstanceCollisionsOnServer;
1568 Объявляет — const FInstancedActorsSettings* Settings = SharedSettings.GetPtr<const FInstancedActorsSettings>();
1570 Перебор — for (const FISMComponentDescriptor& ISMCDescriptor : VisualizationDesc.ISMComponentDescriptors)
1572   Объявляет — UInstancedStaticMeshComponent* ISMComponent = NewObject<UInstancedStaticMeshComponent>(this);
1574   Вызывает checkf(ISMComponent->GetOwner() == this, TEXT("Newly created ISM component seems to be a reused one - it has a different owner,\nexpected: %s,\nactual: %s"), *GetNameSafe(ISMComponent->GetOwner()), *GetName())
1575   Вызывает checkf(ISMComponent->GetAttachParent() == nullptr, TEXT("Newly created ISM component already has a non-null attach parent: %s"), *ISMComponent->GetAttachParent()->GetName())
1577   Вызывает ISMCDescriptor.InitComponent(ISMComponent)
1580   Вызывает ISMComponent->SetMobility(EComponentMobility::Stationary)
1581   Вызывает ISMComponent->SetupAttachment(RootComponent)
1584   Записывает в ISMComponent->bDisableCollision значение !bEnableInstanceCollision
1590   Вызывает ISMComponent->SetCollisionEnabled(bEnableInstanceCollision ? ECollisionEnabled::QueryAndPhysics : ECollisionEnabled::NoCollision)
1593   Вызывает ISMComponent->SetUseConservativeBounds(true)
1595   Записывает в ISMComponent->bComputeFastLocalBounds значение true
1597   Объявляет — static FName NAME_StatsCategoryLightWeightInstance("LightWeightInstance");
1598   Вызывает ISMComponent->SetMeshDrawCommandStatsCategory(NAME_StatsCategoryLightWeightInstance)
1601   Записывает в ISMComponent->WorldPositionOffsetDisableDistance значение UE::InstancedActors::CVars::WorldPositionOffsetDisableDistance * UE::InstancedActors::CVars::WorldPositionOffsetDisableDistanceScale
1604   Вызывает ensureMsgf(Settings != nullptr || bEditorPreviewISMCs, TEXT("CreateISMComponents called for runtime component creation without FInstancedActorsSettings"))
1605   Если (Settings)
1607     Если (Settings->bOverride_bCanEverAffectNavigation)
1609       Вызывает ISMComponent->SetCanEverAffectNavigation(Settings->bCanEverAffectNavigation)
1611     Иначе
1614       Вызывает ISMComponent->SetCanEverAffectNavigation(true)
1618     Если (Settings->bOverride_bInstancesCastShadows)
1620       Вызывает ISMComponent->SetCastShadow(Settings->bInstancesCastShadows)
1623     Если (Settings->bOverride_WorldPositionOffsetDisableDistance)
1625       Записывает в ISMComponent->WorldPositionOffsetDisableDistance значение Settings->WorldPositionOffsetDisableDistance * UE::InstancedActors::CVars::WorldPositionOffsetDisableDistanceScale
1628     Если (Settings->bOverride_AffectDistanceFieldLighting)
1630       Записывает в ISMComponent->bAffectDistanceFieldLighting значение Settings->GetAffectDistanceFieldLighting()
1634   Если (UE::InstancedActors::CVars::bOverrideCastFarShadow)
1636     Записывает в ISMComponent->bCastFarShadow значение ISMComponent->bAffectDistanceFieldLighting
1640   Если (bEditorPreviewISMCs)
1642     Вызывает SetUpEditorPreviewISMComponent(ISMComponent)
1645   Вызывает ISMComponent->PrecachePSOs()
1647   Вызывает ISMComponent->RegisterComponent()
1649   Вызывает OutComponents.Add(ISMComponent)
```

<a id="sym-662403"></a>

## AInstancedActorsManager::SetUpEditorPreviewISMComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1653 · function

```
void AInstancedActorsManager::SetUpEditorPreviewISMComponent(TNotNull<UInstancedStaticMeshComponent * > ISMComponent)
```

AST · строки 1653–1662

```
1655 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1656   Вызывает ISMComponent->SetIsVisualizationComponent(false)
1658 Вызывает ISMComponent->SetCollisionEnabled(ECollisionEnabled::QueryOnly)
1659 Записывает в ISMComponent->bSelectable значение true
1660 Записывает в ISMComponent->bHasPerInstanceHitProxies значение true
1661 Записывает в ISMComponent->bIsEditorOnly значение true
```

<a id="sym-662404"></a>

## AInstancedActorsManager::ConvertCollisionIndexToInstanceIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1667 · function

```
int32 AInstancedActorsManager::ConvertCollisionIndexToInstanceIndex(int32 InIndex,const UPrimitiveComponent * RelevantComponent) const
```

AST · строки 1667–1704

```
1669 Вызывает QUICK_SCOPE_CYCLE_COUNTER(IA_ConvertCollisionIndexToInstanceIndex)
1671 Ветка препроцессора — #if WITH_EDITOR
1672   Объявляет — const UWorld* World = GetWorld();
1673   Если (World != nullptr && !World->IsGameWorld())
1677     Возвращает INDEX_NONE
1681 Если (UE::InstancedActors::CVars::bInstantHydrationViaPhysicsQueriesEnabled == false || InIndex == INDEX_NONE)
1683   Возвращает INDEX_NONE
1685 Вызывает checkf(RelevantComponent, TEXT("RelevantComponent is required to not be null for Instanced Actors"))
1687 Объявляет — const UInstancedStaticMeshComponent* AsISMComponent = Cast<UInstancedStaticMeshComponent>(RelevantComponent);
1688 Если (AsISMComponent == nullptr)
1690   Возвращает INDEX_NONE
1693 Если (const int32* InstanceDataID = ISMComponentToInstanceDataMap.Find(AsISMComponent))
1695   Вызывает check(PerActorClassInstanceData.IsValidIndex(*InstanceDataID))
1696   Вызывает check(PerActorClassInstanceData[*InstanceDataID])
1697   Объявляет — const int32 EntityIndex = PerActorClassInstanceData[*InstanceDataID]->GetEntityIndexFromCollisionIndex(*AsISMComponent, InIndex);
1698   Возвращает EntityIndex != INDEX_NONE ? FInstancedActorsInstanceIndex::BuildCompositeIndex(*InstanceDataID, EntityIndex) : INDEX_NONE
1703 Возвращает INDEX_NONE
```

<a id="sym-662405"></a>

## AInstancedActorsManager::FindActorInternal

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1706 · function

```
AActor * AInstancedActorsManager::FindActorInternal(const FActorInstanceHandle & Handle,FMassEntityView & OutEntityView,const bool bEnsureOnMissingInstanceDataOrMassEntity) const
```

AST с фрагментами · строки 1706–1779

```
1708 Ветка препроцессора — #if WITH_EDITOR
1709   Объявляет — const UWorld* World = GetWorld();
1710   Если (World != nullptr && !World->IsGameWorld() && Handle.IsValid() == false)
1714     Возвращает const_cast<AInstancedActorsManager*>(this)
1718 Если (UE::InstancedActors::CVars::bInstantHydrationViaPhysicsQueriesEnabled == false || Handle.IsValid() == false)
1720   Возвращает nullptr
1723 Если (AActor* CachedActor = Handle.GetCachedActor())
1725   Возвращает CachedActor
1728 Если (IsNetMode(NM_Client))
1732   Возвращает const_cast<AInstancedActorsManager*>(this)
1735 Объявляет — const int32 CompositeIndex = Handle.GetInstanceIndex();
1736 Объявляет — const int32 InstancedActorDataIndex = FInstancedActorsInstanceIndex::ExtractInstanceDataID(CompositeIndex);
1737 Объявляет — const FInstancedActorsInstanceIndex InternalInstanceIndex = FInstancedActorsInstanceIndex(FInstancedActorsInstanceIndex::ExtractInternalInstanceIndex(CompositeIndex));
1739 Если (PerActorClassInstanceData.IsValidIndex(InstancedActorDataIndex))
1741   Объявляет — const UInstancedActorsData* InstanceData = PerActorClassInstanceData[InstancedActorDataIndex];
1742   Вызывает check(IsValid(InstanceData))
1744   Если (InstanceData->CanHydrate())
1746     Объявляет — const FMassEntityHandle EntityHandle = InstanceData->GetEntityHandleForIndex(InternalInstanceIndex);
1751     Если (EntityHandle.IsValid())
1753       Объявляет — const FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1754       Записывает в OutEntityView значение FMassEntityView::TryMakeView(EntityManager, EntityHandle)
1755       Если (OutEntityView.IsValid())
1757         Если (FMassActorFragment* ActorFragment = OutEntityView.GetFragmentDataPtr<FMassActorFragment>())
1759           Возвращает ActorFragment->GetMutable()
1762       Ветка препроцессора — #if DO_ENSURE
1763         Операция — else { ensureMsgf(!bEnsureOnMissingInstanceDataOrMassEntity, TEXT("Unable to fetch a valid FMassEntityView for entity handle [%s]"), *EntityHandle.DebugGetDescription()); }
1771 Ветка препроцессора — #if DO_ENSURE
1772   Операция — else { ensureMsgf(!bEnsureOnMissingInstanceDataOrMassEntity, TEXT("Unable to fetch a valid UInstancedActorsData for index [%d]"), InstancedActorDataIndex); }
1778 Возвращает nullptr
```

<a id="sym-662406"></a>

## AInstancedActorsManager::GetActorForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1781 · function

```
AActor * AInstancedActorsManager::GetActorForInstance(const UInstancedActorsData & InstanceData,const int32 InstancedActorIndex) const
```

AST · строки 1781–1794

```
1783 Объявляет — const FMassEntityHandle EntityHandle = InstanceData.GetEntityHandleForIndex(InstancedActorIndex);
1785 Если (EntityHandle.IsValid())
1787   Объявляет — const FMassEntityManager& EntityManager = GetMassEntityManagerChecked();
1788   Если (FMassActorFragment* ActorFragment = EntityManager.GetFragmentDataPtr<FMassActorFragment>(EntityHandle))
1790     Возвращает ActorFragment->GetMutable()
1793 Возвращает nullptr
```

<a id="sym-662407"></a>

## AInstancedActorsManager::FindActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1796 · function

```
AActor * AInstancedActorsManager::FindActor(const FActorInstanceHandle & Handle)
```

AST · строки 1796–1800

```
1798 Объявляет — FMassEntityView EntityView;
1799 Возвращает FindActorInternal(Handle, EntityView, /*bEnsureOnMissingInstanceDataOrMassEntity=*/false)
```

<a id="sym-662408"></a>

## AInstancedActorsManager::FindOrCreateActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1802 · function

```
AActor * AInstancedActorsManager::FindOrCreateActor(const FActorInstanceHandle & Handle)
```

AST · строки 1802–1843

```
1804 Объявляет — FMassEntityView EntityView;
1805 Объявляет — AActor* Actor = FindActorInternal(Handle, EntityView, /*bEnsureOnMissingInstanceDataOrMassEntity=*/true);
1808 Если (Actor == nullptr && EntityView.IsValid())
1810   Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
1812     Объявляет — const int32 CompositeIndex = Handle.GetInstanceIndex();
1813     Объявляет — const int32 InstancedActorDataIndex = FInstancedActorsInstanceIndex::ExtractInstanceDataID(CompositeIndex);
1814     Объявляет — const FInstancedActorsInstanceIndex InternalInstanceIndex = FInstancedActorsInstanceIndex(FInstancedActorsInstanceIndex::ExtractInternalInstanceIndex(CompositeIndex));
1815     Объявляет — const UInstancedActorsData* InstanceData = PerActorClassInstanceData.IsValidIndex(InstancedActorDataIndex) ? PerActorClassInstanceData[InstancedActorDataIndex] : nullptr;
1816     Вызывает ensureMsgf(InstanceData && InstanceData->CanHydrate() , TEXT("We're about to spawn an actor while the relevant IAD %s has been configured to not hydrate its instances") , InstanceData ? *InstanceData->GetDebugName() : TEXT("NONE"))
1822   Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = EntityView.GetSharedFragmentData<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
1823   Объявляет — const FMassRepresentationParameters& RepresentationParams = EntityView.GetConstSharedFragmentData<FMassRepresentationParameters>();
1824   Объявляет — UInstancedActorsRepresentationActorManagement* RepresentationActorManagement = Cast<UInstancedActorsRepresentationActorManagement>(RepresentationParams.CachedRepresentationActorManagement);
1826   Записывает в Actor значение RepresentationActorManagement->FindOrInstantlySpawnActor(*RepresentationSubsystem, GetMassEntityManagerChecked(), EntityView)
1828   Ветка препроцессора — #if DO_ENSURE
1829     Если (Actor == nullptr)
1831       Объявляет — const int32 CompositeIndex = Handle.GetInstanceIndex();
1832       Объявляет — const int32 InstancedActorDataIndex = FInstancedActorsInstanceIndex::ExtractInstanceDataID(CompositeIndex);
1833       Объявляет — const FInstancedActorsInstanceIndex InternalInstanceIndex = FInstancedActorsInstanceIndex(FInstancedActorsInstanceIndex::ExtractInternalInstanceIndex(CompositeIndex));
1834       Объявляет — const UInstancedActorsData* InstanceData = PerActorClassInstanceData[InstancedActorDataIndex];
1835       Вызывает ensureMsgf(Actor, TEXT("Failed spawning actor for %s actor instance handle %d (Instance Index: %d)"), *InstanceData->GetDebugName(), CompositeIndex, InternalInstanceIndex.GetIndex())
1842 Возвращает Actor
```

<a id="sym-662409"></a>

## AInstancedActorsManager::GetRepresentedClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1845 · function

```
UClass * AInstancedActorsManager::GetRepresentedClass(const int32 InstanceIndex) const
```

AST · строки 1845–1863

```
1847 Если (UE::InstancedActors::CVars::bInstantHydrationViaPhysicsQueriesEnabled == false || InstanceIndex == INDEX_NONE)
1849   Возвращает nullptr
1854 Если (IsNetMode(NM_Client))
1856   Возвращает GetClass()
1859 Объявляет — const int32 InstanceDataID = FInstancedActorsInstanceIndex::ExtractInstanceDataID(InstanceIndex);
1860 Возвращает ensure(PerActorClassInstanceData.IsValidIndex(InstanceDataID)) ? PerActorClassInstanceData[InstanceDataID]->ActorClass : nullptr
```

<a id="sym-662410"></a>

## AInstancedActorsManager::GetLevelForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1865 · function

```
ULevel * AInstancedActorsManager::GetLevelForInstance(const int32 InstanceIndex) const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1865–1868

```
1867 Возвращает GetLevel()
```

<a id="sym-662411"></a>

## AInstancedActorsManager::GetTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1870 · function

```
FTransform AInstancedActorsManager::GetTransform(const FActorInstanceHandle & Handle) const
```

AST · строки 1870–1878

```
1872 Если (AActor* CachedActor = Handle.GetCachedActor())
1874   Возвращает CachedActor->GetTransform()
1877 Возвращает FTransform()
```

<a id="sym-662412"></a>

## AInstancedActorsManager::GetSMInstanceDisplayName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1884 · function

```
FText AInstancedActorsManager::GetSMInstanceDisplayName(const FSMInstanceId & InstanceId) const
```

AST · строки 1884–1908

```
1886 Ветка препроцессора — #if WITH_EDITOR
1887   Объявляет — FText TypeName = InstanceId.ISMComponent ? FText::FromString(InstanceId.ISMComponent->GetName()) : FText();
1888   Объявляет — FText OwnerDisplayName = FText::FromString(GetActorLabel());
1890   Объявляет — const FInstancedActorsInstanceHandle InstanceHandle = ActorInstanceHandleFromFSMInstanceId(InstanceId);
1891   Если (ensure(InstanceHandle.IsValid()))
1893     Объявляет — const UInstancedActorsData& InstanceData = InstanceHandle.GetInstanceActorDataChecked();
1894     Записывает в OwnerDisplayName значение FText::FromString(InstanceData.GetManagerChecked().GetActorLabel())
1896     Объявляет — FName TypeFName = InstanceData.ActorClass->GetFName();
1897     Если (InstanceData.ActorClass->ClassGeneratedBy)
1899       Записывает в TypeFName значение InstanceData.ActorClass->ClassGeneratedBy->GetFName()
1901     Записывает в TypeName значение FText::FromName(TypeFName)
1904   Возвращает FText::Format(NSLOCTEXT("InstancedActorsManager", "DisplayNameFmt", "{0}.{1}[{2}]"), OwnerDisplayName, TypeName, InstanceId.InstanceIndex)
1905   Ветка препроцессора — #else
1906     Возвращает FText()
```

<a id="sym-662413"></a>

## AInstancedActorsManager::GetSMInstanceTooltip

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1910 · function

```
FText AInstancedActorsManager::GetSMInstanceTooltip(const FSMInstanceId & InstanceId) const
```

Возвращает результат GetSMInstanceDisplayName с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1910–1914

```
1913 Возвращает GetSMInstanceDisplayName(InstanceId)
```

<a id="sym-662414"></a>

## AInstancedActorsManager::CanEditSMInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1916 · function

```
bool AInstancedActorsManager::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

AST · строки 1916–1923

```
1918 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1919   Возвращает !bLockInstanceLocation
1920   Ветка препроцессора — #else
1921     Возвращает false
```

<a id="sym-662415"></a>

## AInstancedActorsManager::CanMoveSMInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1925 · function

```
bool AInstancedActorsManager::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

AST · строки 1925–1932

```
1927 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1928   Возвращает !bLockInstanceLocation
1929   Ветка препроцессора — #else
1930     Возвращает false
```

<a id="sym-662416"></a>

## AInstancedActorsManager::GetSMInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1934 · function

```
bool AInstancedActorsManager::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 1934–1948

```
1936 Ветка препроцессора — #if WITH_EDITOR
1937   Объявляет — const FInstancedActorsInstanceHandle InstanceHandle = ActorInstanceHandleFromFSMInstanceId(InstanceId);
1938   Если (ensure(InstanceHandle.IsValid()))
1940     Объявляет — const UInstancedActorsData& InstanceData = InstanceHandle.GetInstanceActorDataChecked();
1941     Объявляет — const FTransform InstanceTransform = InstanceData.InstanceTransforms[InstanceHandle.GetIndex()];
1942     Записывает в OutInstanceTransform значение bWorldSpace ? InstanceTransform * GetActorTransform() : InstanceTransform
1943     Возвращает true
1947 Возвращает false
```

<a id="sym-662417"></a>

## AInstancedActorsManager::SetSMInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1950 · function

```
bool AInstancedActorsManager::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 1950–1984

```
1952 Ветка препроцессора — #if WITH_EDITOR
1953   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1954     Если (bLockInstanceLocation)
1956       Возвращает false
1961   Объявляет — FBox RuntimeBounds;
1962   Объявляет — FBox EditorBounds;
1963   Вызывает GetStreamingBounds(RuntimeBounds, EditorBounds)
1964   Объявляет — FTransform WorldTransform = bWorldSpace ? InstanceTransform : (InstanceTransform * GetActorTransform());
1965   Если (!RuntimeBounds.IsInside(WorldTransform.GetLocation()))
1967     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1968       Объявляет — FColor BoundsColor(255, 20, 20, 125);
1969       Вызывает DrawDebugSolidBox(GetWorld(), RuntimeBounds, BoundsColor, FTransform::Identity)
1970       Вызывает DrawDebugBox(GetWorld(), RuntimeBounds.GetCenter(), RuntimeBounds.GetExtent(), FColor::Red)
1972     Возвращает false
1975   Объявляет — const FInstancedActorsInstanceHandle InstanceHandle = ActorInstanceHandleFromFSMInstanceId(InstanceId);
1976   Если (ensure(InstanceHandle.IsValid()))
1978     Вызывает InstanceHandle.GetInstanceActorDataChecked().SetInstanceTransform(InstanceHandle, InstanceTransform, bWorldSpace)
1979     Возвращает true
1983 Возвращает false
```

<a id="sym-662418"></a>

## AInstancedActorsManager::NotifySMInstanceMovementStarted

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1986 · function

```
void AInstancedActorsManager::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

AST · строки 1986–1995

```
1988 Ветка препроцессора — #if WITH_EDITOR
1989   Если (ensure(IsValid(InstanceId.ISMComponent)))
1991     Объявляет — ISMInstanceManager* InstanceManager = InstanceId.ISMComponent;
1992     Вызывает InstanceManager->NotifySMInstanceMovementStarted(InstanceId)
```

<a id="sym-662419"></a>

## AInstancedActorsManager::NotifySMInstanceMovementOngoing

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 1997 · function

```
void AInstancedActorsManager::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

AST · строки 1997–2006

```
1999 Ветка препроцессора — #if WITH_EDITOR
2000   Если (ensure(IsValid(InstanceId.ISMComponent)))
2002     Объявляет — ISMInstanceManager* InstanceManager = InstanceId.ISMComponent;
2003     Вызывает InstanceManager->NotifySMInstanceMovementOngoing(InstanceId)
```

<a id="sym-662420"></a>

## AInstancedActorsManager::NotifySMInstanceMovementEnded

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 2008 · function

```
void AInstancedActorsManager::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

AST · строки 2008–2017

```
2010 Ветка препроцессора — #if WITH_EDITOR
2011   Если (ensure(IsValid(InstanceId.ISMComponent)))
2013     Объявляет — ISMInstanceManager* InstanceManager = InstanceId.ISMComponent;
2014     Вызывает InstanceManager->NotifySMInstanceMovementEnded(InstanceId)
```

<a id="sym-662421"></a>

## AInstancedActorsManager::NotifySMInstanceSelectionChanged

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 2019 · function

```
void AInstancedActorsManager::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

AST · строки 2019–2028

```
2021 Ветка препроцессора — #if WITH_EDITOR
2022   Если (ensure(IsValid(InstanceId.ISMComponent)))
2024     Объявляет — ISMInstanceManager* InstanceManager = InstanceId.ISMComponent;
2025     Вызывает InstanceManager->NotifySMInstanceSelectionChanged(InstanceId, bIsSelected)
```

<a id="sym-662422"></a>

## AInstancedActorsManager::DeleteSMInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 2030 · function

```
bool AInstancedActorsManager::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

AST · строки 2030–2049

```
2032 Ветка препроцессора — #if WITH_EDITOR
2033   Вызывает Modify()
2034   Перебор — for (const FSMInstanceId& InstanceId : InstanceIds)
2036     Если (ensure(IsValid(InstanceId.ISMComponent)))
2038       Вызывает InstanceId.ISMComponent->Modify()
2041     Объявляет — const FInstancedActorsInstanceHandle InstanceHandle = ActorInstanceHandleFromFSMInstanceId(InstanceId);
2042     Если (ensure(InstanceHandle.IsValid()))
2044       Вызывает RemoveActorInstance(InstanceHandle)
2048 Возвращает false
```

<a id="sym-662423"></a>

## AInstancedActorsManager::DuplicateSMInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 2051 · function

```
bool AInstancedActorsManager::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

AST · строки 2051–2070

```
2053 Объявляет — bool bDidDuplicate = false;
2054 Ветка препроцессора — #if WITH_EDITOR
2055   Вызывает Modify()
2056   Перебор — for (const FSMInstanceId& InstanceId : InstanceIds)
2058     Объявляет — const FInstancedActorsInstanceHandle InstanceHandle = ActorInstanceHandleFromFSMInstanceId(InstanceId);
2059     Если (ensure(InstanceHandle.IsValid()))
2061       Объявляет — UInstancedActorsData& InstanceData = InstanceHandle.GetInstanceActorDataChecked();
2062       Объявляет — const FTransform InstanceTransform = InstanceData.InstanceTransforms[InstanceHandle.GetIndex()];
2063       Объявляет — FInstancedActorsInstanceHandle IAMHandle = InstanceData.AddInstance(InstanceTransform, false);
2064       Вызывает OutNewInstanceIds.Add(FSMInstanceId{ InstanceId.ISMComponent, IAMHandle.GetIndex() })
2065       Записывает в bDidDuplicate значение true
2069 Возвращает bDidDuplicate
```

<a id="sym-662424"></a>

## AInstancedActorsManager::ActorInstanceHandleFromFSMInstanceId

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsManager.cpp, строка 2072 · function

```
FInstancedActorsInstanceHandle AInstancedActorsManager::ActorInstanceHandleFromFSMInstanceId(const FSMInstanceId & InstanceId) const
```

AST · строки 2072–2085

```
2074 Если (const int32* InstanceDataID = ISMComponentToInstanceDataMap.Find(InstanceId.ISMComponent))
2076   Объявляет — UInstancedActorsData* const InstanceData = FindInstanceDataByID(*InstanceDataID);
2077   Если (ensure(InstanceData != nullptr) && ensure(InstanceId.InstanceIndex != INDEX_NONE))
2079     Возвращает FInstancedActorsInstanceHandle(*InstanceData, FInstancedActorsInstanceIndex(InstanceId.InstanceIndex))
2083 Вызывает UE_LOGF(LogInstancedActors, Error, "%ls - no Instanced Actor found for %ls index %d.", *GetPathName(), *InstanceId.ISMComponent->GetName(), InstanceId.InstanceIndex)
2084 Возвращает FInstancedActorsInstanceHandle()
```

<a id="sym-662425"></a>

## AInstancedActorsModifierVolume::AInstancedActorsModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolume.cpp, строка 12 · function

```
AInstancedActorsModifierVolume::AInstancedActorsModifierVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
14 Записывает в ModifierVolumeComponent значение CreateDefaultSubobject<UInstancedActorsModifierVolumeComponent>(TEXT("ModifierVolume"))
15 Записывает в ModifierVolumeComponent->Extent значение FVector(50.0f)
16 Записывает в ModifierVolumeComponent->Radius значение 50.0f
17 Записывает в RootComponent значение ModifierVolumeComponent
```

<a id="sym-662426"></a>

## AInstancedActorsRemovalModifierVolume::AInstancedActorsRemovalModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolume.cpp, строка 23 · function

```
AInstancedActorsRemovalModifierVolume::AInstancedActorsRemovalModifierVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–27

```
24 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<URemoveInstancesModifierVolumeComponent>(TEXT("ModifierVolume")))
26 Записывает в ModifierVolumeComponent->Color значение FColor::Red
```

<a id="sym-662427"></a>

## UE::InstancedActors::Helpers::FindLevelWorldPartitionAssetPath

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 28 · function

```
FTopLevelAssetPath UE::InstancedActors::Helpers::FindLevelWorldPartitionAssetPath(const ULevel * Level)
```

AST · строки 28–40

```
30 Объявляет — FTopLevelAssetPath AssetPath;
31 Если (const UWorldPartitionRuntimeLevelStreamingCell* WorldPartitionCell = Cast<UWorldPartitionRuntimeLevelStreamingCell>(Level->GetWorldPartitionRuntimeCell()))
33   Если (const UWorldPartitionLevelStreamingDynamic* WorldPartitionLevelStreaming = Cast<UWorldPartitionLevelStreamingDynamic>(WorldPartitionCell->GetLevelStreaming()))
35     Записывает в AssetPath значение WorldPartitionLevelStreaming->GetOuterWorldPartition().GetAssetPath()
39 Возвращает AssetPath
```

<a id="sym-662428"></a>

## UInstancedActorsModifierVolumeComponent::UInstancedActorsModifierVolumeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 48 · function

```
UInstancedActorsModifierVolumeComponent::UInstancedActorsModifierVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 48–53

```
49 Инициализирует — : Super(ObjectInitializer)
51 Вызывает SetCanEverAffectNavigation(false)
52 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
```

<a id="sym-662429"></a>

## UInstancedActorsModifierVolumeComponent::BeginPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 55 · function

```
void UInstancedActorsModifierVolumeComponent::BeginPlay()
```

AST · строки 55–73

```
57 Вызывает Super::BeginPlay()
59 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UInstancedActorsModifierVolumeComponent BeginPlay")
63 Вызывает UpdateBounds()
67 Объявляет — UInstancedActorsSubsystem* PreinitializedInstancedActorSubsystem = UInstancedActorsSubsystem::Get(this);
68 Если (PreinitializedInstancedActorSubsystem)
71   Вызывает PreinitializedInstancedActorSubsystem->AddModifierVolume(*this)
```

<a id="sym-662430"></a>

## UInstancedActorsModifierVolumeComponent::OnAddedToSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 75 · function

```
void UInstancedActorsModifierVolumeComponent::OnAddedToSubsystem(UInstancedActorsSubsystem & InstancedActorSubsystem,FInstancedActorsModifierVolumeHandle InModifierVolumeHandle)
```

AST · строки 75–96

```
77 Записывает в ModifierVolumeHandle значение InModifierVolumeHandle
80 Объявляет — FBox BoundingBox = Bounds.GetBox();
82 Если (BoundingBox.IsValid && !BoundingBox.GetSize().IsNearlyZero())
84   Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
85     Вызывает UE::InstancedActors::Debug::DebugDrawModifierVolumeBounds(UE::InstancedActors::Debug::CVars::DebugModifiers, *this, FColorList::LightBlue.WithAlpha(30))
88   Вызывает InstancedActorSubsystem.ForEachManager(BoundingBox, [this](AInstancedActorsManager& Manager) { // Call AddModifierVolume which calls UInstancedActorsModifierVolumeComponent::OnAddedToManager // back on us to add Manager to ModifiedManagers Manager.AddModifierVolume(*this); return true; })
```

<a id="sym-662431"></a>

## UInstancedActorsModifierVolumeComponent::OnAddedToSubsystem::__anoneaea59ab0102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 89 · function

```
UInstancedActorsModifierVolumeComponent::OnAddedToSubsystem::__anoneaea59ab0102(AInstancedActorsManager& Manager)
```

Лямбда AST · строки 89–94

```
88 Захват лямбды — [this]
92 Вызывает Manager.AddModifierVolume(*this)
93 Возвращает true
```

<a id="sym-662432"></a>

## UInstancedActorsModifierVolumeComponent::EndPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 98 · function

```
void UInstancedActorsModifierVolumeComponent::EndPlay(EEndPlayReason::Type Reason)
```

AST · строки 98–123

```
100 Вызывает Super::EndPlay(Reason)
102 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UInstancedActorsModifierVolumeComponent EndPlay")
104 Объявляет — UInstancedActorsSubsystem* InstancedActorSubsystem = UInstancedActorsSubsystem::Get(this);
105 Если (ensure(InstancedActorSubsystem))
107   Вызывает InstancedActorSubsystem->RemoveModifierVolume(ModifierVolumeHandle)
112   Объявляет — TArray<TWeakObjectPtr<AInstancedActorsManager>> ManagersToDeregisterFrom = ModifiedManagers;
113   Перебор — for (TWeakObjectPtr<AInstancedActorsManager>& ModifiedManager : ManagersToDeregisterFrom)
115     Если (ModifiedManager.IsValid())
117       Вызывает ModifiedManager->RemoveModifierVolume(*this)
120   Вызывает check(Algo::NoneOf(ModifiedManagers, [](auto& ModifiedManager) { return ModifiedManager.Get(); }))
121   Вызывает ModifiedManagers.Reset()
```

<a id="sym-662433"></a>

## UInstancedActorsModifierVolumeComponent::EndPlay::__anoneaea59ab0202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 120 · function

```
UInstancedActorsModifierVolumeComponent::EndPlay::__anoneaea59ab0202(auto& ModifiedManager)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — []
120 Возвращает ModifiedManager.Get()
```

<a id="sym-662434"></a>

## UInstancedActorsModifierVolumeComponent::GetLifetimeReplicatedProps

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 125 · function

```
void UInstancedActorsModifierVolumeComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 125–132

```
127 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
129 Вызывает DOREPLIFETIME_CONDITION(UInstancedActorsModifierVolumeComponent, Radius, COND_InitialOnly)
130 Вызывает DOREPLIFETIME_CONDITION(UInstancedActorsModifierVolumeComponent, Extent, COND_InitialOnly)
131 Вызывает DOREPLIFETIME_CONDITION(UInstancedActorsModifierVolumeComponent, Shape, COND_InitialOnly)
```

<a id="sym-662435"></a>

## UInstancedActorsModifierVolumeComponent::OnAddedToManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 134 · function

```
void UInstancedActorsModifierVolumeComponent::OnAddedToManager(AInstancedActorsManager & Manager)
```

AST · строки 134–143

```
136 Вызывает check(!ModifiedManagers.Contains(&Manager))
138 Вызывает ModifiedManagers.Add(&Manager)
140 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
141   Вызывает UE::InstancedActors::Debug::DebugDrawModifierVolumeAddedToManager(UE::InstancedActors::Debug::CVars::DebugModifiers, Manager, *this)
```

<a id="sym-662436"></a>

## UInstancedActorsModifierVolumeComponent::OnRemovedFromManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 145 · function

```
void UInstancedActorsModifierVolumeComponent::OnRemovedFromManager(AInstancedActorsManager & Manager)
```

AST · строки 145–150

```
147 Вызывает check(ModifiedManagers.Contains(&Manager))
149 Вызывает ModifiedManagers.Remove(&Manager)
```

<a id="sym-662437"></a>

## UInstancedActorsModifierVolumeComponent::TryRunPendingModifiers

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 152 · function

```
bool UInstancedActorsModifierVolumeComponent::TryRunPendingModifiers(AInstancedActorsManager & Manager,TBitArray<> & InOutPendingModifiers)
```

AST с фрагментами · строки 152–308

```
154 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UInstancedActorsModifierVolumeComponent ModifyInstances")
156 Ветка препроцессора — #if WITH_EDITOR
158   Если (IsEditorOnlyObject(this, true))
160     Возвращает true
164 Если (!ensure(InOutPendingModifiers.Num() == Modifiers.Num()))
166   Возвращает false
169 Вызывает check(GetOwner())
170 Если (bIgnoreOwnLevelsInstances)
173   Объявляет — ULevel* ManagerLevel = Manager.GetLevel();
174   Объявляет — ULevel* OwnerLevel = GetOwner()->GetLevel();
180   Если (ManagerLevel != nullptr && OwnerLevel != nullptr)
182     Объявляет — FTopLevelAssetPath ManagerLoadedPath = UE::InstancedActors::Helpers::FindLevelWorldPartitionAssetPath(ManagerLevel);
183     Объявляет — FTopLevelAssetPath OwnerLoadedPath = UE::InstancedActors::Helpers::FindLevelWorldPartitionAssetPath(OwnerLevel);
185     Если (ManagerLoadedPath.IsValid() && OwnerLoadedPath.IsValid() && ManagerLoadedPath == OwnerLoadedPath)
187       Возвращает true
191   Если (ManagerLevel == OwnerLevel)
193     Возвращает true
197 Если (!LevelsToIgnore.IsEmpty())
199   Объявляет — UWorld* ManagerWorld = Manager.GetTypedOuter<UWorld>();
200   Если (ManagerWorld)
202     Объявляет — FString ManagerMapPath;
203     Если (const UPackage* WorldPackage = ManagerWorld->GetPackage())
205       Записывает в ManagerMapPath значение ManagerWorld->IsPlayInEditor() ? UWorld::RemovePIEPrefix(WorldPackage->GetName()) : WorldPackage->GetName()
210     Если (LevelsToIgnore.ContainsByPredicate([&](const TSoftObjectPtr<UWorld>& LevelToCheck) { return ManagerMapPath.StartsWith(LevelToCheck.GetLongPackageName()); }))
214       Возвращает true
219 Объявляет — FInstancedActorsIterationContext IterationContext;
220 Операция — ON_SCOPE_EXIT { IterationContext.FlushDeferredActions(); }
223 Объявляет — bool bEnvelopesManager = false;
224 Выбор ветви — switch (Shape)
227   Ветка EInstancedActorsVolumeShape::Box
229     Объявляет — const FBox QueryBounds = Bounds.GetBox();
230     Записывает в bEnvelopesManager значение QueryBounds.IsInside(Manager.GetInstanceBounds())
231     Выходит из ближайшего цикла или switch — break;
233   Ветка EInstancedActorsVolumeShape::Sphere
235     Объявляет — const FSphere QueryBounds = Bounds.GetSphere();
236     Записывает в bEnvelopesManager значение QueryBounds.IsInside(Manager.GetInstanceBounds().Min) && QueryBounds.IsInside(Manager.GetInstanceBounds().Max)
247     Выходит из ближайшего цикла или switch — break;
249   Ветка default
250     Вызывает checkNoEntry()
254 Объявляет — bool bRanAllPendingModifiers = true;
255 Цикл — for (TBitArray<>::FIterator PendingModifierIt(InOutPendingModifiers); PendingModifierIt; ++PendingModifierIt)
257   Если (PendingModifierIt)
259     Объявляет — const int32 ModifierIndex = PendingModifierIt.GetIndex();
260     Если (ensure(Modifiers.IsValidIndex(ModifierIndex)))
262       Объявляет — UInstancedActorsModifierBase* Modifier = Modifiers[ModifierIndex];
263       Если (ensure(IsValid(Modifier)))
266         Если (Manager.HasSpawnedEntities() || !Modifier->DoesRequireSpawnedEntities())
269           Если (bEnvelopesManager)
271             Вызывает Modifier->ModifyAllInstances(Manager, IterationContext)
274           Иначе
276             Выбор ветви — switch (Shape)
278               Ветка EInstancedActorsVolumeShape::Box
279                 Вызывает Modifier->ModifyAllInstancesInBounds(Bounds.GetBox(), Manager, IterationContext)
286                 Выходит из ближайшего цикла или switch — break;
287               Ветка EInstancedActorsVolumeShape::Sphere
288                 Вызывает Modifier->ModifyAllInstancesInBounds(Bounds.GetSphere(), Manager, IterationContext)
289                 Выходит из ближайшего цикла или switch — break;
290               Ветка default
291                 Вызывает checkNoEntry()
296           Записывает в PendingModifierIt.GetValue() значение false
298         Иначе
300           Записывает в bRanAllPendingModifiers значение false
307 Возвращает bRanAllPendingModifiers
```

<a id="sym-662438"></a>

## UInstancedActorsModifierVolumeComponent::TryRunPendingModifiers::__anoneaea59ab0302

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 210 · function

```
UInstancedActorsModifierVolumeComponent::TryRunPendingModifiers::__anoneaea59ab0302(const TSoftObjectPtr<UWorld>& LevelToCheck)
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [&]
210 Возвращает ManagerMapPath.StartsWith(LevelToCheck.GetLongPackageName())
```

<a id="sym-662439"></a>

## UInstancedActorsModifierVolumeComponent::CalcBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 310 · function

```
FBoxSphereBounds UInstancedActorsModifierVolumeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 310–325

```
312 Объявляет — FBoxSphereBounds LocalBounds;
313 Выбор ветви — switch (Shape)
315   Ветка EInstancedActorsVolumeShape::Box
316     Записывает в LocalBounds значение FBoxSphereBounds(FBox(-Extent, Extent))
317     Выходит из ближайшего цикла или switch — break;
318   Ветка EInstancedActorsVolumeShape::Sphere
319     Записывает в LocalBounds значение FBoxSphereBounds(FSphere(FVector::ZeroVector, Radius))
320     Выходит из ближайшего цикла или switch — break;
321   Ветка default
322     Вызывает checkNoEntry()
324 Возвращает LocalBounds.TransformBy(LocalToWorld)
```

<a id="sym-662440"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 327 · function

```
FPrimitiveSceneProxy * UInstancedActorsModifierVolumeComponent::CreateSceneProxy()
```

AST · строки 327–412

```
329 Операция — class FInstancedActorsModifierVolumeComponent final : public FPrimitiveSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FInstancedActorsModifierVolumeComponent(const UInstancedActorsModifierVolumeComponent* InComponent) : FPrimitiveSceneProxy(InComponent) , Shape( InComponent->Shape ) , Extent( InComponent->Extent ) , Radius( InComponent->Radius ) , Color( InComponent->Color ) , LineThickness( InComponent->LineThickness ) , bDrawOnlyIfSelected( InComponent->bDrawOnlyIfSelected ) { bWillEverBeLit = false; } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { QUICK_SCOPE_CYCLE_COUNTER( STAT_BoxSceneProxy_GetDynamicMeshElements ); const FMatrix& LocalToWorld = GetLocalToWorld(); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; const FLinearColor DrawColor = GetViewSelectionColor(Color, *View, IsSelected(), IsHovered(), false, IsIndividuallySelected() ); FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex); switch (Shape) { case EInstancedActorsVolumeShape::Box: { FBox BoxBounds = GetBounds().GetBox(); DrawWireBox(PDI, BoxBounds, DrawColor, SDPG_World, LineThickness); break; } case EInstancedActorsVolumeShape::Sphere: { FSphere SphereBounds = GetBounds().GetSphere(); DrawWireSphereAutoSides(PDI, SphereBounds.Center, DrawColor, SphereBounds.W, SDPG_World, LineThickness); break; } } } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { const bool bProxyVisible = !bDrawOnlyIfSelected || IsSelected(); const bool bShowVolumes = View->Family->EngineShowFlags.Volumes; FPrimitiveViewRelevance Result; Result.bDrawRelevance = bShowVolumes && IsShown(View) && bProxyVisible; Result.bDynamicRelevance = true; Result.bShadowRelevance = IsShadowCast(View); Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); return Result; } virtual uint32 GetMemoryFootprint( void ) const override { return( sizeof( *this ) + GetAllocatedSize() ); } uint32 GetAllocatedSize( void ) const { return( FPrimitiveSceneProxy::GetAllocatedSize() ); } private: const EInstancedActorsVolumeShape Shape; const FVector Extent; const float Radius; const FColor Color; const float LineThickness; const uint32 bDrawOnlyIfSelected:1; }
411 Возвращает new FInstancedActorsModifierVolumeComponent( this )
```

<a id="sym-662441"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetTypeHash

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 332 · function

```
SIZE_T UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetTypeHash() const
```

AST · строки 332–336

```
334 Объявляет — static size_t UniquePointer;
335 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-662442"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::FInstancedActorsModifierVolumeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 338 · function

```
UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::FInstancedActorsModifierVolumeComponent(const UInstancedActorsModifierVolumeComponent * InComponent)
```

AST · строки 338–348

```
339 Инициализирует — : FPrimitiveSceneProxy(InComponent) , Shape( InComponent->Shape ) , Extent( InComponent->Extent ) , Radius( InComponent->Radius ) , Color( InComponent->Color ) , LineThickness( InComponent->LineThickness ) , bDrawOnlyIfSelected( InComponent->bDrawOnlyIfSelected )
347 Записывает в bWillEverBeLit значение false
```

<a id="sym-662443"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetDynamicMeshElements

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 350 · function

```
void UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 350–383

```
352 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_BoxSceneProxy_GetDynamicMeshElements )
354 Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
356 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
358   Если (VisibilityMap & (1 << ViewIndex))
360     Объявляет — const FSceneView* View = Views[ViewIndex];
362     Объявляет — const FLinearColor DrawColor = GetViewSelectionColor(Color, *View, IsSelected(), IsHovered(), false, IsIndividuallySelected() );
364     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
366     Выбор ветви — switch (Shape)
368       Ветка EInstancedActorsVolumeShape::Box
370         Объявляет — FBox BoxBounds = GetBounds().GetBox();
371         Вызывает DrawWireBox(PDI, BoxBounds, DrawColor, SDPG_World, LineThickness)
372         Выходит из ближайшего цикла или switch — break;
374       Ветка EInstancedActorsVolumeShape::Sphere
376         Объявляет — FSphere SphereBounds = GetBounds().GetSphere();
377         Вызывает DrawWireSphereAutoSides(PDI, SphereBounds.Center, DrawColor, SphereBounds.W, SDPG_World, LineThickness)
378         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-662444"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetViewRelevance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 385 · function

```
FPrimitiveViewRelevance UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetViewRelevance(const FSceneView * View) const
```

AST · строки 385–397

```
387 Объявляет — const bool bProxyVisible = !bDrawOnlyIfSelected || IsSelected();
389 Объявляет — const bool bShowVolumes = View->Family->EngineShowFlags.Volumes;
391 Объявляет — FPrimitiveViewRelevance Result;
392 Записывает в Result.bDrawRelevance значение bShowVolumes && IsShown(View) && bProxyVisible
393 Записывает в Result.bDynamicRelevance значение true
394 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
395 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
396 Возвращает Result
```

<a id="sym-662445"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetMemoryFootprint

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 398 · function

```
uint32 UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetMemoryFootprint(void) const
```

AST · строки 398–398

```
398 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-662446"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetAllocatedSize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 399 · function

```
uint32 UInstancedActorsModifierVolumeComponent::CreateSceneProxy::FInstancedActorsModifierVolumeComponent::GetAllocatedSize(void) const
```

AST · строки 399–399

```
399 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() )
```

<a id="sym-662447"></a>

## URemoveInstancesModifierVolumeComponent::URemoveInstancesModifierVolumeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifierVolumeComponent.cpp, строка 417 · function

```
URemoveInstancesModifierVolumeComponent::URemoveInstancesModifierVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 417–422

```
418 Инициализирует — : Super(ObjectInitializer)
420 Объявляет — URemoveInstancedActorsModifier* RemoveInstancedActorsModifier = CreateDefaultSubobject<URemoveInstancedActorsModifier>(TEXT("RemoveInstancedActorsModifier"));
421 Вызывает Modifiers.Add(RemoveInstancedActorsModifier)
```

<a id="sym-662448"></a>

## UInstancedActorsModifierBase::ModifyAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifiers.cpp, строка 19 · function

```
void UInstancedActorsModifierBase::ModifyAllInstances(AInstancedActorsManager & Manager,FInstancedActorsIterationContext & IterationContext)
```

AST · строки 19–30

```
21 Вызывает Manager.ForEachInstance([this](const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext) { return ModifyInstance(InstanceHandle, InstanceTransform, IterationContext); }, IterationContext, /*Predicate*/InstanceTagsQuery.IsEmpty() ? TOptional<AInstancedActorsManager::FInstancedActorDataPredicateFunc>() : TOptional<AInstancedActorsManager::FInstancedActorDataPredicateFunc>([this](const UInstancedActorsData& InstancedActorData) { return InstancedActorData.GetCombinedTags().MatchesQuery(InstanceTagsQuery); }))
```

<a id="sym-662449"></a>

## UInstancedActorsModifierBase::ModifyAllInstances::__anon2c38c2730102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifiers.cpp, строка 22 · function

```
UInstancedActorsModifierBase::ModifyAllInstances::__anon2c38c2730102(const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [this]
23 Возвращает ModifyInstance(InstanceHandle, InstanceTransform, IterationContext)
```

<a id="sym-662450"></a>

## UInstancedActorsModifierBase::ModifyAllInstances::__anon2c38c2730202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifiers.cpp, строка 27 · function

```
UInstancedActorsModifierBase::ModifyAllInstances::__anon2c38c2730202(const UInstancedActorsData& InstancedActorData)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [this]
28 Возвращает InstancedActorData.GetCombinedTags().MatchesQuery(InstanceTagsQuery)
```

<a id="sym-662451"></a>

## URemoveInstancedActorsModifier::URemoveInstancedActorsModifier

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifiers.cpp, строка 35 · function

```
URemoveInstancedActorsModifier::URemoveInstancedActorsModifier()
```

Выполняет присваивание bRequiresSpawnedEntities из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–39

```
38 Записывает в bRequiresSpawnedEntities значение false
```

<a id="sym-662452"></a>

## URemoveInstancedActorsModifier::ModifyAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifiers.cpp, строка 41 · function

```
void URemoveInstancedActorsModifier::ModifyAllInstances(AInstancedActorsManager & Manager,FInstancedActorsIterationContext & IterationContext)
```

AST · строки 41–64

```
43 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
45   Вызывает UE::InstancedActors::Debug::DebugDrawAllInstanceLocations(UE::InstancedActors::Debug::CVars::DebugModifiers, ELogVerbosity::Verbose, Manager, FColor::Red, /*LogOwner*/&Manager, "LogInstancedActors")
48 Если (InstanceTagsQuery.IsEmpty())
50   Вызывает IterationContext.RemoveAllInstancesDeferred(Manager)
52 Иначе
54   Перебор — for (const TObjectPtr<UInstancedActorsData>& InstanceData : Manager.GetAllInstanceData())
56     Вызывает check(IsValid(InstanceData))
58     Если (InstanceData->GetCombinedTags().MatchesQuery(InstanceTagsQuery))
60       Вызывает IterationContext.RemoveAllInstancesDeferred(*InstanceData)
```

<a id="sym-662453"></a>

## URemoveInstancedActorsModifier::ModifyInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModifiers.cpp, строка 66 · function

```
bool URemoveInstancedActorsModifier::ModifyInstance(const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform,FInstancedActorsIterationContext & IterationContext)
```

AST · строки 66–76

```
68 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
70   Вызывает UE::InstancedActors::Debug::DebugDrawLocation(UE::InstancedActors::Debug::CVars::DebugModifiers, InstanceHandle.GetManager()->GetWorld(), /*LogOwner*/InstanceHandle.GetManager(), LogInstancedActors, ELogVerbosity::Verbose, InstanceTransform.GetLocation(), /*Size*/30.0f, FColor::Red, TEXT("%d"), InstanceHandle.GetIndex())
73 Вызывает IterationContext.RemoveInstanceDeferred(InstanceHandle)
75 Возвращает true
```

<a id="sym-662454"></a>

## FInstancedActorsModuleModule::StartupModule

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModule.cpp, строка 9 · prototype

```
void FInstancedActorsModuleModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-662455"></a>

## FInstancedActorsModuleModule::ShutdownModule

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModule.cpp, строка 10 · prototype

```
void FInstancedActorsModuleModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0663.md#sym-662457)

<a id="sym-662456"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModule.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FInstancedActorsModuleModule,InstancedActors)
```

Границы Ctags · строки 13–20

```
18 Пустое тело функции.
```

<a id="sym-662457"></a>

## FInstancedActorsModuleModule::ShutdownModule

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsModule.cpp, строка 23 · function

```
void FInstancedActorsModuleModule::ShutdownModule()
```

AST · строки 23–27

```
24 Пустое тело функции.
```

<a id="sym-662458"></a>

## FInstancedActorsDeltaList::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 9 · function

```
void FInstancedActorsDeltaList::Initialize(UInstancedActorsData & InOwnerInstancedActorData)
```

AST · строки 9–26

```
11 Объявляет — const uintptr_t ThisStart = (uintptr_t)this;
12 Объявляет — const uintptr_t ThisEnd = ThisStart + sizeof(FInstancedActorsDeltaList);
13 Объявляет — const uintptr_t OwnerStart = (uintptr_t)&InOwnerInstancedActorData;
14 Объявляет — const uintptr_t OwnerEnd = OwnerStart + InOwnerInstancedActorData.GetClass()->GetStructureSize();
16 Если (OwnerStart <= ThisStart && ThisEnd <= OwnerEnd)
18   Записывает в InstancedActorData значение &InOwnerInstancedActorData
20 Иначе
22   Объявляет — static constexpr TCHAR MessageFormat[] = TEXT("InOwnerInstancedActorData is required to be the instance containing `this` as a member. Ignoring.");
23   Вызывает checkf(false, MessageFormat)
24   Вызывает UE_LOG(LogInstancedActors, Error, MessageFormat)
```

<a id="sym-662459"></a>

## FInstancedActorsDeltaList::FindOrAddInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 28 · function

```
FInstancedActorsDelta & FInstancedActorsDeltaList::FindOrAddInstanceDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

Границы Ctags · строки 28–40

```
30 Объявляет — uint16& DeltaIndex = InstanceIndexToDeltaIndex.FindOrAdd(InstanceIndex, (uint16)INDEX_NONE);
31 Если (DeltaIndex == (uint16)INDEX_NONE)
33   Объявляет — const int32 NewDeltaIndex = InstanceDeltas.Emplace(InstanceIndex);
34   Вызывает checkf(NewDeltaIndex < std::numeric_limits<uint16>::max(), TEXT("Reach limit of supported deltas"))
35   Записывает в DeltaIndex значение NewDeltaIndex
38 Вызывает check(InstanceDeltas.IsValidIndex(DeltaIndex))
39 Возвращает InstanceDeltas[DeltaIndex]
```

<a id="sym-662460"></a>

## FInstancedActorsDeltaList::RemoveInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 42 · function

```
void FInstancedActorsDeltaList::RemoveInstanceDelta(uint16 DeltaIndex)
```

AST · строки 42–66

```
44 Вызывает check(InstanceDeltas.IsValidIndex(DeltaIndex))
45 Объявляет — FInstancedActorsDelta& InstanceDelta = InstanceDeltas[DeltaIndex];
47 Объявляет — uint16* DeltaIndexPtr = InstanceIndexToDeltaIndex.Find(InstanceDelta.GetInstanceIndex());
48 Если (ensureMsgf(DeltaIndexPtr && *DeltaIndexPtr == DeltaIndex, TEXT("Expecting the instance to exist and match the delta index")))
50   Вызывает InstanceIndexToDeltaIndex.Remove(InstanceDelta.GetInstanceIndex())
52   Вызывает InstanceDeltas.RemoveAtSwap(DeltaIndex)
53   Вызывает MarkArrayDirty()
56   Если (InstanceDeltas.IsValidIndex(DeltaIndex))
58     Объявляет — FInstancedActorsDelta& SwappedInInstanceDelta = InstanceDeltas[DeltaIndex];
59     Объявляет — uint16* SwappedInInstanceDeltaIndex = InstanceIndexToDeltaIndex.Find(SwappedInInstanceDelta.GetInstanceIndex());
60     Если (ensureMsgf(SwappedInInstanceDeltaIndex, TEXT("InstanceIndexToDeltaIndex and InstanceDeltas have gotten out of sync! Couldn't find delta index for swapped in instance delta %s (RemoveAtSwap'd index: %u)"), *SwappedInInstanceDelta.GetInstanceIndex().GetDebugName(), DeltaIndex))
62       Записывает в *SwappedInInstanceDeltaIndex значение DeltaIndex
```

<a id="sym-662461"></a>

## FInstancedActorsDeltaList::NetDeltaSerialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 68 · function

```
bool FInstancedActorsDeltaList::NetDeltaSerialize(FNetDeltaSerializeInfo & NetDeltaParams)
```

AST · строки 68–71

```
70 Возвращает FFastArraySerializer::FastArrayDeltaSerialize<FInstancedActorsDelta, FInstancedActorsDeltaList>(InstanceDeltas, NetDeltaParams, *this)
```

<a id="sym-662462"></a>

## FInstancedActorsDeltaList::PostReplicatedAdd

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 74 · function

```
void FInstancedActorsDeltaList::PostReplicatedAdd(const TArrayView<int32> & AddedIndices,int32 FinalSize)
```

AST · строки 74–80

```
76 Если (ensure(InstancedActorData) && AddedIndices.Num() > 0)
78   Вызывает InstancedActorData->OnRep_InstanceDeltas(TConstArrayView<int32>(AddedIndices))
```

<a id="sym-662463"></a>

## FInstancedActorsDeltaList::PostReplicatedChange

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 82 · function

```
void FInstancedActorsDeltaList::PostReplicatedChange(const TArrayView<int32> & ChangedIndices,int32 FinalSize)
```

AST · строки 82–88

```
84 Если (ensure(InstancedActorData) && ChangedIndices.Num() > 0)
86   Вызывает InstancedActorData->OnRep_InstanceDeltas(TConstArrayView<int32>(ChangedIndices))
```

<a id="sym-662464"></a>

## FInstancedActorsDeltaList::PreReplicatedRemove

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 90 · function

```
void FInstancedActorsDeltaList::PreReplicatedRemove(const TArrayView<int32> & RemovedIndices,int32 FinalSize)
```

AST · строки 90–96

```
92 Если (ensure(InstancedActorData) && RemovedIndices.Num() > 0)
94   Вызывает InstancedActorData->OnRep_PreRemoveInstanceDeltas(TConstArrayView<int32>(RemovedIndices))
```

<a id="sym-662465"></a>

## FInstancedActorsDeltaList::SetInstanceDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 98 · function

```
void FInstancedActorsDeltaList::SetInstanceDestroyed(FInstancedActorsInstanceIndex InstanceIndex)
```

AST · строки 98–107

```
100 Объявляет — FInstancedActorsDelta& InstanceDelta = FindOrAddInstanceDelta(InstanceIndex);
101 Если (ensure(!InstanceDelta.IsDestroyed()))
103   Вызывает InstanceDelta.SetDestroyed(true)
104   Операция — ++NumDestroyedInstanceDeltas
105   Вызывает MarkItemDirty(InstanceDelta)
```

<a id="sym-662466"></a>

## FInstancedActorsDeltaList::RemoveDestroyedInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 109 · function

```
void FInstancedActorsDeltaList::RemoveDestroyedInstanceDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

AST · строки 109–135

```
111 Объявляет — uint16* DeltaIndexPtr = InstanceIndexToDeltaIndex.Find(InstanceIndex);
112 Если (DeltaIndexPtr != nullptr)
114   Объявляет — uint16 DeltaIndex = *DeltaIndexPtr;
116   Если (ensureMsgf(InstanceDeltas.IsValidIndex(DeltaIndex), TEXT("Expecting a valid delta index")))
118     Объявляет — FInstancedActorsDelta& InstanceDelta = InstanceDeltas[DeltaIndex];
119     Если (ensureMsgf(InstanceDelta.GetInstanceIndex() == InstanceIndex, TEXT("Expecting instance index to match")))
121       Если (InstanceDelta.IsDestroyed())
123         Вызывает InstanceDelta.SetDestroyed(false)
125         Если (!InstanceDelta.HasAnyDeltas())
127           Вызывает RemoveInstanceDelta(DeltaIndex)
130         Операция — --NumDestroyedInstanceDeltas
```

<a id="sym-662467"></a>

## FInstancedActorsDeltaList::SetCurrentLifecyclePhaseIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 137 · function

```
void FInstancedActorsDeltaList::SetCurrentLifecyclePhaseIndex(FInstancedActorsInstanceIndex InstanceIndex,uint8 InCurrentLifecyclePhaseIndex)
```

AST · строки 137–149

```
139 Объявляет — FInstancedActorsDelta& InstanceDelta = FindOrAddInstanceDelta(InstanceIndex);
140 Если (InstanceDelta.GetCurrentLifecyclePhaseIndex() != InCurrentLifecyclePhaseIndex)
142   Если (!InstanceDelta.HasCurrentLifecyclePhase())
144     Операция — ++NumLifecyclePhaseDeltas
146   Вызывает InstanceDelta.SetCurrentLifecyclePhaseIndex(InCurrentLifecyclePhaseIndex)
147   Вызывает MarkItemDirty(InstanceDelta)
```

<a id="sym-662468"></a>

## FInstancedActorsDeltaList::RemoveLifecyclePhaseDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 151 · function

```
void FInstancedActorsDeltaList::RemoveLifecyclePhaseDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

AST · строки 151–181

```
153 Объявляет — uint16* DeltaIndexPtr = InstanceIndexToDeltaIndex.Find(InstanceIndex);
154 Если (DeltaIndexPtr != nullptr)
156   Объявляет — uint16 DeltaIndex = *DeltaIndexPtr;
158   Если (ensureMsgf(InstanceDeltas.IsValidIndex(DeltaIndex), TEXT("Expecting a valid delta index")))
160     Объявляет — FInstancedActorsDelta& InstanceDelta = InstanceDeltas[DeltaIndex];
161     Если (ensureMsgf(InstanceDelta.GetInstanceIndex() == InstanceIndex, TEXT("Expecting instance index to match")))
163       Если (InstanceDelta.HasCurrentLifecyclePhase())
165         Вызывает InstanceDelta.ResetLifecyclePhaseIndex()
167         Если (!InstanceDelta.HasAnyDeltas())
169           Вызывает RemoveInstanceDelta(DeltaIndex)
171         Иначе
173           Вызывает MarkItemDirty(InstanceDelta)
176         Операция — --NumLifecyclePhaseDeltas
```

<a id="sym-662469"></a>

## FInstancedActorsDeltaList::SetCurrentLifecyclePhaseTimeElapsed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 184 · function

```
void FInstancedActorsDeltaList::SetCurrentLifecyclePhaseTimeElapsed(FInstancedActorsInstanceIndex InstanceIndex,FFloat16 InCurrentLifecyclePhaseTimeElapsed)
```

AST · строки 184–196

```
186 Объявляет — FInstancedActorsDelta& InstanceDelta = FindOrAddInstanceDelta(InstanceIndex);
187 Если (InstanceDelta.GetCurrentLifecyclePhaseTimeElapsed() != InCurrentLifecyclePhaseTimeElapsed)
189   Если (!InstanceDelta.HasCurrentLifecyclePhaseTimeElapsed())
191     Операция — ++NumLifecyclePhaseTimeElapsedDeltas
193   Вызывает InstanceDelta.SetCurrentLifecyclePhaseTimeElapsed(InCurrentLifecyclePhaseTimeElapsed)
```

<a id="sym-662470"></a>

## FInstancedActorsDeltaList::RemoveLifecyclePhaseTimeElapsedDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 198 · function

```
void FInstancedActorsDeltaList::RemoveLifecyclePhaseTimeElapsedDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

AST · строки 198–224

```
200 Объявляет — uint16* DeltaIndexPtr = InstanceIndexToDeltaIndex.Find(InstanceIndex);
201 Если (DeltaIndexPtr != nullptr)
203   Объявляет — uint16 DeltaIndex = *DeltaIndexPtr;
205   Если (ensureMsgf(InstanceDeltas.IsValidIndex(DeltaIndex), TEXT("Expecting a valid delta index")))
207     Объявляет — FInstancedActorsDelta& InstanceDelta = InstanceDeltas[DeltaIndex];
208     Если (ensureMsgf(InstanceDelta.GetInstanceIndex() == InstanceIndex, TEXT("Expecting instance index to match")))
210       Если (InstanceDelta.HasCurrentLifecyclePhaseTimeElapsed())
212         Вызывает InstanceDelta.ResetLifecyclePhaseTimeElapsed()
214         Если (!InstanceDelta.HasAnyDeltas())
216           Вызывает RemoveInstanceDelta(DeltaIndex)
219         Операция — --NumLifecyclePhaseTimeElapsedDeltas
```

<a id="sym-662471"></a>

## FInstancedActorsDeltaList::Reset

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsReplication.cpp, строка 227 · function

```
void FInstancedActorsDeltaList::Reset(bool bMarkDirty)
```

AST · строки 227–240

```
229 Вызывает InstanceDeltas.Reset()
230 Вызывает InstanceIndexToDeltaIndex.Reset()
232 Записывает в NumDestroyedInstanceDeltas значение 0
233 Записывает в NumLifecyclePhaseDeltas значение 0
234 Записывает в NumLifecyclePhaseTimeElapsedDeltas значение 0
236 Если (bMarkDirty)
238   Вызывает MarkArrayDirty()
```

<a id="sym-662472"></a>

## UInstancedActorsRepresentationActorManagement::OnPostActorSpawn

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 25 · function

```
EMassActorSpawnRequestAction UInstancedActorsRepresentationActorManagement::OnPostActorSpawn(const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest,TSharedRef<FMassEntityManager> EntityManager) const
```

AST · строки 25–52

```
28 Объявляет — const EMassActorSpawnRequestAction ResultAction = Super::OnPostActorSpawn(SpawnRequestHandle, SpawnRequest, EntityManager);
30 Если (ResultAction == EMassActorSpawnRequestAction::Keep)
32   Объявляет — const FMassActorSpawnRequest& MassActorSpawnRequest = SpawnRequest.Get<const FMassActorSpawnRequest>();
33   Если (AActor* Actor = Cast<AActor>(MassActorSpawnRequest.SpawnedActor))
35     Если (USceneComponent* RootComponent = Actor->GetRootComponent())
37       Вызывает RootComponent->TransformUpdated.AddUObject(this, &UInstancedActorsRepresentationActorManagement::OnSpawnedActorMoved, MassActorSpawnRequest.MassAgent)
42   Объявляет — UInstancedActorsSubsystem& InstancedActorSubsystem = UInstancedActorsSubsystem::GetChecked(MassActorSpawnRequest.SpawnedActor);
43   Объявляет — FSharedStruct SharedSettings = InstancedActorSubsystem.GetOrCompileSettingsForActorClass(MassActorSpawnRequest.SpawnedActor->GetClass());
44   Объявляет — const FInstancedActorsSettings* Settings = SharedSettings.GetPtr<FInstancedActorsSettings>();
45   Если (Settings && Settings->bOverride_bCanBeDamaged)
47     Вызывает MassActorSpawnRequest.SpawnedActor->SetCanBeDamaged(Settings->bCanBeDamaged)
51 Возвращает ResultAction
```

<a id="sym-662473"></a>

## UInstancedActorsRepresentationActorManagement::SetActorEnabled

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 54 · function

```
void UInstancedActorsRepresentationActorManagement::SetActorEnabled(const EMassActorEnabledType EnabledType,AActor & Actor,const int32 EntityIdx,FMassCommandBuffer & CommandBuffer) const
```

AST · строки 54–85

```
59 Если (!Actor.HasAuthority())
61   Завершает вызов без значения
64 Если (EnabledType != EMassActorEnabledType::Disabled)
66   Если (Actor.GetActorEnableCollision())
69     Вызывает CommandBuffer.PushCommand<FMassDeferredSetCommand>([WeakActor = TWeakObjectPtr<AActor>(&Actor)](FMassEntityManager&) { if (AActor* ActorPtr = WeakActor.Get()) { ActorPtr->SetActorEnableCollision(true); } })
81 Иначе
83   Вызывает Super::SetActorEnabled(EnabledType, Actor, EntityIdx, CommandBuffer)
```

<a id="sym-662474"></a>

## UInstancedActorsRepresentationActorManagement::SetActorEnabled::__anon2430a99a0102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 70 · function

```
UInstancedActorsRepresentationActorManagement::SetActorEnabled::__anon2430a99a0102(FMassEntityManager&)
```

Лямбда AST · строки 70–75

```
69 Захват лямбды — [WeakActor = TWeakObjectPtr<AActor>(&Actor)]
71 Если (AActor* ActorPtr = WeakActor.Get())
73   Вызывает ActorPtr->SetActorEnableCollision(true)
```

<a id="sym-662475"></a>

## UInstancedActorsRepresentationActorManagement::TeleportActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 87 · function

```
void UInstancedActorsRepresentationActorManagement::TeleportActor(const FTransform & Transform,AActor & Actor,FMassCommandBuffer & CommandBuffer) const
```

AST · строки 87–101

```
92 Если (!Actor.HasAuthority())
94   Ветка препроцессора — #if DO_CHECK
95     Вызывает ensureMsgf(LIKELY(Actor.GetTransform().Equals(Transform, 5.0f)), TEXT("Replicated instanced actor (%s) transform has an unexpectedly large difference to it's cooked instance transform"), *Actor.GetPathName())
97   Завершает вызов без значения
100 Вызывает Super::TeleportActor(Transform, Actor, CommandBuffer)
```

<a id="sym-662476"></a>

## UInstancedActorsRepresentationActorManagement::OnActorUnlinked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 103 · function

```
void UInstancedActorsRepresentationActorManagement::OnActorUnlinked(AActor & Actor)
```

AST · строки 103–110

```
106 Если (USceneComponent* RootComponent = Actor.GetRootComponent())
108   Вызывает RootComponent->TransformUpdated.RemoveAll(this)
```

<a id="sym-662477"></a>

## UInstancedActorsRepresentationActorManagement::OnSpawnedActorDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 112 · function

```
void UInstancedActorsRepresentationActorManagement::OnSpawnedActorDestroyed(AActor & DestroyedActor,FMassEntityHandle EntityHandle) const
```

AST · строки 112–131

```
114 Объявляет — UWorld* World = DestroyedActor.GetWorld();
115 Если (ensure(World))
117   Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
118   Если (ensure(EntitySubsystem))
120     Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
121     Если (ensureMsgf(EntityManager.IsEntityActive(EntityHandle), TEXT("Received player-instigated destruction event for an invalid entity")))
123       Объявляет — UInstancedActorsData* InstanceData = UInstancedActorsData::GetInstanceDataForEntity(EntityManager, EntityHandle);
124       Если (ensure(InstanceData))
126         Вызывает InstanceData->OnInstancedActorDestroyed(DestroyedActor, EntityHandle)
```

<a id="sym-662478"></a>

## UInstancedActorsRepresentationActorManagement::OnSpawnedActorMoved

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 133 · function

```
void UInstancedActorsRepresentationActorManagement::OnSpawnedActorMoved(USceneComponent * MovedActorRootComponent,EUpdateTransformFlags TransformUpdateFlags,ETeleportType TeleportType,FMassEntityHandle EntityHandle) const
```

AST · строки 133–155

```
135 Вызывает check(IsValid(MovedActorRootComponent))
137 Объявляет — AActor* MovedActor = MovedActorRootComponent->GetOwner();
138 Объявляет — UWorld* World = MovedActor->GetWorld();
139 Если (ensure(World))
141   Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
142   Если (ensure(EntitySubsystem))
144     Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
145     Если (ensureMsgf(EntityManager.IsEntityActive(EntityHandle), TEXT("Received actor movement event for an invalid entity")))
147       Объявляет — UInstancedActorsData* InstanceData = UInstancedActorsData::GetInstanceDataForEntity(EntityManager, EntityHandle);
148       Если (ensure(InstanceData))
150         Вызывает InstanceData->OnInstancedActorMoved(*MovedActor, EntityHandle)
```

<a id="sym-662479"></a>

## UInstancedActorsRepresentationActorManagement::FindOrInstantlySpawnActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationActorManagement.cpp, строка 157 · function

```
AActor * UInstancedActorsRepresentationActorManagement::FindOrInstantlySpawnActor(UMassRepresentationSubsystem & RepresentationSubsystem,FMassEntityManager & EntityManager,FMassEntityView & EntityView)
```

AST · строки 157–233

```
159 Объявляет — const FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>();
160 Объявляет — FMassRepresentationFragment& Representation = EntityView.GetFragmentData<FMassRepresentationFragment>();
162 Объявляет — AActor* SpawnedActor = GetOrSpawnActor(RepresentationSubsystem, EntityManager, EntityView.GetEntity() , TransformFragment.GetTransform(), Representation.HighResTemplateActorIndex, Representation.ActorSpawnRequestHandle , /*Priority=*/0);
166 Если (!SpawnedActor)
169   Объявляет — UMassActorSpawnerSubsystem* ActorSpawnerSubsystem = RepresentationSubsystem.GetActorSpawnerSubsystem();
170   Вызывает check(ActorSpawnerSubsystem)
171   Объявляет — const ESpawnRequestStatus RequestResult = ActorSpawnerSubsystem->ProcessSpawnRequest(Representation.ActorSpawnRequestHandle);
173   Если (RequestResult == ESpawnRequestStatus::Failed || RequestResult == ESpawnRequestStatus::Succeeded)
175     Если (RequestResult == ESpawnRequestStatus::Succeeded)
177       Объявляет — FMassActorSpawnRequest& SpawnRequest = ActorSpawnerSubsystem->GetMutableSpawnRequest<FMassActorSpawnRequest>(Representation.ActorSpawnRequestHandle);
178       Записывает в SpawnedActor значение SpawnRequest.SpawnedActor
179       Вызывает ensureMsgf(ActorSpawnerSubsystem->RemoveActorSpawnRequest(Representation.ActorSpawnRequestHandle), TEXT("Unable to remove a valid spawn request"))
182     Вызывает Representation.ActorSpawnRequestHandle.Invalidate()
186 Вызывает check(EntityManager.IsProcessing() == false)
188 Если (SpawnedActor)
190   Объявляет — FMassRepresentationLODFragment& RepresentationLOD = EntityView.GetFragmentData<FMassRepresentationLODFragment>();
191   Записывает в RepresentationLOD.LOD значение EMassLOD::High
195   Если (Representation.CurrentRepresentation == EMassRepresentationType::StaticMeshInstance)
197     Объявляет — FMassInstancedStaticMeshInfoArrayView ISMInfosView = RepresentationSubsystem.GetMutableInstancedStaticMeshInfos();
199     Объявляет — const int32 ISMInfoIndex = Representation.StaticMeshDescHandle.ToIndex();
200     Если (ensureMsgf(ISMInfosView.IsValidIndex(ISMInfoIndex), TEXT("Invalid handle index %u for ISMInfosView"), ISMInfoIndex))
202       Объявляет — FMassInstancedStaticMeshInfo& ISMInfo = ISMInfosView[ISMInfoIndex];
204       Вызывает ISMInfo.RemoveInstance(EntityView.GetEntity(), Representation.PrevLODSignificance)
205       Вызывает ISMInfo.RemoveInstance(EntityView.GetEntity(), RepresentationLOD.LODSignificance)
208   Иначе
208     Если (Representation.CurrentRepresentation == EMassRepresentationType::SkinnedMeshInstance)
210       Объявляет — FMassInstancedSkinnedMeshInfoArrayView SkinnedMeshInfosView = RepresentationSubsystem.GetMutableInstancedSkinnedMeshInfos();
212       Объявляет — const int32 SkinnedMeshInfoIndex = Representation.SkinnedMeshDescHandle.ToIndex();
213       Если (ensureMsgf(SkinnedMeshInfosView.IsValidIndex(SkinnedMeshInfoIndex), TEXT("Invalid handle index %u for SkinnedMeshInfosView"), SkinnedMeshInfoIndex))
215         Объявляет — FMassInstancedSkinnedMeshInfo& SkinnedMeshInfo = SkinnedMeshInfosView[SkinnedMeshInfoIndex];
217         Вызывает SkinnedMeshInfo.RemoveInstance(EntityView.GetEntity(), Representation.PrevLODSignificance)
218         Вызывает SkinnedMeshInfo.RemoveInstance(EntityView.GetEntity(), RepresentationLOD.LODSignificance)
222   Записывает в Representation.PrevRepresentation значение Representation.CurrentRepresentation
223   Записывает в Representation.CurrentRepresentation значение EMassRepresentationType::HighResSpawnedActor
228   Объявляет — FMassTagBitSet TagsToRemove = UE::Mass::Utils::ConstructTagBitSet<EMassCommandCheckTime::CompileTimeCheck, FMassStationaryISMSwitcherProcessorTag, FInstancedActorsVisualizationProcessorTag>();
229   Вызывает EntityManager.RemoveCompositionFromEntity(EntityView.GetEntity(), FMassArchetypeCompositionDescriptor(MoveTemp(TagsToRemove)))
232 Возвращает SpawnedActor
```

<a id="sym-662480"></a>

## UInstancedActorsRepresentationSubsystem::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationSubsystem.cpp, строка 9 · function

```
void UInstancedActorsRepresentationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 9–23

```
11 Вызывает Super::Initialize(Collection)
13 Объявляет — TSubclassOf<UMassActorSpawnerSubsystem> SpawnerSystemSubclass = UE::InstancedActors::Utils::DetermineActorSpawnerSubsystemClass(GetWorldRef());
14 Если (SpawnerSystemSubclass)
16   Записывает в ActorSpawnerSubsystem значение Cast<UMassActorSpawnerSubsystem>(Collection.InitializeDependency(SpawnerSystemSubclass))
18   Вызывает ensureMsgf(ActorSpawnerSubsystem, TEXT("Trying to initialize dependency on class %s failed. Verify InstanedActors settings.") , *SpawnerSystemSubclass->GetName())
22 Записывает в OnSettingsChangedHandle значение GET_INSTANCEDACTORS_CONFIG_VALUE(GetOnSettingsUpdated()).AddUObject(this, &UInstancedActorsRepresentationSubsystem::OnSettingsChanged)
```

<a id="sym-662481"></a>

## UInstancedActorsRepresentationSubsystem::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationSubsystem.cpp, строка 25 · function

```
void UInstancedActorsRepresentationSubsystem::Deinitialize()
```

AST · строки 25–31

```
27 Вызывает GET_INSTANCEDACTORS_CONFIG_VALUE(GetOnSettingsUpdated()).Remove(OnSettingsChangedHandle)
28 Записывает в ActorSpawnerSubsystem значение nullptr
30 Вызывает Super::Deinitialize()
```

<a id="sym-662482"></a>

## UInstancedActorsRepresentationSubsystem::OnSettingsChanged

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRepresentationSubsystem.cpp, строка 33 · function

```
void UInstancedActorsRepresentationSubsystem::OnSettingsChanged()
```

AST · строки 33–42

```
35 Если (UWorld* World = GetWorld())
37   Записывает в ActorSpawnerSubsystem значение UE::InstancedActors::Utils::GetActorSpawnerSubsystem(*World)
38   Вызывает UE_CLOGF(ActorSpawnerSubsystem == nullptr, LogInstancedActors, Warning , "%ls %s failed to fetch ActorSpawnerSubsystem instance, class %ls." , *GetName(), __FUNCTION__, *GetNameSafe(UE::InstancedActors::Utils::DetermineActorSpawnerSubsystemClass(*World)))
```

<a id="sym-662483"></a>

## UInstancedActorsRuntimeRemovalProcessor::UInstancedActorsRuntimeRemovalProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRuntimeRemovalProcessor.cpp, строка 15 · function

```
UInstancedActorsRuntimeRemovalProcessor::UInstancedActorsRuntimeRemovalProcessor()
```

AST · строки 15–24

```
16 Инициализирует — : EntityQuery(*this)
18 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Representation
19 Записывает в bAutoRegisterWithProcessingPhases значение true
20 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllNetModes)
22 Вызывает ExecutionOrder.ExecuteBefore.Add(UInstancedActorsStationaryLODBatchProcessor::StaticClass()->GetFName())
23 Вызывает ExecutionOrder.ExecuteBefore.Add(UMassStationaryISMSwitcherProcessor::StaticClass()->GetFName())
```

<a id="sym-662484"></a>

## UInstancedActorsRuntimeRemovalProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRuntimeRemovalProcessor.cpp, строка 26 · function

```
void UInstancedActorsRuntimeRemovalProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 26–42

```
29 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
31 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
33   Если (TSubclassOf<UInstancedActorsSubsystem> InstancedActorsSubsystemClass = GET_INSTANCEDACTORS_CONFIG_VALUE(GetInstancedActorsSubsystemClass()))
35     Вызывает ProcessorRequirements.AddSubsystemRequirement(InstancedActorsSubsystemClass, EMassFragmentAccess::ReadWrite, EntityManager)
37   Иначе
39     Вызывает UE_LOGF(LogInstancedActors, Error, "Misconfigured UInstancedActorsSubsystem subclass")
```

<a id="sym-662485"></a>

## UInstancedActorsRuntimeRemovalProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsRuntimeRemovalProcessor.cpp, строка 44 · function

```
void UInstancedActorsRuntimeRemovalProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 44–90

```
46 Объявляет — TSubclassOf<UInstancedActorsSubsystem> InstancedActorsSubsystemClass = GET_INSTANCEDACTORS_CONFIG_VALUE(GetInstancedActorsSubsystemClass());
47 Если (!ensureMsgf(InstancedActorsSubsystemClass, TEXT("Misconfigured UInstancedActorsSubsystem subclass")))
49   Завершает вызов без значения
53 Объявляет — UInstancedActorsSubsystem* InstancedActorsSubsystem = UE::InstancedActors::Utils::GetInstancedActorsSubsystem(*Context.GetWorld());
54 Если (!ensureMsgf(InstancedActorsSubsystem, TEXT("UInstancedActorsSubsystem is missing, this is unexpected")))
56   Завершает вызов без значения
59 Если (!InstancedActorsSubsystem->ContainsDirtyIADWithEntitiesPendingDestruction())
61   Завершает вызов без значения
64 Объявляет — TArray<TWeakObjectPtr<UInstancedActorsData>> DirtyIADs;
65 Объявляет — TArray<FMassEntityHandle> EntitiesPendingDestruction;
66 Вызывает InstancedActorsSubsystem->PopAllDirtyIADWithEntitiesPendingDestruction(DirtyIADs)
68 Перебор — for (const TWeakObjectPtr<UInstancedActorsData>& DirtyIAD : DirtyIADs)
70   Если (UInstancedActorsData* InstanceData = DirtyIAD.Get())
72     Вызывает InstanceData->PopAllEntitiesPendingDestruction(EntitiesPendingDestruction)
73     Если (EntitiesPendingDestruction.Num() > 0)
75       Перебор — for (const FMassEntityHandle& EntityToDestroy : EntitiesPendingDestruction)
77         Если (EntityManager.IsEntityValid(EntityToDestroy))
79           Если (FMassRepresentationFragment* Representation = EntityManager.GetFragmentDataPtr<FMassRepresentationFragment>(EntityToDestroy))
81             Записывает в Representation->bIsPendingDestruction значение true
86       Вызывает Context.Defer().DestroyEntities(MoveTemp(EntitiesPendingDestruction))
```

<a id="sym-662486"></a>

## UInstancedActorsProjectSettings::UInstancedActorsProjectSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 15 · function

```
UInstancedActorsProjectSettings::UInstancedActorsProjectSettings()
```

AST · строки 15–23

```
17 Записывает в DefaultConfig.ServerActorSpawnerSubsystemClass значение UServerInstancedActorsSpawnerSubsystem::StaticClass()
18 Записывает в DefaultConfig.ClientActorSpawnerSubsystemClass значение UClientInstancedActorsSpawnerSubsystem::StaticClass()
19 Записывает в DefaultConfig.InstancedActorsSubsystemClass значение UInstancedActorsSubsystem::StaticClass()
20 Записывает в DefaultConfig.StationaryVisualizationTraitClass значение UInstancedActorsVisualizationTrait::StaticClass()
22 Записывает в CompiledActiveConfig значение DefaultConfig
```

<a id="sym-662487"></a>

## UInstancedActorsProjectSettings::PostInitProperties

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 25 · function

```
void UInstancedActorsProjectSettings::PostInitProperties()
```

AST · строки 25–29

```
27 Вызывает Super::PostInitProperties()
28 Записывает в CompiledActiveConfig значение DefaultConfig
```

<a id="sym-662488"></a>

## UInstancedActorsProjectSettings::PostEditChangeProperty

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 32 · function

```
void UInstancedActorsProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 32–44

```
34 Если (ClassConfigOverrides.IsEmpty())
36   Записывает в CompiledActiveConfig значение DefaultConfig
38 Иначе
40   Вызывает CompileSettings()
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-662489"></a>

## UInstancedActorsProjectSettings::GetServerActorSpawnerSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 47 · function

```
TSubclassOf<UMassActorSpawnerSubsystem> UInstancedActorsProjectSettings::GetServerActorSpawnerSubsystemClass() const
```

AST · строки 47–50

```
49 Возвращает CompiledActiveConfig.ServerActorSpawnerSubsystemClass
```

<a id="sym-662490"></a>

## UInstancedActorsProjectSettings::GetClientActorSpawnerSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 52 · function

```
TSubclassOf<UMassActorSpawnerSubsystem> UInstancedActorsProjectSettings::GetClientActorSpawnerSubsystemClass() const
```

AST · строки 52–55

```
54 Возвращает CompiledActiveConfig.ClientActorSpawnerSubsystemClass
```

<a id="sym-662491"></a>

## UInstancedActorsProjectSettings::GetInstancedActorsSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 57 · function

```
TSubclassOf<UInstancedActorsSubsystem> UInstancedActorsProjectSettings::GetInstancedActorsSubsystemClass() const
```

AST · строки 57–60

```
59 Возвращает CompiledActiveConfig.InstancedActorsSubsystemClass
```

<a id="sym-662492"></a>

## UInstancedActorsProjectSettings::GetStationaryVisualizationTraitClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 62 · function

```
TSubclassOf<UMassStationaryDistanceVisualizationTrait> UInstancedActorsProjectSettings::GetStationaryVisualizationTraitClass() const
```

AST · строки 62–65

```
64 Возвращает CompiledActiveConfig.StationaryVisualizationTraitClass
```

<a id="sym-662493"></a>

## UInstancedActorsProjectSettings::RegisterConfigOverride

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 67 · function

```
void UInstancedActorsProjectSettings::RegisterConfigOverride(UObject & Owner,const FInstancedActorsConfig & Config)
```

AST · строки 67–82

```
69 Объявляет — FClassConfigOverrideEntry* Entry = ClassConfigOverrides.FindByPredicate([OwnerKey = &Owner](const FClassConfigOverrideEntry& Entry) { return Entry.Owner == OwnerKey; });
73 Если (Entry)
75   Записывает в Entry->ConfigOverride значение Config
77 Иначе
79   Вызывает ClassConfigOverrides.Add({ &Owner, Config })
81 Вызывает CompileSettings()
```

<a id="sym-662494"></a>

## UInstancedActorsProjectSettings::RegisterConfigOverride::__anon7dae3ba20102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 70 · function

```
UInstancedActorsProjectSettings::RegisterConfigOverride::__anon7dae3ba20102(const FClassConfigOverrideEntry& Entry)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [OwnerKey = &Owner]
71 Возвращает Entry.Owner == OwnerKey
```

<a id="sym-662495"></a>

## UInstancedActorsProjectSettings::UnregisterConfigOverride

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 84 · function

```
void UInstancedActorsProjectSettings::UnregisterConfigOverride(UObject & Owner)
```

AST · строки 84–95

```
86 Объявляет — const int32 NumRemoved = ClassConfigOverrides.RemoveAll([OwnerKey = &Owner](const FClassConfigOverrideEntry& Entry) { return Entry.Owner == OwnerKey; });
91 Если (NumRemoved)
93   Вызывает CompileSettings()
```

<a id="sym-662496"></a>

## UInstancedActorsProjectSettings::UnregisterConfigOverride::__anon7dae3ba20202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 87 · function

```
UInstancedActorsProjectSettings::UnregisterConfigOverride::__anon7dae3ba20202(const FClassConfigOverrideEntry& Entry)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [OwnerKey = &Owner]
88 Возвращает Entry.Owner == OwnerKey
```

<a id="sym-662497"></a>

## UInstancedActorsProjectSettings::CompileSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettings.cpp, строка 112 · function

```
void UInstancedActorsProjectSettings::CompileSettings()
```

AST · строки 112–122

```
114 Записывает в CompiledActiveConfig значение DefaultConfig
116 Вызывает APPLY_OVERRIDE(CompiledActiveConfig, ServerActorSpawnerSubsystemClass)
117 Вызывает APPLY_OVERRIDE(CompiledActiveConfig, ClientActorSpawnerSubsystemClass)
118 Вызывает APPLY_OVERRIDE(CompiledActiveConfig, InstancedActorsSubsystemClass)
119 Вызывает APPLY_OVERRIDE(CompiledActiveConfig, StationaryVisualizationTraitClass)
121 Вызывает OnSettingsUpdated.Broadcast()
```

<a id="sym-662498"></a>

## GetCurrentValue

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 46 · function

```
T GetCurrentValue(int32 ViewDistanceQuality,const TArray<T> & Values,T DefaultValue)
```

AST · строки 46–55

```
48 Если (Values.IsValidIndex(ViewDistanceQuality))
50   Возвращает Values[ViewDistanceQuality]
54 Возвращает (Values.Num() == 0) ? DefaultValue : Values.Last()
```

<a id="sym-662499"></a>

## FInstancedActorsSettings::ComputeLODDistanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 57 · function

```
void FInstancedActorsSettings::ComputeLODDistanceData(double & OutMaxInstanceDistance,double & MaxDrawDistanceScale,float & OutLODDistanceScale) const
```

AST · строки 57–86

```
59 Записывает в OutMaxInstanceDistance значение GetCurrentValue<double>(UE::InstancedActors::CVars::ViewDistanceQuality, MaxInstanceDistances, DefaultMaxInstanceDistance)
60 Записывает в OutLODDistanceScale значение GetCurrentValue<float>(UE::InstancedActors::CVars::ViewDistanceQuality, LODDistanceScales, 1.0f)
61 Записывает в MaxDrawDistanceScale значение 1.0
63 Ветка препроцессора — #if !UE_BUILD_SHIPPING
64   Объявляет — bool bApplyGlobalLODParams = true;
65   Если (!UE::InstancedActors::CVars::GlobalSettingsName.IsEmpty())
67     Записывает в bApplyGlobalLODParams значение false
68     Цикл — for (int32 SettingsOverrideNameIndex = 0; SettingsOverrideNameIndex < AppliedSettingsOverrides.Num(); ++SettingsOverrideNameIndex)
70       Если (AppliedSettingsOverrides[SettingsOverrideNameIndex].ToString().Contains(*UE::InstancedActors::CVars::GlobalSettingsName))
72         Записывает в bApplyGlobalLODParams значение true
73         Выходит из ближайшего цикла или switch — break;
77   Ветка препроцессора — #else
78     Объявляет — const bool bApplyGlobalLODParams = true;
81 Если (bApplyGlobalLODParams)
83   Записывает в MaxDrawDistanceScale значение UE::InstancedActors::CVars::GlobalMaxDrawDistanceScale
84   Обновляет OutLODDistanceScale операцией *= с UE::InstancedActors::CVars::GlobalLODDistanceScale
```

<a id="sym-662500"></a>

## FInstancedActorsSettings::GetAffectDistanceFieldLighting

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 88 · function

```
bool FInstancedActorsSettings::GetAffectDistanceFieldLighting() const
```

AST · строки 88–91

```
90 Возвращает GetCurrentValue<bool>(UE::InstancedActors::CVars::ViewDistanceQuality, AffectDistanceFieldLighting, true)
```

<a id="sym-662501"></a>

## DisplaySettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 94 · function

```
void DisplaySettings(FStringBuilderBase & SettingsString,const TArray<TSettingsType> & SettingsValue,bool bOverridesOnly,bool bOverride_Settings,const TCHAR * SettingsName)
```

AST · строки 94–105

```
96 Если (!bOverridesOnly || bOverride_Settings)
98   Операция — SettingsString << SettingsName << TEXT(": ")
100   Цикл — for (int32 ui=0; ui < SettingsValue.Num(); ++ui)
102     Операция — SettingsString << FString::SanitizeFloat((float)SettingsValue[ui]) << TEXT(" ")
```

<a id="sym-662502"></a>

## DisplaySettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 107 · function

```
void DisplaySettings(FStringBuilderBase & SettingsString,const FGameplayTagContainer & GameplayTags,bool bOverridesOnly,bool bOverride_Settings,const TCHAR * SettingsName)
```

AST · строки 107–115

```
109 Если (!bOverridesOnly || bOverride_Settings)
111   Операция — SettingsString << SettingsName << TEXT(": ")
113   Операция — SettingsString << GameplayTags.ToStringSimple()
```

<a id="sym-662503"></a>

## FInstancedActorsSettings::OverrideIfDefault

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 117 · function

```
void FInstancedActorsSettings::OverrideIfDefault(FConstStructView InOverrideSettings,const FName & OverrideSettingsName)
```

AST · строки 117–143

```
119 Объявляет — const FInstancedActorsSettings& OverrideSettings = InOverrideSettings.Get<const FInstancedActorsSettings>();
121 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bInstancesCastShadows)
122 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(MaxActorDistance)
123 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bDisableAutoDistanceCulling)
124 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(MaxInstanceDistances)
125 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(AffectDistanceFieldLighting)
126 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(DetailedRepresentationLODDistance)
127 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(ForceLowRepresentationLODDistance)
128 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(WorldPositionOffsetDisableDistance)
129 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bEjectOnActorMoved)
130 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(ActorEjectionMovementThreshold)
131 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bCanEverAffectNavigation)
132 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(OverrideWorldPartitionGrid)
133 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(LODDistanceScales)
134 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(ScaleEntityCount)
135 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(ActorClass)
136 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bCanBeDamaged)
137 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bIgnoreModifierVolumes)
138 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bModifierVolumeCheckFullyEnclosed)
139 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(bControlPhysicsState)
140 Вызывает IASETTINGS_OVERRIDE_IF_DEFAULT(GameplayTags)
142 Вызывает AppliedSettingsOverrides.Add(OverrideSettingsName)
```

<a id="sym-662504"></a>

## FInstancedActorsSettings::DebugToString

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 145 · function

```
FString FInstancedActorsSettings::DebugToString(bool bOverridesOnly) const
```

AST · строки 145–178

```
147 Объявляет — TStringBuilder<0> SettingsString;
149 Вызывает IASETTINGS_SETTING_TO_STRING(bInstancesCastShadows)
150 Вызывает IASETTINGS_FLOAT_SETTING_TO_STRING(MaxActorDistance)
151 Вызывает IASETTINGS_SETTING_TO_STRING(bDisableAutoDistanceCulling)
152 Вызывает DisplaySettings(SettingsString, MaxInstanceDistances, bOverridesOnly, bOverride_MaxInstanceDistances, TEXT("MaxInstanceDistances"))
153 Вызывает DisplaySettings(SettingsString, AffectDistanceFieldLighting, bOverridesOnly, bOverride_AffectDistanceFieldLighting, TEXT("AffectDistanceFieldLighting"))
154 Вызывает IASETTINGS_FLOAT_SETTING_TO_STRING(DetailedRepresentationLODDistance)
155 Вызывает IASETTINGS_FLOAT_SETTING_TO_STRING(ForceLowRepresentationLODDistance)
156 Вызывает IASETTINGS_FLOAT_SETTING_TO_STRING(WorldPositionOffsetDisableDistance)
157 Вызывает IASETTINGS_SETTING_TO_STRING(bEjectOnActorMoved)
158 Вызывает IASETTINGS_FLOAT_SETTING_TO_STRING(ActorEjectionMovementThreshold)
159 Вызывает IASETTINGS_SETTING_TO_STRING(bCanEverAffectNavigation)
160 Вызывает IASETTINGS_SETTING_TO_STRING(OverrideWorldPartitionGrid)
161 Вызывает IASETTINGS_SETTING_TO_STRING(ScaleEntityCount)
162 Вызывает IASETTINGS_UOBJECT_SETTING_TO_STRING(ActorClass)
163 Вызывает IASETTINGS_SETTING_TO_STRING(bCanBeDamaged)
164 Вызывает IASETTINGS_SETTING_TO_STRING(bIgnoreModifierVolumes)
165 Вызывает IASETTINGS_SETTING_TO_STRING(bModifierVolumeCheckFullyEnclosed)
166 Вызывает IASETTINGS_SETTING_TO_STRING(bControlPhysicsState)
167 Вызывает DisplaySettings(SettingsString, GameplayTags, bOverridesOnly, bOverride_GameplayTags, TEXT("GameplayTags"))
169 Вызывает DisplaySettings(SettingsString, LODDistanceScales, bOverridesOnly, bOverride_LODDistanceScales, TEXT("LODDistanceScales"))
171 Если (AppliedSettingsOverrides.Num() > 0)
173   Операция — SettingsString << TEXT("AppliedSettings: ")
174   Операция — SettingsString << FString::JoinBy(AppliedSettingsOverrides, TEXT(","), [](const FName& SettingsName) { return SettingsName.ToString(); })
177 Возвращает FString(SettingsString)
```

<a id="sym-662505"></a>

## FInstancedActorsSettings::DebugToString::__anondb6312d70102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSettingsTypes.cpp, строка 174 · function

```
FInstancedActorsSettings::DebugToString::__anondb6312d70102(const FName& SettingsName)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Возвращает SettingsName.ToString()
```

<a id="sym-662506"></a>

## UE::InstancedActors::EnablePhysicForVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 76 · function

```
bool UE::InstancedActors::EnablePhysicForVisualization(uint8,const FInstancedActorsVisualizationInfo & Visualization)
```

AST · строки 76–93

```
78 Перебор — for (const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent : Visualization.ISMComponents)
80   Если (ISMComponent)
82     Если (ISMComponent->IsRegistered())
84       Вызывает ISMComponent->CreatePhysicsState(/*bAllowDeferral=*/true)
86     Иначе
88       Вызывает UE_LOGF(LogInstancedActors, Error, "Failed to call CreatePhysicsState() on component '%ls', because component is not registered.", *GetFullNameSafe(ISMComponent))
92 Возвращает true
```

<a id="sym-662507"></a>

## UE::InstancedActors::DisablePhysicForVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 95 · function

```
bool UE::InstancedActors::DisablePhysicForVisualization(uint8,const FInstancedActorsVisualizationInfo & Visualization)
```

AST · строки 95–105

```
97 Перебор — for (const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent : Visualization.ISMComponents)
99   Если (ISMComponent)
101     Вызывает ISMComponent->DestroyPhysicsState()
104 Возвращает true
```

<a id="sym-662508"></a>

## UInstancedActorsStationaryLODBatchProcessor::UInstancedActorsStationaryLODBatchProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 111 · function

```
UInstancedActorsStationaryLODBatchProcessor::UInstancedActorsStationaryLODBatchProcessor()
```

AST · строки 111–128

```
112 Инициализирует — : LODChangingEntityQuery(*this) , DirtyVisualizationEntityQuery(*this)
115 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Representation)
116 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
117 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LODCollector)
119 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
122 Записывает в bRequiresGameThreadExecution значение true
124 Записывает в DelayPerBulkLOD[(int)EInstancedActorsBulkLOD::Detailed] значение 5.0
125 Записывает в DelayPerBulkLOD[(int)EInstancedActorsBulkLOD::Medium] значение 1.0
126 Записывает в DelayPerBulkLOD[(int)EInstancedActorsBulkLOD::Low] значение 2.5
127 Записывает в DelayPerBulkLOD[(int)EInstancedActorsBulkLOD::Off] значение 10.0
```

<a id="sym-662509"></a>

## UInstancedActorsStationaryLODBatchProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 130 · function

```
void UInstancedActorsStationaryLODBatchProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 130–164

```
132 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLODSubsystem>(EMassFragmentAccess::ReadOnly)
133 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
135   Если (TSubclassOf<UInstancedActorsSubsystem> InstancedActorsSubsystemClass = GET_INSTANCEDACTORS_CONFIG_VALUE(GetInstancedActorsSubsystemClass()))
137     Вызывает ProcessorRequirements.AddSubsystemRequirement(InstancedActorsSubsystemClass, EMassFragmentAccess::ReadWrite, EntityManager)
140 Вызывает LODChangingEntityQuery.AddRequirement<FMassRepresentationLODFragment>(EMassFragmentAccess::ReadWrite)
144 Вызывает LODChangingEntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
145 Вызывает LODChangingEntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
147 Вызывает LODChangingEntityQuery.AddRequirement<FMassActorFragment>(EMassFragmentAccess::ReadWrite)
148 Вызывает LODChangingEntityQuery.AddConstSharedRequirement<FMassRepresentationParameters>()
149 Вызывает LODChangingEntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
150 Вызывает LODChangingEntityQuery.AddSubsystemRequirement<UMassActorSubsystem>(EMassFragmentAccess::ReadWrite)
159 Вызывает LODChangingEntityQuery.AddTagRequirement<FMassStaticRepresentationTag>(EMassFragmentPresence::All)
160 Вызывает LODChangingEntityQuery.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
162 Записывает в DirtyVisualizationEntityQuery значение LODChangingEntityQuery
163 Вызывает DirtyVisualizationEntityQuery.AddRequirement<FInstancedActorsFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-662510"></a>

## UInstancedActorsStationaryLODBatchProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 166 · function

```
void UInstancedActorsStationaryLODBatchProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 166–481

```
168 Вызывает SCOPE_CYCLE_COUNTER(STAT_InstancedActorsStationaryLODBatchProcessor_Execute)
171 Операция — static_assert((uint8)EInstancedActorsBulkLOD::Detailed == 0, "Code below relies on the assumptions. Needs to be updated if the assumption is broken");
173 Если (UE::Mass::Tweakables::bBatchedStationaryLODEnabled == false)
175   Завершает вызов без значения
178 Объявляет — TSubclassOf<UInstancedActorsSubsystem> InstancedActorsSubsystemClass = GET_INSTANCEDACTORS_CONFIG_VALUE(GetInstancedActorsSubsystemClass());
179 Если (!ensureMsgf(InstancedActorsSubsystemClass, TEXT("Misconfigured UInstancedActorsSubsystem subclass")))
181   Завершает вызов без значения
185 Объявляет — UInstancedActorsSubsystem* InstancedActorSubsystem = UE::InstancedActors::Utils::GetInstancedActorsSubsystem(*Context.GetWorld());
186 Если (!ensureMsgf(InstancedActorSubsystem, TEXT("UInstancedActorsSubsystem is missing, this is unexpected")))
188   Завершает вызов без значения
191 Объявляет — const UMassLODSubsystem& LODSubsystem = Context.GetSubsystemChecked<UMassLODSubsystem>();
193 Объявляет — TArray<FViewerInfo> Viewers = LODSubsystem.GetViewers();
196 Цикл — for (int32 ViewerIndex = Viewers.Num() - 1; ViewerIndex >= 0; --ViewerIndex)
198   Если (Viewers[ViewerIndex].StreamingSourceName.IsNone() == false)
200     Вызывает Viewers.RemoveAtSwap(ViewerIndex, EAllowShrinking::No)
202   Иначе
202     Если (Viewers[ViewerIndex].Location.IsNearlyZero() == true)
210       Если (APlayerController* ViewerAsPlayerController = Viewers[ViewerIndex].GetPlayerController())
212         Если (ViewerAsPlayerController->GetPawn() == nullptr)
215           Вызывает Viewers.RemoveAtSwap(ViewerIndex, EAllowShrinking::No)
221 Если (Viewers.Num())
223   Вызывает checkSlow(LODSubsystem.GetWorld())
224   Объявляет — const double CurrentTime = LODSubsystem.GetWorld()->TimeSeconds;
226   Объявляет — static const auto ICVarStaticMeshLODDistanceScale = IConsoleManager::Get().FindConsoleVariable(TEXT("r.StaticMeshLODDistanceScale"));
227   Объявляет — const float StaticMeshLODDistanceScale = ICVarStaticMeshLODDistanceScale->GetFloat();
229   Объявляет — auto ExecutionFunction = [Viewers = MakeArrayView((const FViewerInfo*)&Viewers[0], Viewers.Num()), &EntityManager, &Context , LODChangingEntityQuery = &LODChangingEntityQuery, StaticMeshLODDistanceScale, CurrentTime , DelayPerBulkLOD = MakeArrayView((const double*)&DelayPerBulkLOD[0], (int)EInstancedActorsBulkLOD::MAX)] (FInstancedActorsDataSharedFragment& ManagerSharedFragment) -> double { double NextTickTime = CurrentTime + DelayPerBulkLOD[(int)EInstancedActorsBulkLOD::Off]; UInstancedActorsData* InstanceData = ManagerSharedFragment.InstanceData.Get(); if (UE::InstancedActors::CVars::bFlagSharedFragmentInsteadOfNullify) { if (ManagerSharedFragment.bInstancedActorsDataDespawnedEntities) { InstanceData = nullptr; } } if (InstanceData != nullptr) { const FInstancedActorsSettings& Settings = InstanceData->GetSettings<const FInstancedActorsSettings>(); const FVector::FReal ForcedDetailedLevelDistanceSquared = FMath::Square( #if WITH_INSTANCEDACTORS_DEBUG UE::Mass::Tweakables::DebugDetailedLevelDistanceOverride ? FVector::FReal(UE::Mass::Tweakables::DebugDetailedLevelDistanceOverride) : #endif Settings.DetailedRepresentationLODDistance ); // Calculates distance sqr from the viewer to the bounds of the InstancedActorManager who owns the FInstancedActorsDataSharedFragment const FBox WorldSpaceBounds = InstanceData->Bounds.TransformBy(InstanceData->GetManagerChecked().GetActorTransform()); FVector::FReal DistanceSquared = TNumericLimits<FVector::FReal>::Max(); for (const FViewerInfo& ViewerInfo : Viewers) { DistanceSquared = FMath::Min(DistanceSquared, ComputeSquaredDistanceFromBoxToPoint(WorldSpaceBounds.Min, WorldSpaceBounds.Max, ViewerInfo.Location)); if (DistanceSquared < ForcedDetailedLevelDistanceSquared) { // if it's inside the "inner circle" we don't need to continue calculating the distance. break; } } #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) // Only update cull distances when tweaking is enabled for runtime profiling & iteration if (UE::Mass::Tweakables::bUpdateLiveCullDistanceTweaking) { InstanceData->UpdateCullDistance(); } #endif // Calculates LOD for a given FInstancedActorsDataSharedFragment based on the distance from the viewer to its owner's bounds
					// NOTE (1): It's called bulk LOD because we're only comparing the viewer to the InstancedActorManager, and not to a specific instance inside it
					// NOTE (2): We're caching the scaled squared draw distance to the lowest LOD because the cvar could change const float ScaledForceLowLODDrawDistance = InstanceData->LowLODDrawDistance / StaticMeshLODDistanceScale; EInstancedActorsBulkLOD NewBulkLOD = EInstancedActorsBulkLOD::Off; if (DistanceSquared < ForcedDetailedLevelDistanceSquared) { NewBulkLOD = EInstancedActorsBulkLOD::Detailed; } else if (DistanceSquared < FMath::Square(ScaledForceLowLODDrawDistance)) { NewBulkLOD = EInstancedActorsBulkLOD::Medium; } else if (DistanceSquared < FMath::Square(InstanceData->MaxDrawDistance) || (InstanceData->MaxDrawDistance == 0.0f)) { NewBulkLOD = EInstancedActorsBulkLOD::Low; } check(NewBulkLOD != EInstancedActorsBulkLOD::MAX); // Updates the time at which the FInstancedActorsDataSharedFragment will tick depending on its bulk LOD value NextTickTime = CurrentTime + (DelayPerBulkLOD[(int)NewBulkLOD] * 0.95 + FMath::FRand() * 0.1); if (const bool bHasBulkLODChanged = (ManagerSharedFragment.BulkLOD != NewBulkLOD)) { // Decrements stats with current state, and then increments stats with the new one { AInstancedActorsManager::UpdateInstanceStats(InstanceData->NumInstances, ManagerSharedFragment.BulkLOD, false); ManagerSharedFragment.BulkLOD = NewBulkLOD; AInstancedActorsManager::UpdateInstanceStats(InstanceData->NumInstances, ManagerSharedFragment.BulkLOD, true); } // Toggles physics state for the IA's ISM depending on the new bulk LOD value.
						// If enabled = physics on, else = physics off.				
						if (UE::Mass::Tweakables::bControlPhysicsState && Settings.bControlPhysicsState)
						{
							if (NewBulkLOD == EInstancedActorsBulkLOD::Detailed)
							{
								InstanceData->ForEachVisualization(&UE::InstancedActors::EnablePhysicForVisualization);
							}
							else
							{
								InstanceData->ForEachVisualization(UE::InstancedActors::DisablePhysicForVisualization);
							}
						}
						{
							// Toggles visibility for the IA's ISM depending on the new bulk LOD value. // If enabled = use default visibility (probably on), else = physics off. if (NewBulkLOD != EInstancedActorsBulkLOD::Off) { const bool bForcedLowLOD = NewBulkLOD == EInstancedActorsBulkLOD::Low; InstanceData->ForEachVisualization([&bForcedLowLOD](uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization) { for (int32 ISMComponentIndex = 0; ISMComponentIndex < Visualization.ISMComponents.Num(); ++ISMComponentIndex) { check(Visualization.VisualizationDesc.ISMComponentDescriptors.IsValidIndex(ISMComponentIndex)); const FISMComponentDescriptor& ISMComponentDescriptor = Visualization.VisualizationDesc.ISMComponentDescriptors[ISMComponentIndex]; const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent = Visualization.ISMComponents[ISMComponentIndex]; ISMComponent->SetVisibility(ISMComponentDescriptor.bVisible); // Restore default visibility state ISMComponent->SetForcedLodModel(bForcedLowLOD ? 8 : 0); // 0 means forced LOD disabled, 8 means lowest because it's clamped		
									}
									return true;
								});
							}
							else
							{
								InstanceData->ForEachVisualization([](uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization)
								{
									for (const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent : Visualization.ISMComponents)
									{
										ISMComponent->SetVisibility(false);
									}
									return true;
								});
							}
						}
						// Toggles MassProcessors on/off depending on the bulk LOD, by pushing or removing tags that are used by those processor's queries. // NOTE: Forcibly updates the mass LOD to off or low when bulk LOD is smaller than Detailed if (ManagerSharedFragment.BulkLOD == EInstancedActorsBulkLOD::Detailed && InstanceData->CanHydrate()) { EntityManager.Defer().PushCommand<UE::InstancedActors::FEnableDetailedLODCommand>(InstanceData, EInstancedActorsBulkLOD::Detailed); } else { // Force given LOD for all the hosted entities EMassLOD::Type NewLOD = EMassLOD::Off; switch (ManagerSharedFragment.BulkLOD) { case EInstancedActorsBulkLOD::Detailed: ensureMsgf(InstanceData->CanHydrate() == false, TEXT("This case is only valid for non-hydrating instance, broken for %s"), *GetNameSafe(InstanceData->ActorClass)); NewLOD = EMassLOD::Low; break; case EInstancedActorsBulkLOD::Medium: // right now falling through since we don't have a medium-level visualization
							case EInstancedActorsBulkLOD::Low:
								NewLOD = EMassLOD::Low;
								break;
							default:
								NewLOD = EMassLOD::Off;
								break;
							}

							// Grabs entity collections from the entities stored by the fragment we're processing, so that we can process them as chunks TArray<FMassArchetypeEntityCollection> EntityCollections; UE::Mass::Utils::CreateEntityCollections(EntityManager, InstanceData->Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections); LODChangingEntityQuery->ForEachEntityChunkInCollections(EntityCollections, Context, [NewLOD](FMassExecutionContext& Context) { const TArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); for (FMassRepresentationLODFragment& LODFragment : RepresentationLODFragments) { LODFragment.LOD = NewLOD; } FMassRepresentationUpdateParams Params; Params.bTestCollisionAvailibilityForActorVisualization = false; UMassRepresentationProcessor::UpdateRepresentation(Context, Params); UMassStationaryISMSwitcherProcessor::ProcessContext(Context); }); // Removes a bunch of tags from all mass entities that belong to an InstancedActorsData, so that we don't spend MassProcessor time on them EntityManager.Defer().PushCommand<UE::InstancedActors::FEnableBatchLODCommand>(InstanceData, ManagerSharedFragment.BulkLOD); } } } return NextTickTime; };
405   Объявляет — TArray<UInstancedActorsSubsystem::FNextTickSharedFragment>& SortedSharedFragments = InstancedActorSubsystem->GetTickableSharedFragments();
406   Если (SortedSharedFragments.Num() > 0)
408     Цикл с условием — while (SortedSharedFragments.HeapTop().NextTickTime < CurrentTime)
410       Объявляет — UInstancedActorsSubsystem::FNextTickSharedFragment WrappedSharedFragment;
411       Вызывает SortedSharedFragments.HeapPop(WrappedSharedFragment, EAllowShrinking::No)
412       Объявляет — FInstancedActorsDataSharedFragment& ManagerSharedFragment = WrappedSharedFragment.SharedStruct.Get<FInstancedActorsDataSharedFragment>();
414       Записывает в ManagerSharedFragment.LastTickTime значение CurrentTime
415       Записывает в WrappedSharedFragment.NextTickTime значение ExecutionFunction(ManagerSharedFragment)
416       Вызывает SortedSharedFragments.HeapPush(MoveTemp(WrappedSharedFragment))
422   Объявляет — TArray<FInstancedActorsInstanceHandle> DirtyRepresentationInstances;
423   Вызывает InstancedActorSubsystem->PopAllDirtyRepresentationInstances(DirtyRepresentationInstances)
425   Если (DirtyRepresentationInstances.Num())
427     Объявляет — const bool bInvalidInstancedAllowed = (InstancedActorSubsystem->GetWorld() == nullptr) || (InstancedActorSubsystem->GetWorld()->GetNetMode() == NM_Client);
431     Объявляет — TMap<const FMassArchetypeHandle, TArray<FMassEntityHandle>> DirtyEntitiesByArchetype;
432     Перебор — for (const FInstancedActorsInstanceHandle& DirtyRepresentationInstance : DirtyRepresentationInstances)
436       Вызывает UE_CLOGF(!(DirtyRepresentationInstance.IsValid() || bInvalidInstancedAllowed), LogInstancedActors, Warning , "We only expect invalid instance handles on Client or when the InstancedActorSubsystem no longer has a valid outer UWorld.")
439       Если (DirtyRepresentationInstance.IsValid() // only the entities that are not "Detailed" require update, so we're filtering out accordingly && DirtyRepresentationInstance.GetInstanceActorDataChecked().GetBulkLOD() > EInstancedActorsBulkLOD::Detailed)
443         Объявляет — FMassEntityHandle DirtyEntity = DirtyRepresentationInstance.GetInstanceActorDataChecked().GetEntity(DirtyRepresentationInstance.GetInstanceIndex());
444         Если (EntityManager.IsEntityValid(DirtyEntity))
446           Объявляет — FMassArchetypeHandle EntityArchetype = EntityManager.GetArchetypeForEntityUnsafe(DirtyEntity);
447           Объявляет — TArray<FMassEntityHandle>& DirtyEntities = DirtyEntitiesByArchetype.FindOrAdd(EntityArchetype);
448           Вызывает DirtyEntities.Add(DirtyEntity)
453     Если (DirtyEntitiesByArchetype.Num())
456       Объявляет — TArray<FMassArchetypeEntityCollection> DirtyEntityCollections;
457       Перебор — for (TPair<const FMassArchetypeHandle, TArray<FMassEntityHandle>>& Pair : DirtyEntitiesByArchetype)
459         Вызывает DirtyEntityCollections.Add(FMassArchetypeEntityCollection(Pair.Key, Pair.Value, FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates))
463       Вызывает DirtyVisualizationEntityQuery.ForEachEntityChunkInCollections(DirtyEntityCollections, Context, [](FMassExecutionContext& Context) { // It's possible that we've only just switched to Non-Detailed this frame, the tag removal to prevent regular processing wouldn't have // occurred yet and we would have performed a representation update this frame already. if (!Context.DoesArchetypeHaveTag<FInstancedActorsVisualizationProcessorTag>()) { FMassRepresentationUpdateParams Params; Params.bTestCollisionAvailibilityForActorVisualization = false; UMassRepresentationProcessor::UpdateRepresentation(Context, Params); } if (!Context.DoesArchetypeHaveTag<FMassStationaryISMSwitcherProcessorTag>()) { UMassStationaryISMSwitcherProcessor::ProcessContext(Context); } })
```

<a id="sym-662511"></a>

## UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 233 · function

```
double UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202(FInstancedActorsDataSharedFragment& ManagerSharedFragment)
```

Лямбда AST с фрагментами · строки 233–403

```
229 Захват лямбды — [Viewers = MakeArrayView((const FViewerInfo*)&Viewers[0], Viewers.Num()), &EntityManager, &Context , LODChangingEntityQuery = &LODChangingEntityQuery, StaticMeshLODDistanceScale, CurrentTime , DelayPerBulkLOD = MakeArrayView((const double*)&DelayPerBulkLOD[0], (int)EInstancedActorsBulkLOD::MAX)]
234 Объявляет — double NextTickTime = CurrentTime + DelayPerBulkLOD[(int)EInstancedActorsBulkLOD::Off];
236 Объявляет — UInstancedActorsData* InstanceData = ManagerSharedFragment.InstanceData.Get();
237 Если (UE::InstancedActors::CVars::bFlagSharedFragmentInsteadOfNullify)
239   Если (ManagerSharedFragment.bInstancedActorsDataDespawnedEntities)
241     Записывает в InstanceData значение nullptr
245 Если (InstanceData != nullptr)
247   Объявляет — const FInstancedActorsSettings& Settings = InstanceData->GetSettings<const FInstancedActorsSettings>();
249   Объявляет — const FVector::FReal ForcedDetailedLevelDistanceSquared = FMath::Square( #if WITH_INSTANCEDACTORS_DEBUG UE::Mass::Tweakables::DebugDetailedLevelDistanceOverride ? FVector::FReal(UE::Mass::Tweakables::DebugDetailedLevelDistanceOverride) : #endif Settings.DetailedRepresentationLODDistance );
257   Объявляет — const FBox WorldSpaceBounds = InstanceData->Bounds.TransformBy(InstanceData->GetManagerChecked().GetActorTransform());
258   Объявляет — FVector::FReal DistanceSquared = TNumericLimits<FVector::FReal>::Max();
260   Перебор — for (const FViewerInfo& ViewerInfo : Viewers)
262     Записывает в DistanceSquared значение FMath::Min(DistanceSquared, ComputeSquaredDistanceFromBoxToPoint(WorldSpaceBounds.Min, WorldSpaceBounds.Max, ViewerInfo.Location))
263     Если (DistanceSquared < ForcedDetailedLevelDistanceSquared)
266       Выходит из ближайшего цикла или switch — break;
270   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
272     Если (UE::Mass::Tweakables::bUpdateLiveCullDistanceTweaking)
274       Вызывает InstanceData->UpdateCullDistance()
281   Объявляет — const float ScaledForceLowLODDrawDistance = InstanceData->LowLODDrawDistance / StaticMeshLODDistanceScale;
282   Объявляет — EInstancedActorsBulkLOD NewBulkLOD = EInstancedActorsBulkLOD::Off;
283   Если (DistanceSquared < ForcedDetailedLevelDistanceSquared)
285     Записывает в NewBulkLOD значение EInstancedActorsBulkLOD::Detailed
287   Иначе
287     Если (DistanceSquared < FMath::Square(ScaledForceLowLODDrawDistance))
289       Записывает в NewBulkLOD значение EInstancedActorsBulkLOD::Medium
291     Иначе
291       Если (DistanceSquared < FMath::Square(InstanceData->MaxDrawDistance) || (InstanceData->MaxDrawDistance == 0.0f))
293         Записывает в NewBulkLOD значение EInstancedActorsBulkLOD::Low
296   Вызывает check(NewBulkLOD != EInstancedActorsBulkLOD::MAX)
298   Записывает в NextTickTime значение CurrentTime + (DelayPerBulkLOD[(int)NewBulkLOD] * 0.95 + FMath::FRand() * 0.1)
300   Если (const bool bHasBulkLODChanged = (ManagerSharedFragment.BulkLOD != NewBulkLOD))
304     Вызывает AInstancedActorsManager::UpdateInstanceStats(InstanceData->NumInstances, ManagerSharedFragment.BulkLOD, false)
305     Записывает в ManagerSharedFragment.BulkLOD значение NewBulkLOD
306     Вызывает AInstancedActorsManager::UpdateInstanceStats(InstanceData->NumInstances, ManagerSharedFragment.BulkLOD, true)
310     Если (UE::Mass::Tweakables::bControlPhysicsState && Settings.bControlPhysicsState)
312       Если (NewBulkLOD == EInstancedActorsBulkLOD::Detailed)
314         Вызывает InstanceData->ForEachVisualization(&UE::InstancedActors::EnablePhysicForVisualization)
316       Иначе
318         Вызывает InstanceData->ForEachVisualization(UE::InstancedActors::DisablePhysicForVisualization)
324     Если (NewBulkLOD != EInstancedActorsBulkLOD::Off)
326       Объявляет — const bool bForcedLowLOD = NewBulkLOD == EInstancedActorsBulkLOD::Low;
327       Вызывает InstanceData->ForEachVisualization([&bForcedLowLOD](uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization) { for (int32 ISMComponentIndex = 0; ISMComponentIndex < Visualization.ISMComponents.Num(); ++ISMComponentIndex) { check(Visualization.VisualizationDesc.ISMComponentDescriptors.IsValidIndex(ISMComponentIndex)); const FISMComponentDescriptor& ISMComponentDescriptor = Visualization.VisualizationDesc.ISMComponentDescriptors[ISMComponentIndex]; const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent = Visualization.ISMComponents[ISMComponentIndex]; ISMComponent->SetVisibility(ISMComponentDescriptor.bVisible); // Restore default visibility state ISMComponent->SetForcedLodModel(bForcedLowLOD ? 8 : 0); // 0 means forced LOD disabled, 8 means lowest because it's clamped } return true; })
341     Иначе
343       Вызывает InstanceData->ForEachVisualization([](uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization) { for (const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent : Visualization.ISMComponents) { ISMComponent->SetVisibility(false); } return true; })
355     Если (ManagerSharedFragment.BulkLOD == EInstancedActorsBulkLOD::Detailed && InstanceData->CanHydrate())
357       Вызывает EntityManager.Defer().PushCommand<UE::InstancedActors::FEnableDetailedLODCommand>(InstanceData, EInstancedActorsBulkLOD::Detailed)
359     Иначе
362       Объявляет — EMassLOD::Type NewLOD = EMassLOD::Off;
363       Выбор ветви — switch (ManagerSharedFragment.BulkLOD)
365         Ветка EInstancedActorsBulkLOD::Detailed
366           Вызывает ensureMsgf(InstanceData->CanHydrate() == false, TEXT("This case is only valid for non-hydrating instance, broken for %s"), *GetNameSafe(InstanceData->ActorClass))
367           Записывает в NewLOD значение EMassLOD::Low
368           Выходит из ближайшего цикла или switch — break;
369         Ветка EInstancedActorsBulkLOD::Medium
370         Ветка EInstancedActorsBulkLOD::Low
371           Записывает в NewLOD значение EMassLOD::Low
372           Выходит из ближайшего цикла или switch — break;
373         Ветка default
374           Записывает в NewLOD значение EMassLOD::Off
375           Выходит из ближайшего цикла или switch — break;
379       Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
380       Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, InstanceData->Entities, FMassArchetypeEntityCollection::NoDuplicates, EntityCollections)
382       Вызывает LODChangingEntityQuery->ForEachEntityChunkInCollections(EntityCollections, Context, [NewLOD](FMassExecutionContext& Context) { const TArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetMutableFragmentView<FMassRepresentationLODFragment>(); for (FMassRepresentationLODFragment& LODFragment : RepresentationLODFragments) { LODFragment.LOD = NewLOD; } FMassRepresentationUpdateParams Params; Params.bTestCollisionAvailibilityForActorVisualization = false; UMassRepresentationProcessor::UpdateRepresentation(Context, Params); UMassStationaryISMSwitcherProcessor::ProcessContext(Context); })
397       Вызывает EntityManager.Defer().PushCommand<UE::InstancedActors::FEnableBatchLODCommand>(InstanceData, ManagerSharedFragment.BulkLOD)
402 Возвращает NextTickTime
```

<a id="sym-662512"></a>

## UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202::__anon537b6c800302

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 328 · function

```
UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202::__anon537b6c800302(uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization)
```

Лямбда AST · строки 328–339

```
327 Захват лямбды — [&bForcedLowLOD]
329 Цикл — for (int32 ISMComponentIndex = 0; ISMComponentIndex < Visualization.ISMComponents.Num(); ++ISMComponentIndex)
331   Вызывает check(Visualization.VisualizationDesc.ISMComponentDescriptors.IsValidIndex(ISMComponentIndex))
332   Объявляет — const FISMComponentDescriptor& ISMComponentDescriptor = Visualization.VisualizationDesc.ISMComponentDescriptors[ISMComponentIndex];
333   Объявляет — const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent = Visualization.ISMComponents[ISMComponentIndex];
335   Вызывает ISMComponent->SetVisibility(ISMComponentDescriptor.bVisible)
336   Вызывает ISMComponent->SetForcedLodModel(bForcedLowLOD ? 8 : 0)
338 Возвращает true
```

<a id="sym-662513"></a>

## UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202::__anon537b6c800402

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 344 · function

```
UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202::__anon537b6c800402(uint8 VisualizationIndex, const FInstancedActorsVisualizationInfo& Visualization)
```

Лямбда AST · строки 344–350

```
343 Захват лямбды — []
345 Перебор — for (const TObjectPtr<UInstancedStaticMeshComponent>& ISMComponent : Visualization.ISMComponents)
347   Вызывает ISMComponent->SetVisibility(false)
349 Возвращает true
```

<a id="sym-662514"></a>

## UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202::__anon537b6c800502

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 383 · function

```
UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800202::__anon537b6c800502(FMassExecutionContext& Context)
```

Лямбда AST · строки 383–394

```
382 Захват лямбды — [NewLOD]
384 Объявляет — const TArrayView<FMassRepresentationLODFragment> RepresentationLODFragments = Context.GetMutableFragmentView<FMassRepresentationLODFragment>();
385 Перебор — for (FMassRepresentationLODFragment& LODFragment : RepresentationLODFragments)
387   Записывает в LODFragment.LOD значение NewLOD
390 Объявляет — FMassRepresentationUpdateParams Params;
391 Записывает в Params.bTestCollisionAvailibilityForActorVisualization значение false
392 Вызывает UMassRepresentationProcessor::UpdateRepresentation(Context, Params)
393 Вызывает UMassStationaryISMSwitcherProcessor::ProcessContext(Context)
```

<a id="sym-662515"></a>

## UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800602

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsStationaryLODBatchProcessor.cpp, строка 464 · function

```
UInstancedActorsStationaryLODBatchProcessor::Execute::__anon537b6c800602(FMassExecutionContext& Context)
```

Лямбда AST · строки 464–477

```
463 Захват лямбды — []
467 Если (!Context.DoesArchetypeHaveTag<FInstancedActorsVisualizationProcessorTag>())
469   Объявляет — FMassRepresentationUpdateParams Params;
470   Записывает в Params.bTestCollisionAvailibilityForActorVisualization значение false
471   Вызывает UMassRepresentationProcessor::UpdateRepresentation(Context, Params)
473 Если (!Context.DoesArchetypeHaveTag<FMassStationaryISMSwitcherProcessorTag>())
475   Вызывает UMassStationaryISMSwitcherProcessor::ProcessContext(Context)
```

<a id="sym-662516"></a>

## UInstancedActorsSubsystem::UInstancedActorsSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 94 · function

```
UInstancedActorsSubsystem::UInstancedActorsSubsystem()
```

AST · строки 94–98

```
96 Записывает в SettingsType значение FInstancedActorsSettings::StaticStruct()
97 Записывает в InstancedActorsManagerClass значение AInstancedActorsManager::StaticClass()
```

<a id="sym-662517"></a>

## UInstancedActorsSubsystem::Get

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 100 · function

```
UInstancedActorsSubsystem * UInstancedActorsSubsystem::Get(UObject * WorldContextObject)
```

AST · строки 100–108

```
102 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
104   Возвращает UE::InstancedActors::Utils::GetInstancedActorsSubsystem(*World)
107 Возвращает nullptr
```

<a id="sym-662518"></a>

## UInstancedActorsSubsystem::GetChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 110 · function

```
UInstancedActorsSubsystem & UInstancedActorsSubsystem::GetChecked(UObject * WorldContextObject)
```

Границы Ctags · строки 110–117

```
112 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::Assert);
113 Вызывает check(World)
114 Объявляет — UInstancedActorsSubsystem* Subsystem = UE::InstancedActors::Utils::GetInstancedActorsSubsystem(*World);
115 Вызывает check(Subsystem)
116 Возвращает *Subsystem
```

<a id="sym-662519"></a>

## UInstancedActorsSubsystem::ShouldCreateSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 119 · function

```
bool UInstancedActorsSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 119–141

```
121 Если (Super::ShouldCreateSubsystem(Outer) && Outer)
123   Если (UWorld* World = Outer->GetWorld())
125     Ветка препроцессора — #if WITH_EDITOR
129       Если (GEditor && GEditor->IsPlayingSessionInEditor() && World->WorldType == EWorldType::Editor)
131         Возвращает false
137     Возвращает World->GetSubsystemBase(GetClass()) == nullptr
140 Возвращает false
```

<a id="sym-662520"></a>

## UInstancedActorsSubsystem::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 143 · function

```
void UInstancedActorsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST с фрагментами · строки 143–210

```
145 Вызывает Super::Initialize(Collection)
147 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedActorsSubsystem Initialize)
147 Операция — ;
149 Записывает в ActorPartitionSubsystem значение Collection.InitializeDependency<UActorPartitionSubsystem>()
151 Записывает в DataRegistrySubsystem значение UDataRegistrySubsystem::Get()
152 Вызывает check(IsValid(DataRegistrySubsystem))
154 Записывает в ProjectSettings значение GetDefault<UInstancedActorsProjectSettings>()
155 Вызывает check(IsValid(ProjectSettings))
157 Записывает в ManagersHashGrid значение FManagersHashGridType(InstancedActorsCVars::ManagerHashGridSize)
158 Записывает в ModifierVolumesHashGrid значение FModifierVolumesHashGridType(InstancedActorsCVars::ModifierVolumeHashGridSize)
160 Ветка препроцессора — #if WITH_EDITOR
161   Вызывает InstancedActorsCVars::CVarRefreshSettings.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateUObject(this, &UInstancedActorsSubsystem::HandleRefreshSettings))
164 Объявляет — UWorld* World = GetWorld();
165 Вызывает check(World)
167 Объявляет — UMassEntitySubsystem* EntitySubsystem = Collection.InitializeDependency<UMassEntitySubsystem>();
168 Вызывает check(EntitySubsystem)
169 Записывает в EntityManager значение EntitySubsystem->GetMutableEntityManager().AsShared()
179 Цикл — for (TActorIterator<AInstancedActorsModifierVolume> ModifierVolumeIt(World); ModifierVolumeIt; ++ModifierVolumeIt)
181   Объявляет — AInstancedActorsModifierVolume* ModifierVolume = *ModifierVolumeIt;
182   Вызывает check(ModifierVolumeIt)
184   Вызывает AddModifierVolume(*ModifierVolume->GetModifierVolumeComponent())
188 Цикл — for (TActorIterator<AInstancedActorsManager> ManagerIt(World); ManagerIt; ++ManagerIt)
190   Объявляет — AInstancedActorsManager* Manager = *ManagerIt;
191   Вызывает check(Manager)
193   Если (Manager->HasActorBegunPlay())
195     Вызывает AddManager(*Manager)
200 Объявляет — const UMassLODSubsystem* LODSubsystem = Collection.InitializeDependency<UMassLODSubsystem>();
201 Если (ensureMsgf(LODSubsystem, TEXT("InstancedActors require MassLODSubsystem's existence to function properly")))
203   Вызывает UE_CLOGF(LODSubsystem->IsUsingPlayerPawnLocationInsteadOfCamera() == false , LogInstancedActors, Log, "Using Player's camera location for instanced actors LOD calculations - this can skew the LOD calculations in non-FPP games.")
209 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(EntityManager.ToSharedRef(), GetClass(), UE::Mass::FSubsystemTypeTraits::Make<UInstancedActorsSubsystem>())
```

<a id="sym-662521"></a>

## UInstancedActorsSubsystem::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 212 · function

```
void UInstancedActorsSubsystem::Deinitialize()
```

AST с фрагментами · строки 212–229

```
214 Ветка препроцессора — #if WITH_EDITOR
215   Вызывает InstancedActorsCVars::CVarRefreshSettings.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate())
218 Вызывает Super::Deinitialize()
220 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedActorsSubsystem Deinitialize)
220 Операция — ;
222 Вызывает EntityManager.Reset()
223 Вызывает ExemplarActors.Reset()
225 Если (IsValid(ExemplarActorWorld))
227   Вызывает ExemplarActorWorld->DestroyWorld(/*bInformEngineOfWorld*/false)
```

<a id="sym-662522"></a>

## UInstancedActorsSubsystem::Tick

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 231 · function

```
void UInstancedActorsSubsystem::Tick(float DeltaTime)
```

Передаёт управление ExecutePendingDeferredSpawnEntitiesRequests с аргументами /*StopAfterSeconds*/InstancedActorsCVars::MaxDeferSpawnEntitiesTimePerTick. Сам вызов записан как отдельная инструкция.

AST · строки 231–235

```
234 Вызывает ExecutePendingDeferredSpawnEntitiesRequests(/*StopAfterSeconds*/InstancedActorsCVars::MaxDeferSpawnEntitiesTimePerTick)
```

<a id="sym-662523"></a>

## UInstancedActorsSubsystem::GetStatId

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 237 · function

```
TStatId UInstancedActorsSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UInstancedActorsSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UInstancedActorsSubsystem, STATGROUP_Tickables)
```

<a id="sym-662524"></a>

## UInstancedActorsSubsystem::AddManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 242 · function

```
FInstancedActorsManagerHandle UInstancedActorsSubsystem::AddManager(AInstancedActorsManager & Manager)
```

AST · строки 242–270

```
244 Объявляет — FInstancedActorsManagerHandle ManagerHandle;
245 Объявляет — const FBox ManagerBounds = Manager.GetInstanceBounds();
247 Если (ensureMsgf(Algo::Find(Managers, &Manager) == nullptr, TEXT("A given Manager instance is not expected to be added twice")))
249   Записывает в ManagerHandle значение Managers.Add(&Manager)
250   Вызывает ManagersHashGrid.Add(ManagerHandle, ManagerBounds)
252   Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
254     Вызывает DebugManagerBounds.Add(&Manager, ManagerBounds)
261   Вызывает Manager.OnAddedToSubsystem(*this, ManagerHandle)
263 Иначе
265   Записывает в ManagerHandle значение Manager.GetManagerHandle()
266   Вызывает checkf(ManagerHandle.IsValid(), TEXT("If a given Manager has already been registered we expect it to host a valid ManagerHandle"))
269 Возвращает ManagerHandle
```

<a id="sym-662525"></a>

## UInstancedActorsSubsystem::RemoveManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 272 · function

```
void UInstancedActorsSubsystem::RemoveManager(const FInstancedActorsManagerHandle ManagerHandle)
```

AST · строки 272–297

```
274 Если (ensureMsgf(Managers.IsValidIndex(ManagerHandle.GetManagerID()), TEXT("Attempting to remove unknown manager (%d)"), ManagerHandle.GetManagerID()))
276   Вызывает CancelDeferredSpawnEntitiesRequest(ManagerHandle)
278   Объявляет — AInstancedActorsManager* Manager = Managers[ManagerHandle.GetManagerID()].Get();
279   Если (ensureMsgf(Manager != nullptr, TEXT("Attempting to remove invalid manager")))
282     Объявляет — const FBox ManagerBounds = Manager->GetInstanceBounds();
284     Вызывает Managers.RemoveAt(ManagerHandle.GetManagerID())
286     Вызывает ManagersHashGrid.Remove(ManagerHandle.GetManagerID(), ManagerBounds)
288     Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
291       Объявляет — FBox OldManagerBounds;
292       Вызывает DebugManagerBounds.RemoveAndCopyValue(Manager, OldManagerBounds)
293       Вызывает ensureMsgf(ManagerBounds.Equals(OldManagerBounds), TEXT("Instanced Actor Manager (%s) has unexpectedly changed bounds (now: %s) since initial registration (was: %s). Movable managers are not supported"), *Manager->GetPathName(), *ManagerBounds.ToString(), *OldManagerBounds.ToString())
```

<a id="sym-662526"></a>

## UInstancedActorsSubsystem::RequestDeferredSpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 299 · function

```
void UInstancedActorsSubsystem::RequestDeferredSpawnEntities(FInstancedActorsManagerHandle ManagerHandle)
```

AST · строки 299–305

```
301 Если (ensureMsgf(Managers.IsValidIndex(ManagerHandle.GetManagerID()), TEXT("Attempting to request deferred spawn entities for unknown manager (%d)"), ManagerHandle.GetManagerID()))
303   Вызывает PendingManagersToSpawnEntities.Add(ManagerHandle)
```

<a id="sym-662527"></a>

## UInstancedActorsSubsystem::CancelDeferredSpawnEntitiesRequest

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 307 · function

```
bool UInstancedActorsSubsystem::CancelDeferredSpawnEntitiesRequest(FInstancedActorsManagerHandle ManagerHandle)
```

AST · строки 307–311

```
309 Объявляет — int32 NumRemoved = PendingManagersToSpawnEntities.Remove(ManagerHandle);
310 Возвращает NumRemoved > 0
```

<a id="sym-662528"></a>

## UInstancedActorsSubsystem::ExecutePendingDeferredSpawnEntitiesRequests

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 313 · function

```
bool UInstancedActorsSubsystem::ExecutePendingDeferredSpawnEntitiesRequests(double StopAfterSeconds)
```

AST · строки 313–351

```
315 Если (PendingManagersToSpawnEntities.IsEmpty())
317   Возвращает true
320 Объявляет — const double TimeAllowedEnd = FMath::IsFinite(StopAfterSeconds) ? FPlatformTime::Seconds() + StopAfterSeconds : INFINITY;
323 Объявляет — int32 PendingRequestIndex = 0;
324 Цикл — for (; PendingRequestIndex < PendingManagersToSpawnEntities.Num(); ++PendingRequestIndex)
326   Объявляет — const FInstancedActorsManagerHandle& ManagerHandle = PendingManagersToSpawnEntities[PendingRequestIndex];
327   Если (ensureMsgf(Managers.IsValidIndex(ManagerHandle.GetManagerID()), TEXT("Attempting to perform deferred entity spawn for unknown manager (%d)"), ManagerHandle.GetManagerID()))
329     Объявляет — AInstancedActorsManager* Manager = Managers[ManagerHandle.GetManagerID()].Get();
330     Если (ensureMsgf(IsValid(Manager), TEXT("Attempting to perform deferred entity spawn for invalid manager (%d)"), ManagerHandle.GetManagerID()))
332       Вызывает Manager->InitializeModifyAndSpawnEntities()
337   Если (FPlatformTime::Seconds() >= TimeAllowedEnd)
339     Операция — ++PendingRequestIndex
340     Выходит из ближайшего цикла или switch — break;
345 Объявляет — const int32 NumProcessedRequests = PendingRequestIndex;
346 Вызывает PendingManagersToSpawnEntities.RemoveAt(0, NumProcessedRequests)
348 Объявляет — const bool bExecutedAllPending = PendingManagersToSpawnEntities.IsEmpty();
349 Вызывает UE_CLOGF(!bExecutedAllPending, LogInstancedActors, Verbose, "UInstancedActorsSubsystem deferring %d remaining spawn entities requests to next frame", PendingManagersToSpawnEntities.Num())
350 Возвращает bExecutedAllPending
```

<a id="sym-662529"></a>

## UInstancedActorsSubsystem::HasPendingDeferredSpawnEntitiesRequests

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 353 · function

```
bool UInstancedActorsSubsystem::HasPendingDeferredSpawnEntitiesRequests() const
```

AST · строки 353–356

```
355 Возвращает !PendingManagersToSpawnEntities.IsEmpty()
```

<a id="sym-662530"></a>

## UInstancedActorsSubsystem::AddModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 358 · function

```
FInstancedActorsModifierVolumeHandle UInstancedActorsSubsystem::AddModifierVolume(UInstancedActorsModifierVolumeComponent & ModifierVolume)
```

AST · строки 358–379

```
360 Объявляет — const FBox ModifierVolumeBounds = ModifierVolume.Bounds.GetBox();
362 Объявляет — const int32 ModifierVolumeID = ModifierVolumes.Add(&ModifierVolume);
364 Объявляет — FInstancedActorsModifierVolumeHandle ModifierVolumeHandle = ModifierVolumeID;
365 Вызывает ModifierVolumesHashGrid.Add(ModifierVolumeHandle, ModifierVolumeBounds)
367 Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
369   Вызывает DebugModifierVolumeBounds.Add(&ModifierVolume, ModifierVolumeBounds)
376 Вызывает ModifierVolume.OnAddedToSubsystem(*this, ModifierVolumeHandle)
378 Возвращает ModifierVolumeHandle
```

<a id="sym-662531"></a>

## UInstancedActorsSubsystem::RemoveModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 381 · function

```
void UInstancedActorsSubsystem::RemoveModifierVolume(const FInstancedActorsModifierVolumeHandle ModifierVolumeHandle)
```

AST · строки 381–403

```
383 Если (ensureMsgf(ModifierVolumes.IsValidIndex(ModifierVolumeHandle.GetModifierVolumeID()), TEXT("Attempting to remove unknown modifier volume (%d)"), ModifierVolumeHandle.GetModifierVolumeID()))
385   Объявляет — UInstancedActorsModifierVolumeComponent* ModifierVolume = ModifierVolumes[ModifierVolumeHandle.GetModifierVolumeID()].Get();
386   Если (ensureMsgf(ModifierVolume != nullptr, TEXT("Attempting to remove invalid modifier volume")))
388     Объявляет — const FBox ModifierVolumeBounds = ModifierVolume->Bounds.GetBox();
390     Вызывает ModifierVolumes.RemoveAt(ModifierVolumeHandle.GetModifierVolumeID())
392     Вызывает ModifierVolumesHashGrid.Remove(ModifierVolumeHandle.GetModifierVolumeID(), ModifierVolumeBounds)
394     Ветка препроцессора — #if WITH_INSTANCEDACTORS_DEBUG
397       Объявляет — FBox OldModifierVolumeBounds;
398       Вызывает DebugModifierVolumeBounds.RemoveAndCopyValue(ModifierVolume, OldModifierVolumeBounds)
399       Вызывает ensureMsgf(ModifierVolumeBounds.Equals(OldModifierVolumeBounds), TEXT("Instanced Actor Modifier Volume (%s) has unexpectedly changed bounds (now: %s) since initial registration (was: %s). Movable modifier volumes are not supported"), *ModifierVolume->GetReadableName(), *ModifierVolumeBounds.ToString(), *OldModifierVolumeBounds.ToString())
```

<a id="sym-662532"></a>

## UInstancedActorsSubsystem::InstanceActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 406 · function

```
FInstancedActorsInstanceHandle UInstancedActorsSubsystem::InstanceActor(TSubclassOf<AActor> ActorClass,FTransform InstanceTransform,ULevel * Level,const FGameplayTagContainer & AdditionalInstanceTags)
```

Возвращает результат InstanceActor с аргументами ActorClass, InstanceTransform, Level, AdditionalInstanceTags, InstancedActorsManagerClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает InstanceActor(ActorClass, InstanceTransform, Level, AdditionalInstanceTags, InstancedActorsManagerClass)
```

<a id="sym-662533"></a>

## UInstancedActorsSubsystem::InstanceActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 411 · function

```
FInstancedActorsInstanceHandle UInstancedActorsSubsystem::InstanceActor(TSubclassOf<AActor> ActorClass,FTransform InstanceTransform,ULevel * Level,const FGameplayTagContainer & AdditionalInstanceTags,TSubclassOf<AInstancedActorsManager> ManagerClass)
```

AST · строки 411–539

```
413 Если (!ensureMsgf(Level, TEXT("Expecting a valid Level. Received nullptr.")))
415   Возвращает FInstancedActorsInstanceHandle()
418 Объявляет — UWorld* World = Level->GetWorld();
419 Если (!ensureMsgf(!World->IsGameWorld(), TEXT("Instanced Actors doesn't yet support runtime addition of instances. Skipping instance creation")))
421   Возвращает FInstancedActorsInstanceHandle()
423 Иначе
423   Если (!ensureMsgf(ActorClass, TEXT("Expecting a valid ActorClass. Received None.")))
425     Возвращает FInstancedActorsInstanceHandle()
428 Если (!ManagerClass)
430   Если (!ensureMsgf(InstancedActorsManagerClass, TEXT("%hs called with ManagerClass being None and default InstancedActorsManagerClass not being set"), __FUNCTION__))
432     Возвращает FInstancedActorsInstanceHandle()
434   Записывает в ManagerClass значение InstancedActorsManagerClass
438 Если (InstancedActorsCVars::EditorEnforceActorClassSettingsPresence > 0)
440   Объявляет — const bool bFoundClassSettings = DoesActorClassHaveRegisteredSettings(ActorClass);
441   Если (!bFoundClassSettings)
443     Объявляет — FMessageLog MessageLog("InstancedActors");
444     Выбор ветви — switch (InstancedActorsCVars::EditorEnforceActorClassSettingsPresence)
447       Ветка 1
449         Вызывает MessageLog.AddMessage( FTokenizedMessage::Create(EMessageSeverity::Warning) ->AddToken(FUObjectToken::Create(ActorClass)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedActors", "CantInstanceClassWarning", "doesn't have a matching class or super class entry in the ActorClassSettingsRegistry."))) )
455         Вызывает MessageLog.Open(EMessageSeverity::Warning)
457         Выходит из ближайшего цикла или switch — break;
461       Ветка 2
462       Ветка 3
464         Вызывает MessageLog.AddMessage( FTokenizedMessage::Create(EMessageSeverity::Error) ->AddToken(FUObjectToken::Create(ActorClass)) ->AddToken(FTextToken::Create(NSLOCTEXT("InstancedActors", "CantInstanceClassError", "doesn't have a matching class or super class entry in the ActorClassSettingsRegistry, skipping instance of 'unknown' type."))) )
470         Если (InstancedActorsCVars::EditorEnforceActorClassSettingsPresence >= 3)
472           Вызывает ensureMsgf(bFoundClassSettings, TEXT("No instanced InstancedActorsClassSettings entry found in ActorClassSettingsRegistry for %s or it's super classes, skipping instance of 'unknown' type."), *ActorClass->GetPathName())
475         Вызывает MessageLog.Open(EMessageSeverity::Warning)
477         Возвращает FInstancedActorsInstanceHandle()
487 Объявляет — const uint32 ManagerGridSize = ManagerClass.GetDefaultObject()->GetDefaultGridSize(Level->GetWorld());
488 Объявляет — const UActorPartitionSubsystem::FCellCoord CellCoord = UActorPartitionSubsystem::FCellCoord::GetCellCoord(InstanceTransform.GetTranslation(), Level, ManagerGridSize);
489 Объявляет — FVector CellCenter(ForceInitToZero);
492 Объявляет — const bool bIsPartitionedLevel = (Level->GetWorldPartitionRuntimeCell() != nullptr);
493 Объявляет — const bool bIsPartitionedWorld = bIsPartitionedLevel || Level->GetWorld()->IsPartitionedWorld();
494 Если (bIsPartitionedWorld)
496   Объявляет — FBox CellBounds = UActorPartitionSubsystem::FCellCoord::GetCellBounds(CellCoord, ManagerGridSize);
497   Записывает в CellCenter значение CellBounds.GetCenter()
501 Объявляет — FSharedStruct SharedSettings = GetOrCompileSettingsForActorClass(ActorClass);
502 Объявляет — const FInstancedActorsSettings& Settings = SharedSettings.Get<FInstancedActorsSettings>();
507 Объявляет — FName ManagerGrid = Settings.bOverride_OverrideWorldPartitionGrid ? Settings.OverrideWorldPartitionGrid : NAME_None;
511 Объявляет — FArchiveMD5 ArMD5;
512 Операция — ArMD5 << ManagerGrid
513 Объявляет — const FGuid ManagerGuid = bIsPartitionedWorld ? ArMD5.GetGuidFromHash() : FGuid();
515 Если (ensure(ActorPartitionSubsystem))
518   Объявляет — APartitionActor* PartitionActor = ActorPartitionSubsystem->GetActor(ManagerClass, CellCoord, /*bInCreate*/true, /*InGuid*/ManagerGuid, /*InGridSize*/ManagerGridSize, /*bInBoundsSearch*/true, /*InActorCreated*/[&bIsPartitionedWorld, &CellCenter, &ManagerGrid, &ManagerGuid](APartitionActor* NewPartitionActor) { AInstancedActorsManager* NewManager = CastChecked<AInstancedActorsManager>(NewPartitionActor); if (bIsPartitionedWorld) { NewManager->SetRuntimeGrid(ManagerGrid); NewManager->SetGridGuid(ManagerGuid); } NewManager->SetActorLocation(CellCenter); });
529   Если (ensureMsgf(IsValid(PartitionActor), TEXT("Failed spawning AInstancedActorsManager using UActorPartitionSubsystem::GetActor(bInCreate=true) to add instance to")))
531     Объявляет — AInstancedActorsManager* Manager = CastChecked<AInstancedActorsManager>(PartitionActor);
534     Возвращает Manager->AddActorInstance(ActorClass, InstanceTransform, /*bWorldSpace*/true, AdditionalInstanceTags)
538 Возвращает FInstancedActorsInstanceHandle()
```

<a id="sym-662534"></a>

## UInstancedActorsSubsystem::InstanceActor::__anon8f900c800102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 520 · function

```
UInstancedActorsSubsystem::InstanceActor::__anon8f900c800102(APartitionActor* NewPartitionActor)
```

Лямбда AST · строки 520–528

```
519 Захват лямбды — [&bIsPartitionedWorld, &CellCenter, &ManagerGrid, &ManagerGuid]
521 Объявляет — AInstancedActorsManager* NewManager = CastChecked<AInstancedActorsManager>(NewPartitionActor);
522 Если (bIsPartitionedWorld)
524   Вызывает NewManager->SetRuntimeGrid(ManagerGrid)
525   Вызывает NewManager->SetGridGuid(ManagerGuid)
527 Вызывает NewManager->SetActorLocation(CellCenter)
```

<a id="sym-662535"></a>

## UInstancedActorsSubsystem::RemoveActorInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 541 · function

```
bool UInstancedActorsSubsystem::RemoveActorInstance(const FInstancedActorsInstanceHandle & InstanceHandle,bool bDestroyManagerIfEmpty)
```

AST · строки 541–559

```
543 Объявляет — AInstancedActorsManager* Manager = InstanceHandle.GetManager();
544 Если (ensure(IsValid(Manager)))
546   Объявляет — bool bRemoved = Manager->RemoveActorInstance(InstanceHandle);
547   Если (bRemoved)
549     Если (bDestroyManagerIfEmpty && !Manager->HasAnyValidInstances())
551       Вызывает Manager->Destroy()
554     Возвращает true
558 Возвращает false
```

<a id="sym-662536"></a>

## UInstancedActorsSubsystem::ForEachManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 562 · function

```
void UInstancedActorsSubsystem::ForEachManager(const FBox & QueryBounds,TFunctionRef<bool (AInstancedActorsManager &)> InOperation,TSubclassOf<AInstancedActorsManager> ManagerClass) const
```

AST · строки 562–585

```
565 Объявляет — TArray<FInstancedActorsManagerHandle> OverlappedManagerHandles;
566 Вызывает ManagersHashGrid.Query(QueryBounds, OverlappedManagerHandles)
568 Перебор — for (const FInstancedActorsManagerHandle ManagerHandle : OverlappedManagerHandles)
570   Объявляет — const TWeakObjectPtr<AInstancedActorsManager>& Manager = Managers[ManagerHandle.GetManagerID()];
571   Если (Manager.IsValid())
574     Если (Manager->GetInstanceBounds().Intersect(QueryBounds))
577       Объявляет — const bool bContinue = InOperation(*Manager);
578       Если (!bContinue)
580         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-662537"></a>

## UInstancedActorsSubsystem::ForEachModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 587 · function

```
void UInstancedActorsSubsystem::ForEachModifierVolume(const FBox & QueryBounds,TFunctionRef<bool (UInstancedActorsModifierVolumeComponent &)> InOperation) const
```

AST · строки 587–610

```
590 Объявляет — TArray<FInstancedActorsModifierVolumeHandle> OverlappedModifierVolumeHandles;
591 Вызывает ModifierVolumesHashGrid.Query(QueryBounds, OverlappedModifierVolumeHandles)
593 Перебор — for (const FInstancedActorsModifierVolumeHandle ModifierVolumeHandle : OverlappedModifierVolumeHandles)
595   Объявляет — const TWeakObjectPtr<UInstancedActorsModifierVolumeComponent>& ModifierVolume = ModifierVolumes[ModifierVolumeHandle.GetModifierVolumeID()];
596   Если (ModifierVolume.IsValid())
599     Если (ModifierVolume->Bounds.GetBox().Intersect(QueryBounds))
602       Объявляет — const bool bContinue = InOperation(*ModifierVolume);
603       Если (!bContinue)
605         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-662538"></a>

## UInstancedActorsSubsystem::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 612 · function

```
void UInstancedActorsSubsystem::ForEachInstance(const FBox & QueryBounds,TFunctionRef<bool (const FInstancedActorsInstanceHandle &,const FTransform &,FInstancedActorsIterationContext &)> InOperation) const
```

AST · строки 612–619

```
614 Вызывает ForEachManager(QueryBounds, [&QueryBounds, &InOperation](AInstancedActorsManager& Manager) { bool bContinue = Manager.ForEachInstance(QueryBounds, InOperation); return bContinue; })
```

<a id="sym-662539"></a>

## UInstancedActorsSubsystem::ForEachInstance::__anon8f900c800202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 615 · function

```
UInstancedActorsSubsystem::ForEachInstance::__anon8f900c800202(AInstancedActorsManager& Manager)
```

Лямбда AST · строки 615–618

```
614 Захват лямбды — [&QueryBounds, &InOperation]
616 Объявляет — bool bContinue = Manager.ForEachInstance(QueryBounds, InOperation);
617 Возвращает bContinue
```

<a id="sym-662540"></a>

## UInstancedActorsSubsystem::HasInstancesOfClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 621 · function

```
bool UInstancedActorsSubsystem::HasInstancesOfClass(const FBox & QueryBounds,TSubclassOf<AActor> ActorClass,const bool bTestActorsIfSpawned,const EInstancedActorsBulkLODMask AllowedLODs) const
```

AST · строки 621–637

```
624 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedActorsSubsystem::HasInstancesOfClass)
626 Вызывает UE_VLOG_BOX(this, LogInstancedActors, Log, QueryBounds, FColor::Orange, TEXT(""))
628 Объявляет — bool bHasInstances = false;
629 Вызывает ForEachManager(QueryBounds, [QueryBounds, ActorClass, &bHasInstances, bTestActorsIfSpawned, AllowedLODs](AInstancedActorsManager& Manager) { bHasInstances = Manager.HasInstancesOfClass(QueryBounds, ActorClass, bTestActorsIfSpawned, AllowedLODs); const bool bContinue = !bHasInstances; return bContinue; })
636 Возвращает bHasInstances
```

<a id="sym-662541"></a>

## UInstancedActorsSubsystem::HasInstancesOfClass::__anon8f900c800302

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 630 · function

```
UInstancedActorsSubsystem::HasInstancesOfClass::__anon8f900c800302(AInstancedActorsManager& Manager)
```

Лямбда AST · строки 630–634

```
629 Захват лямбды — [QueryBounds, ActorClass, &bHasInstances, bTestActorsIfSpawned, AllowedLODs]
631 Записывает в bHasInstances значение Manager.HasInstancesOfClass(QueryBounds, ActorClass, bTestActorsIfSpawned, AllowedLODs)
632 Объявляет — const bool bContinue = !bHasInstances;
633 Возвращает bContinue
```

<a id="sym-662542"></a>

## UInstancedActorsSubsystem::GetOrCreateExemplarActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 639 · function

```
TSharedRef<UE::InstancedActors::FExemplarActorData> UInstancedActorsSubsystem::GetOrCreateExemplarActor(TSubclassOf<AActor> ActorClass)
```

AST с фрагментами · строки 639–713

```
641 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedActorsSubsystem GetOrCreateExemplarActor)
641 Операция — ;
643 Объявляет — UClass* ActorClassPtr = ActorClass.Get();
644 Вызывает check(ActorClassPtr)
647 Объявляет — const TObjectKey<const UClass> ActorClassKey(ActorClassPtr);
648 Объявляет — const uint32 ActorClassHash = GetTypeHash(ActorClassKey);
650 Если (const TWeakPtr<UE::InstancedActors::FExemplarActorData>* CachedExemplarActorDataPtr = ExemplarActors.FindByHash(ActorClassHash, ActorClassKey))
653   Объявляет — TSharedPtr<UE::InstancedActors::FExemplarActorData> CachedExemplarActorData = CachedExemplarActorDataPtr->Pin();
654   Если (CachedExemplarActorData.IsValid() && CachedExemplarActorData->Actor.Get() != nullptr)
656     Возвращает CachedExemplarActorData.ToSharedRef()
658   Иначе
661     Вызывает ExemplarActors.RemoveByHash(ActorClassHash, ActorClassKey)
674 Если (!IsValid(ExemplarActorWorld))
676   Вызывает checkNoRecursion()
678   Объявляет — UWorld::InitializationValues IVS;
679   Вызывает IVS.InitializeScenes(false)
680   Вызывает IVS.AllowAudioPlayback(false)
681   Вызывает IVS.RequiresHitProxies(false)
682   Вызывает IVS.CreatePhysicsScene(false)
683   Вызывает IVS.CreateNavigation(false)
684   Вызывает IVS.CreateAISystem(false)
685   Вызывает IVS.ShouldSimulatePhysics(false)
686   Вызывает IVS.EnableTraceCollision(false)
687   Вызывает IVS.SetTransactional(false)
688   Вызывает IVS.CreateFXSystem(false)
690   Объявляет — UWorld& World = GetWorldRef();
691   Записывает в ExemplarActorWorld значение UWorld::CreateWorld(EWorldType::Inactive, /*bInformEngineOfWorld*/false, /*WorldName*/TEXT("InstancedActorsSubsystem_ExemplarActorWorld"), /*Package*/nullptr, /*bAddToRoot*/false, World.GetFeatureLevel(), &IVS)
701 Объявляет — FActorSpawnParameters SpawnParameters;
702 Записывает в SpawnParameters.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
704 Вызывает check(ExemplarActorWorld)
705 Объявляет — AActor* NewExemplarActor = ExemplarActorWorld->SpawnActor(ActorClassPtr, /*Transform*/nullptr, SpawnParameters);
706 Вызывает check(NewExemplarActor)
709 Объявляет — TSharedPtr<UE::InstancedActors::FExemplarActorData> NewExemplarActorDataPtr{new UE::InstancedActors::FExemplarActorData{NewExemplarActor, this}};
710 Вызывает ExemplarActors.AddByHash(ActorClassHash, ActorClassKey, NewExemplarActorDataPtr)
712 Возвращает NewExemplarActorDataPtr.ToSharedRef()
```

<a id="sym-662543"></a>

## UInstancedActorsSubsystem::UnregisterExemplarActorClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 715 · function

```
void UInstancedActorsSubsystem::UnregisterExemplarActorClass(TSubclassOf<AActor> ActorClass)
```

AST · строки 715–726

```
717 Объявляет — const UClass* const ActorClassPtr = ActorClass.Get();
718 Вызывает check(ActorClassPtr)
719 Объявляет — const TObjectKey<const UClass> ActorClassKey(ActorClassPtr);
721 Объявляет — const uint32 ActorClassHash = GetTypeHash(ActorClassKey);
722 Если (const TWeakPtr<UE::InstancedActors::FExemplarActorData>* CachedExemplarActorDataPtr = ExemplarActors.FindByHash(ActorClassHash, ActorClassPtr))
724   Вызывает ExemplarActors.RemoveByHash(ActorClassHash, ActorClassKey)
```

<a id="sym-662544"></a>

## UInstancedActorsSubsystem::GetOrCompileSettingsForActorClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 728 · function

```
FSharedStruct UInstancedActorsSubsystem::GetOrCompileSettingsForActorClass(TSubclassOf<AActor> ActorClass)
```

AST · строки 728–743

```
731 Если (const FSharedStruct* CachedActorClassSettings = PerActorClassSettings.Find(ActorClass.Get()))
733   Возвращает *CachedActorClassSettings
737 Объявляет — FSharedStruct ActorClassSettings = CompileSettingsForActorClass(ActorClass);
739 Объявляет — const FInstancedActorsSettings& Settings = ActorClassSettings.Get<FInstancedActorsSettings>();
741 Вызывает PerActorClassSettings.Add(ActorClass.Get(), ActorClassSettings)
742 Возвращает ActorClassSettings
```

<a id="sym-662545"></a>

## UInstancedActorsSubsystem::DoesActorClassHaveRegisteredSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 745 · function

```
bool UInstancedActorsSubsystem::DoesActorClassHaveRegisteredSettings(TSubclassOf<AActor> ActorClass,bool bIncludeSuperClasses)
```

AST · строки 745–766

```
747 Вызывает check(DataRegistrySubsystem)
748 Вызывает check(ProjectSettings)
751 Объявляет — UClass* ClassOrSuperClass = ActorClass.Get();
752 Цикл с условием — while (ClassOrSuperClass != nullptr)
756   Объявляет — const FInstancedActorsClassSettingsBase* ClassOrSuperClassSettings = DataRegistrySubsystem->GetCachedItem<FInstancedActorsClassSettingsBase>({ProjectSettings->ActorClassSettingsRegistryType, ClassOrSuperClass->GetFName()});
757   Если (ClassOrSuperClassSettings != nullptr)
759     Возвращает true
762   Записывает в ClassOrSuperClass значение bIncludeSuperClasses ? ClassOrSuperClass->GetSuperClass() : nullptr
765 Возвращает false
```

<a id="sym-662546"></a>

## UInstancedActorsSubsystem::CompileSettingsForActorClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 768 · function

```
FSharedStruct UInstancedActorsSubsystem::CompileSettingsForActorClass(TSubclassOf<AActor> ActorClass) const
```

AST с фрагментами · строки 768–868

```
770 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedActorsSubsystem CompileSettingsForActorClass)
770 Операция — ;
772 Вызывает check(DataRegistrySubsystem)
773 Вызывает check(ProjectSettings)
776 Объявляет — FSharedStruct CompiledSettings;
777 Вызывает CompiledSettings.InitializeAs(SettingsType.Get())
782 Объявляет — auto GetCachedItem = [DataRegistrySubsystem = DataRegistrySubsystem](const FDataRegistryId& ItemId) { const uint8* TempItemMemory = nullptr; const UScriptStruct* TempItemStuct = nullptr; if (DataRegistrySubsystem->GetCachedItemRaw(TempItemMemory, TempItemStuct, ItemId)) { if (!ensureMsgf(TempItemStuct->IsChildOf(FInstancedActorsSettings::StaticStruct()) , TEXT("Can't cast data item of type %s to %s! Code should check type before calling GetCachedDataRegistryItem") , *TempItemStuct->GetName(), *FInstancedActorsSettings::StaticStruct()->GetName())) { return FInstancedStruct::Make<FInstancedActorsSettings>(); } FInstancedStruct InstantStruct; InstantStruct.InitializeAs(TempItemStuct, TempItemMemory); return InstantStruct; } return FInstancedStruct::Make<FInstancedActorsSettings>(); };
805 Если (!ProjectSettings->EnforcedSettingsName.IsNone())
807   Объявляет — const FInstancedStruct EnforcedSettings = GetCachedItem({ ProjectSettings->NamedSettingsRegistryType, ProjectSettings->EnforcedSettingsName });
808   Вызывает CompiledSettings.Get<FInstancedActorsSettings>().OverrideIfDefault(EnforcedSettings, ProjectSettings->EnforcedSettingsName)
812 Объявляет — bool bFoundClassSettings = false;
813 Объявляет — UClass* ClassOrSuperClass = ActorClass.Get();
814 Цикл с условием — while (ClassOrSuperClass != nullptr)
818   Объявляет — const FInstancedActorsClassSettingsBase* ClassOrSuperClassSettings = DataRegistrySubsystem->GetCachedItem<FInstancedActorsClassSettingsBase>({ProjectSettings->ActorClassSettingsRegistryType, ClassOrSuperClass->GetFName()});
819   Если (ClassOrSuperClassSettings != nullptr)
821     Записывает в bFoundClassSettings значение true
824     Вызывает CompiledSettings.Get<FInstancedActorsSettings>().OverrideIfDefault(ClassOrSuperClassSettings->MakeOverrideSettings(), ClassOrSuperClass->GetFName())
827     Перебор — for (const FName& BaseSettingsName : ReverseIterate(ClassOrSuperClassSettings->BaseSettings))
829       Объявляет — const FInstancedStruct BaseSettings = GetCachedItem({ ProjectSettings->NamedSettingsRegistryType, BaseSettingsName });
831       Если (ensureMsgf(BaseSettings.IsValid(), TEXT("FInstancedActorsClassSettingsBase (%s) references unknown named settings '%s', skipping.") , *ClassOrSuperClass->GetPathName(), *BaseSettingsName.ToString()))
834         Вызывает CompiledSettings.Get<FInstancedActorsSettings>().OverrideIfDefault(BaseSettings, BaseSettingsName)
839   Записывает в ClassOrSuperClass значение ClassOrSuperClass->GetSuperClass()
843 Если (!bFoundClassSettings && InstancedActorsCVars::RuntimeEnforceActorClassSettingsPresence > 0 && GetWorldRef().IsGameWorld())
845   Если (InstancedActorsCVars::RuntimeEnforceActorClassSettingsPresence >= 2)
847     Вызывает ensureMsgf(bFoundClassSettings, TEXT("No instanced InstancedActorsClassSettings entry found in ActorClassSettingsRegistry for %s or it's super classes"), *ActorClass->GetPathName())
849   Иначе
851     Вызывает UE_LOGF(LogInstancedActors, Error, "No instanced InstancedActorsClassSettings entry found in ActorClassSettingsRegistry for %ls or it's super classes", *ActorClass->GetPathName())
856 Если (!ProjectSettings->DefaultBaseSettingsName.IsNone())
858   Объявляет — const FInstancedStruct DefaultBaseSettings = GetCachedItem({ ProjectSettings->NamedSettingsRegistryType, ProjectSettings->DefaultBaseSettingsName });
860   Если (ensureMsgf(DefaultBaseSettings.IsValid(), TEXT("UInstancedActorsProjectSettings DefaultBaseSettingsName references unknown named settings '%s', skipping.") , *ProjectSettings->DefaultBaseSettingsName.ToString()))
863     Вызывает CompiledSettings.Get<FInstancedActorsSettings>().OverrideIfDefault(DefaultBaseSettings, ProjectSettings->DefaultBaseSettingsName)
867 Возвращает CompiledSettings
```

<a id="sym-662547"></a>

## UInstancedActorsSubsystem::CompileSettingsForActorClass::__anon8f900c800402

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 783 · function

```
UInstancedActorsSubsystem::CompileSettingsForActorClass::__anon8f900c800402(const FDataRegistryId& ItemId)
```

Лямбда AST · строки 783–802

```
782 Захват лямбды — [DataRegistrySubsystem = DataRegistrySubsystem]
784 Объявляет — const uint8* TempItemMemory = nullptr;
785 Объявляет — const UScriptStruct* TempItemStuct = nullptr;
787 Если (DataRegistrySubsystem->GetCachedItemRaw(TempItemMemory, TempItemStuct, ItemId))
789   Если (!ensureMsgf(TempItemStuct->IsChildOf(FInstancedActorsSettings::StaticStruct()) , TEXT("Can't cast data item of type %s to %s! Code should check type before calling GetCachedDataRegistryItem") , *TempItemStuct->GetName(), *FInstancedActorsSettings::StaticStruct()->GetName()))
793     Возвращает FInstancedStruct::Make<FInstancedActorsSettings>()
796   Объявляет — FInstancedStruct InstantStruct;
797   Вызывает InstantStruct.InitializeAs(TempItemStuct, TempItemMemory)
798   Возвращает InstantStruct
801 Возвращает FInstancedStruct::Make<FInstancedActorsSettings>()
```

<a id="sym-662548"></a>

## UInstancedActorsSubsystem::HandleRefreshSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 871 · function

```
void UInstancedActorsSubsystem::HandleRefreshSettings(IConsoleVariable * InCVar)
```

AST · строки 871–884

```
874 Вызывает PerActorClassSettings.Empty()
876 Цикл — for (TObjectIterator<UInstancedActorsData> It; It; ++It)
878   Объявляет — UInstancedActorsData* InstancedActorsData = *It;
879   Если (IsValid(InstancedActorsData) && !InstancedActorsData->IsTemplate())
881     Вызывает InstancedActorsData->SetSharedSettings(GetOrCompileSettingsForActorClass(InstancedActorsData->ActorClass))
```

<a id="sym-662549"></a>

## UInstancedActorsSubsystem::MarkInstanceRepresentationDirty

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 887 · function

```
void UInstancedActorsSubsystem::MarkInstanceRepresentationDirty(FInstancedActorsInstanceHandle InstanceHandle)
```

AST · строки 887–895

```
889 Если (!ensure(InstanceHandle.IsValid()))
891   Завершает вызов без значения
894 Вызывает DirtyRepresentationInstances.Add(InstanceHandle)
```

<a id="sym-662550"></a>

## UInstancedActorsSubsystem::PopAllDirtyRepresentationInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 897 · function

```
void UInstancedActorsSubsystem::PopAllDirtyRepresentationInstances(TArray<FInstancedActorsInstanceHandle> & OutInstances)
```

AST · строки 897–901

```
899 Вызывает OutInstances.Append(DirtyRepresentationInstances)
900 Вызывает DirtyRepresentationInstances.Reset()
```

<a id="sym-662551"></a>

## UInstancedActorsSubsystem::CreateVisualDescriptionFromActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 903 · function

```
FInstancedActorsVisualizationDesc UInstancedActorsSubsystem::CreateVisualDescriptionFromActor(const AActor & ExemplarActor) const
```

Возвращает результат FInstancedActorsVisualizationDesc::FromActor с аргументами ExemplarActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–906

```
905 Возвращает FInstancedActorsVisualizationDesc::FromActor(ExemplarActor)
```

<a id="sym-662552"></a>

## UInstancedActorsSubsystem::GetTickableSharedFragments

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 908 · function

```
TArray<UInstancedActorsSubsystem::FNextTickSharedFragment> & UInstancedActorsSubsystem::GetTickableSharedFragments()
```

Границы Ctags · строки 908–912

```
910 Вызывает RegisterNewSharedFragmentsInternal()
911 Возвращает SortedSharedFragments
```

<a id="sym-662553"></a>

## UInstancedActorsSubsystem::UpdateAndResetTickTime

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 914 · function

```
void UInstancedActorsSubsystem::UpdateAndResetTickTime(TConstStructView<FInstancedActorsDataSharedFragment> InstancedActorsDataSharedFragment)
```

AST · строки 914–937

```
916 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInstancedActorsSubsystem_UpdateTickableSharedFragments)
918 Объявляет — const bool bParamStructFound = RegisterNewSharedFragmentsInternal(InstancedActorsDataSharedFragment);
919 Если (bParamStructFound == false)
924   Цикл — for (int32 Index = SortedSharedFragments.Num() - 1; Index >= 0; --Index)
926     Если (SortedSharedFragments[Index].SharedStruct == InstancedActorsDataSharedFragment)
928       Объявляет — FNextTickSharedFragment TickFragment = SortedSharedFragments[Index];
930       Записывает в TickFragment.NextTickTime значение 0
931       Вызывает SortedSharedFragments.HeapRemoveAt(Index, EAllowShrinking::No)
932       Вызывает SortedSharedFragments.HeapPush(MoveTemp(TickFragment))
933       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-662554"></a>

## UInstancedActorsSubsystem::MarkIADDirtyWithEntitiesPendingDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 939 · function

```
void UInstancedActorsSubsystem::MarkIADDirtyWithEntitiesPendingDestruction(UInstancedActorsData & InstancedActorsData)
```

AST · строки 939–943

```
941 Объявляет — FScopeLock Lock(&DirtyIadWithEntitiesPendingDestructionCS);
942 Вызывает DirtyIadWithEntitiesPendingDestruction.AddUnique(&InstancedActorsData)
```

<a id="sym-662555"></a>

## UInstancedActorsSubsystem::PopAllDirtyIADWithEntitiesPendingDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 945 · function

```
void UInstancedActorsSubsystem::PopAllDirtyIADWithEntitiesPendingDestruction(TArray<TWeakObjectPtr<UInstancedActorsData>> & OutInstancedActorsData)
```

AST · строки 945–949

```
947 Объявляет — FScopeLock Lock(&DirtyIadWithEntitiesPendingDestructionCS);
948 Вызывает OutInstancedActorsData.Append(MoveTemp(DirtyIadWithEntitiesPendingDestruction))
```

<a id="sym-662556"></a>

## UInstancedActorsSubsystem::RegisterNewSharedFragmentsInternal

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsSubsystem.cpp, строка 951 · function

```
bool UInstancedActorsSubsystem::RegisterNewSharedFragmentsInternal(TConstStructView<FInstancedActorsDataSharedFragment> InstancedActorsDataSharedFragment)
```

AST · строки 951–976

```
953 Вызывает check(EntityManager)
955 Объявляет — const bool bParamStructProvided = InstancedActorsDataSharedFragment.IsValid();
957 Объявляет — bool bParamStructFound = !bParamStructProvided;
958 Объявляет — TConstArrayView<FSharedStruct> AllSharedFragmentsOfType = EntityManager->GetSharedFragmentsOfType<FInstancedActorsDataSharedFragment>();
960 Если (SortedSharedFragments.Num() < AllSharedFragmentsOfType.Num())
963   Объявляет — const int32 StartingIndex = SortedSharedFragments.Num();
964   Объявляет — const int32 NewItemsCount = (AllSharedFragmentsOfType.Num() - SortedSharedFragments.Num());
965   Вызывает SortedSharedFragments.InsertDefaulted(0, NewItemsCount)
966   Цикл — for (int32 NewIndex = 0; NewIndex < NewItemsCount; ++NewIndex)
968     Записывает в SortedSharedFragments[NewIndex].SharedStruct значение AllSharedFragmentsOfType[StartingIndex + NewIndex]
969     Записывает в bParamStructFound значение bParamStructFound || (AllSharedFragmentsOfType[StartingIndex + NewIndex] == InstancedActorsDataSharedFragment)
971   Вызывает SortedSharedFragments.Heapify()
973 Вызывает check(SortedSharedFragments.Num() == AllSharedFragmentsOfType.Num())
975 Возвращает bParamStructFound
```

<a id="sym-662557"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogInstancedActors)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-662558"></a>

## UE::InstancedActors::Utils::DetermineActorSpawnerSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 17 · function

```
TSubclassOf<UMassActorSpawnerSubsystem> UE::InstancedActors::Utils::DetermineActorSpawnerSubsystemClass(const UWorld & World)
```

AST · строки 17–26

```
21 Если (World.GetNetMode() == NM_Client)
23   Возвращает GET_INSTANCEDACTORS_CONFIG_VALUE(GetClientActorSpawnerSubsystemClass())
25 Возвращает GET_INSTANCEDACTORS_CONFIG_VALUE(GetServerActorSpawnerSubsystemClass())
```

<a id="sym-662559"></a>

## UE::InstancedActors::Utils::GetServerInstancedActorsSpawnerSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 28 · function

```
UServerInstancedActorsSpawnerSubsystem * UE::InstancedActors::Utils::GetServerInstancedActorsSpawnerSubsystem(const UWorld & World)
```

AST · строки 28–33

```
30 Объявляет — TSubclassOf<UMassActorSpawnerSubsystem> SpawnerSubsystemClass = GET_INSTANCEDACTORS_CONFIG_VALUE(GetServerActorSpawnerSubsystemClass());
31 Вызывает check(SpawnerSubsystemClass)
32 Возвращает Cast<UServerInstancedActorsSpawnerSubsystem>(World.GetSubsystemBase(SpawnerSubsystemClass))
```

<a id="sym-662560"></a>

## UE::InstancedActors::Utils::GetClientInstancedActorsSpawnerSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 35 · function

```
UClientInstancedActorsSpawnerSubsystem * UE::InstancedActors::Utils::GetClientInstancedActorsSpawnerSubsystem(const UWorld & World)
```

AST · строки 35–40

```
37 Объявляет — TSubclassOf<UMassActorSpawnerSubsystem> SpawnerSubsystemClass = GET_INSTANCEDACTORS_CONFIG_VALUE(GetClientActorSpawnerSubsystemClass());
38 Вызывает check(SpawnerSubsystemClass)
39 Возвращает Cast<UClientInstancedActorsSpawnerSubsystem>(World.GetSubsystemBase(SpawnerSubsystemClass))
```

<a id="sym-662561"></a>

## UE::InstancedActors::Utils::GetActorSpawnerSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 42 · function

```
UMassActorSpawnerSubsystem * UE::InstancedActors::Utils::GetActorSpawnerSubsystem(const UWorld & World)
```

AST · строки 42–49

```
44 Если (World.GetNetMode() == NM_Client)
46   Возвращает GetClientInstancedActorsSpawnerSubsystem(World)
48 Возвращает GetServerInstancedActorsSpawnerSubsystem(World)
```

<a id="sym-662562"></a>

## UE::InstancedActors::Utils::GetInstancedActorsSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 51 · function

```
UInstancedActorsSubsystem * UE::InstancedActors::Utils::GetInstancedActorsSubsystem(const UWorld & World)
```

AST · строки 51–59

```
53 Объявляет — TSubclassOf<UInstancedActorsSubsystem> InstancedActorsSubsystemClass = GET_INSTANCEDACTORS_CONFIG_VALUE(GetInstancedActorsSubsystemClass());
54 Вызывает check(InstancedActorsSubsystemClass)
56 Объявляет — UInstancedActorsSubsystem* InstancedActorSubsystem = Cast<UInstancedActorsSubsystem>(World.GetSubsystemBase(InstancedActorsSubsystemClass));
58 Возвращает InstancedActorSubsystem
```

<a id="sym-662563"></a>

## FInstancedActorsTagSet::FInstancedActorsTagSet

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 65 · function

```
FInstancedActorsTagSet::FInstancedActorsTagSet(const FGameplayTagContainer & InTags)
```

AST · строки 65–74

```
67 Объявляет — TArray<FGameplayTag> SortedTags;
68 Вызывает InTags.GetGameplayTagArray(SortedTags)
69 Вызывает SortedTags.Sort()
71 Записывает в Tags значение FGameplayTagContainer::CreateFromArray(SortedTags)
73 Вызывает CalcHash()
```

<a id="sym-662564"></a>

## FInstancedActorsTagSet::CalcHash

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 76 · function

```
void FInstancedActorsTagSet::CalcHash()
```

AST · строки 76–85

```
78 Объявляет — uint32 NewHash = 0;
79 Перебор — for (const FGameplayTag& Tag : Tags.GetGameplayTagArray())
81   Записывает в NewHash значение HashCombine(NewHash, GetTypeHash(Tag))
84 Записывает в Hash значение NewHash
```

<a id="sym-662565"></a>

## FInstancedActorsVisualizationDesc::FInstancedActorsVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 90 · function

```
FInstancedActorsVisualizationDesc::FInstancedActorsVisualizationDesc(const FInstancedActorsSoftVisualizationDesc & SoftVisualizationDesc)
```

AST · строки 90–97

```
92 Перебор — for (const FSoftISMComponentDescriptor& SoftISMComponentDescriptor : SoftVisualizationDesc.ISMComponentDescriptors)
95   Вызывает ISMComponentDescriptors.Emplace(SoftISMComponentDescriptor)
```

<a id="sym-662566"></a>

## FInstancedActorsVisualizationDesc::FromActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 99 · function

```
FInstancedActorsVisualizationDesc FInstancedActorsVisualizationDesc::FromActor(const AActor & ExemplarActor,const FAdditionalSetupStepsFunction & AdditionalSetupSteps)
```

AST · строки 99–109

```
102 Возвращает FromActor(ExemplarActor, [&AdditionalSetupSteps](const AActor& ExemplarActor, FInstancedActorsVisualizationDesc& OutVisualization) { if (OutVisualization.ISMComponentDescriptors.Num() > 0) { AdditionalSetupSteps(ExemplarActor, OutVisualization.ISMComponentDescriptors[0], OutVisualization); } })
```

<a id="sym-662567"></a>

## FInstancedActorsVisualizationDesc::FromActor::__anon85f21dc60102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 103 · function

```
FInstancedActorsVisualizationDesc::FromActor::__anon85f21dc60102(const AActor& ExemplarActor, FInstancedActorsVisualizationDesc& OutVisualization)
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [&AdditionalSetupSteps]
104 Если (OutVisualization.ISMComponentDescriptors.Num() > 0)
106   Вызывает AdditionalSetupSteps(ExemplarActor, OutVisualization.ISMComponentDescriptors[0], OutVisualization)
```

<a id="sym-662568"></a>

## FInstancedActorsVisualizationDesc::FromActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 111 · function

```
FInstancedActorsVisualizationDesc FInstancedActorsVisualizationDesc::FromActor(const AActor & ExemplarActor,const FVisualizationDescSetupFunction & AdditionalSetupSteps)
```

AST · строки 111–145

```
114 Объявляет — FInstancedActorsVisualizationDesc Visualization;
115 Объявляет — USceneComponent* RootComponent = ExemplarActor.GetRootComponent();
117 Вызывает ExemplarActor.ForEachComponent<UStaticMeshComponent>(/*bIncludeFromChildActors=*/false, [&Visualization, RootComponent](UStaticMeshComponent* SourceStaticMeshComponent) { if (!SourceStaticMeshComponent->IsVisible()) { return; } const UStaticMesh* StaticMesh = SourceStaticMeshComponent->GetStaticMesh(); if (!IsValid(StaticMesh)) { // No mesh = no visualization return; } FISMComponentDescriptor& ISMComponentDescriptor = Visualization.ISMComponentDescriptors.AddDefaulted_GetRef(); ISMComponentDescriptor.InitFrom(SourceStaticMeshComponent); // LocalTransform means local to the Actor/Entity, so we need to compute based on the UStaticMeshComponent's relative transform accordingly // (in case this UStaticMeshComponent was a child of another UStaticMeshComponent within the Actor hierarchy) if (SourceStaticMeshComponent != RootComponent) { ISMComponentDescriptor.LocalTransform = SourceStaticMeshComponent->GetComponentToWorld(); } })
142 Вызывает AdditionalSetupSteps(ExemplarActor, Visualization)
144 Возвращает MoveTemp(Visualization)
```

<a id="sym-662569"></a>

## FInstancedActorsVisualizationDesc::FromActor::__anon85f21dc60202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 118 · function

```
FInstancedActorsVisualizationDesc::FromActor::__anon85f21dc60202(UStaticMeshComponent* SourceStaticMeshComponent)
```

Лямбда AST · строки 118–140

```
117 Захват лямбды — [&Visualization, RootComponent]
119 Если (!SourceStaticMeshComponent->IsVisible())
121   Завершает вызов без значения
124 Объявляет — const UStaticMesh* StaticMesh = SourceStaticMeshComponent->GetStaticMesh();
125 Если (!IsValid(StaticMesh))
128   Завершает вызов без значения
131 Объявляет — FISMComponentDescriptor& ISMComponentDescriptor = Visualization.ISMComponentDescriptors.AddDefaulted_GetRef();
132 Вызывает ISMComponentDescriptor.InitFrom(SourceStaticMeshComponent)
136 Если (SourceStaticMeshComponent != RootComponent)
138   Записывает в ISMComponentDescriptor.LocalTransform значение SourceStaticMeshComponent->GetComponentToWorld()
```

<a id="sym-662570"></a>

## FInstancedActorsVisualizationDesc::ToMassVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 147 · function

```
FStaticMeshInstanceVisualizationDesc FInstancedActorsVisualizationDesc::ToMassVisualizationDesc() const
```

AST · строки 147–170

```
149 Объявляет — FStaticMeshInstanceVisualizationDesc OutMassVisualizationDesc;
151 Перебор — for (const FISMComponentDescriptor& ISMComponentDescriptor : ISMComponentDescriptors)
153   Если (!ensure(IsValid(ISMComponentDescriptor.StaticMesh)))
155     Переходит к следующей итерации — continue;
158   Объявляет — FMassStaticMeshInstanceVisualizationMeshDesc& MeshDesc = OutMassVisualizationDesc.Meshes.AddDefaulted_GetRef();
159   Записывает в MeshDesc.Mesh значение ISMComponentDescriptor.StaticMesh
160   Записывает в MeshDesc.LocalTransform значение ISMComponentDescriptor.LocalTransform
161   Записывает в MeshDesc.bCastShadows значение ISMComponentDescriptor.bCastShadow
162   Записывает в MeshDesc.Mobility значение EComponentMobility::Stationary
163   Записывает в MeshDesc.MaterialOverrides значение ISMComponentDescriptor.OverrideMaterials
164   Записывает в MeshDesc.ISMComponentClass значение UInstancedStaticMeshComponent::StaticClass()
167 Записывает в OutMassVisualizationDesc.CustomDataFloats значение CustomDataFloats
169 Возвращает MoveTemp(OutMassVisualizationDesc)
```

<a id="sym-662571"></a>

## FInstancedActorsSoftVisualizationDesc::FInstancedActorsSoftVisualizationDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 175 · function

```
FInstancedActorsSoftVisualizationDesc::FInstancedActorsSoftVisualizationDesc(const FInstancedActorsVisualizationDesc & VisualizationDesc)
```

AST · строки 175–181

```
177 Перебор — for (const FISMComponentDescriptor& ISMComponentDescriptor : VisualizationDesc.ISMComponentDescriptors)
179   Вызывает ISMComponentDescriptors.Emplace(ISMComponentDescriptor)
```

<a id="sym-662572"></a>

## FInstancedActorsSoftVisualizationDesc::GetAssetsToLoad

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsTypes.cpp, строка 183 · function

```
void FInstancedActorsSoftVisualizationDesc::GetAssetsToLoad(TArray<FSoftObjectPath> & OutAssetsToLoad) const
```

AST · строки 183–210

```
185 Перебор — for (const FSoftISMComponentDescriptor& ISMComponentDescriptor : ISMComponentDescriptors)
187   Если (ISMComponentDescriptor.StaticMesh.IsPending())
189     Вызывает OutAssetsToLoad.Add(ISMComponentDescriptor.StaticMesh.ToSoftObjectPath())
191   Перебор — for (const TSoftObjectPtr<UMaterialInterface>& OverrideMaterial : ISMComponentDescriptor.OverrideMaterials)
193     Если (OverrideMaterial.IsPending())
195       Вызывает OutAssetsToLoad.Add(OverrideMaterial.ToSoftObjectPath())
198   Если (ISMComponentDescriptor.OverlayMaterial.IsPending())
200     Вызывает OutAssetsToLoad.Add(ISMComponentDescriptor.OverlayMaterial.ToSoftObjectPath())
202   Перебор — for (const TSoftObjectPtr<URuntimeVirtualTexture>& RuntimeVirtualTexture : ISMComponentDescriptor.RuntimeVirtualTextures)
204     Если (RuntimeVirtualTexture.IsPending())
206       Вызывает OutAssetsToLoad.Add(RuntimeVirtualTexture.ToSoftObjectPath())
```

<a id="sym-662573"></a>

## UInstancedActorsVisualizationProcessor::UInstancedActorsVisualizationProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationProcessor.cpp, строка 10 · function

```
UInstancedActorsVisualizationProcessor::UInstancedActorsVisualizationProcessor()
```

AST · строки 10–21

```
12 Записывает в bAutoRegisterWithProcessingPhases значение true
13 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllNetModes)
18 Вызывает ExecutionOrder.ExecuteBefore.Add(UMassStationaryISMSwitcherProcessor::StaticClass()->GetFName())
20 Записывает в UpdateParams.bTestCollisionAvailibilityForActorVisualization значение false
```

<a id="sym-662574"></a>

## UInstancedActorsVisualizationProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationProcessor.cpp, строка 23 · function

```
void UInstancedActorsVisualizationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 23–29

```
25 Вызывает Super::ConfigureQueries(EntityManager)
27 Вызывает EntityQuery.ClearTagRequirements(FMassTagBitSet(FMassVisualizationProcessorTag::StaticStruct()))
28 Вызывает EntityQuery.AddTagRequirement<FInstancedActorsVisualizationProcessorTag>(EMassFragmentPresence::All)
```

<a id="sym-662575"></a>

## UInstancedActorsVisualizationSwitcherProcessor::UInstancedActorsVisualizationSwitcherProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationSwitcherProcessor.cpp, строка 18 · function

```
UInstancedActorsVisualizationSwitcherProcessor::UInstancedActorsVisualizationSwitcherProcessor()
```

AST · строки 18–25

```
19 Инициализирует — : EntityQuery(*this)
21 Записывает в bAutoRegisterWithProcessingPhases значение true
23 Вызывает ExecutionOrder.ExecuteAfter.Add(UMassVisualizationProcessor::StaticClass()->GetFName())
24 Вызывает ExecutionOrder.ExecuteBefore.Add(UMassStationaryISMSwitcherProcessor::StaticClass()->GetFName())
```

<a id="sym-662576"></a>

## UInstancedActorsVisualizationSwitcherProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationSwitcherProcessor.cpp, строка 27 · function

```
void UInstancedActorsVisualizationSwitcherProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 27–34

```
29 Вызывает EntityQuery.AddRequirement<FInstancedActorsMeshSwitchFragment>(EMassFragmentAccess::ReadOnly)
30 Вызывает EntityQuery.AddRequirement<FMassRepresentationFragment>(EMassFragmentAccess::ReadWrite)
31 Вызывает EntityQuery.AddSharedRequirement<FMassRepresentationSubsystemSharedFragment>(EMassFragmentAccess::ReadWrite)
32 Вызывает EntityQuery.AddSubsystemRequirement<UInstancedActorsRepresentationSubsystem>(EMassFragmentAccess::ReadWrite)
33 Вызывает EntityQuery.AddSubsystemRequirement<UMassRepresentationSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-662577"></a>

## UInstancedActorsVisualizationSwitcherProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationSwitcherProcessor.cpp, строка 36 · function

```
void UInstancedActorsVisualizationSwitcherProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 36–61

```
38 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem; check(RepresentationSubsystem); checkSlow(RepresentationSubsystem->IsA<UInstancedActorsRepresentationSubsystem>()); FMassInstancedStaticMeshInfoArrayView ISMInfosView = RepresentationSubsystem->GetMutableInstancedStaticMeshInfos(); FMassInstancedSkinnedMeshInfoArrayView MeshInfosView = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos(); TConstArrayView<FInstancedActorsMeshSwitchFragment> MeshSwitchFragments = Context.GetFragmentView<FInstancedActorsMeshSwitchFragment>(); TArrayView<FMassRepresentationFragment> RepresentationFragments = Context.GetMutableFragmentView<FMassRepresentationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt); const FInstancedActorsMeshSwitchFragment& MeshSwitchFragment = MeshSwitchFragments[EntityIt]; FMassRepresentationFragment& RepresentationFragment = RepresentationFragments[EntityIt]; SwitchEntityMeshDesc(ISMInfosView, RepresentationFragment, EntityHandle, MeshSwitchFragment.NewStaticMeshDescHandle); SwitchEntitySkinnedMeshDesc(MeshInfosView, RepresentationFragment, EntityHandle, MeshSwitchFragment.NewSkinnedMeshDescHandle); Context.Defer().RemoveFragment<FInstancedActorsMeshSwitchFragment>(EntityHandle); } })
```

<a id="sym-662578"></a>

## UInstancedActorsVisualizationSwitcherProcessor::Execute::__anon1c34514c0102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationSwitcherProcessor.cpp, строка 39 · function

```
UInstancedActorsVisualizationSwitcherProcessor::Execute::__anon1c34514c0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 39–60

```
38 Захват лямбды — []
40 Объявляет — UMassRepresentationSubsystem* RepresentationSubsystem = Context.GetMutableSharedFragment<FMassRepresentationSubsystemSharedFragment>().RepresentationSubsystem;
41 Вызывает check(RepresentationSubsystem)
42 Вызывает checkSlow(RepresentationSubsystem->IsA<UInstancedActorsRepresentationSubsystem>())
43 Объявляет — FMassInstancedStaticMeshInfoArrayView ISMInfosView = RepresentationSubsystem->GetMutableInstancedStaticMeshInfos();
44 Объявляет — FMassInstancedSkinnedMeshInfoArrayView MeshInfosView = RepresentationSubsystem->GetMutableInstancedSkinnedMeshInfos();
46 Объявляет — TConstArrayView<FInstancedActorsMeshSwitchFragment> MeshSwitchFragments = Context.GetFragmentView<FInstancedActorsMeshSwitchFragment>();
47 Объявляет — TArrayView<FMassRepresentationFragment> RepresentationFragments = Context.GetMutableFragmentView<FMassRepresentationFragment>();
49 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
51   Объявляет — const FMassEntityHandle EntityHandle = Context.GetEntity(EntityIt);
52   Объявляет — const FInstancedActorsMeshSwitchFragment& MeshSwitchFragment = MeshSwitchFragments[EntityIt];
53   Объявляет — FMassRepresentationFragment& RepresentationFragment = RepresentationFragments[EntityIt];
55   Вызывает SwitchEntityMeshDesc(ISMInfosView, RepresentationFragment, EntityHandle, MeshSwitchFragment.NewStaticMeshDescHandle)
56   Вызывает SwitchEntitySkinnedMeshDesc(MeshInfosView, RepresentationFragment, EntityHandle, MeshSwitchFragment.NewSkinnedMeshDescHandle)
58   Вызывает Context.Defer().RemoveFragment<FInstancedActorsMeshSwitchFragment>(EntityHandle)
```

<a id="sym-662579"></a>

## UInstancedActorsVisualizationSwitcherProcessor::SwitchEntityMeshDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationSwitcherProcessor.cpp, строка 63 · function

```
void UInstancedActorsVisualizationSwitcherProcessor::SwitchEntityMeshDesc(FMassInstancedStaticMeshInfoArrayView & ISMInfosView,FMassRepresentationFragment & RepresentationFragment,FMassEntityHandle EntityHandle,FStaticMeshInstanceVisualizationDescHandle NewStaticMeshDescHandle)
```

AST · строки 63–93

```
65 Если (NewStaticMeshDescHandle != RepresentationFragment.StaticMeshDescHandle)
69   Если (RepresentationFragment.PrevRepresentation == EMassRepresentationType::StaticMeshInstance)
71     Если (ensureMsgf(RepresentationFragment.StaticMeshDescHandle.IsValid(), TEXT("Switching visualization while StaticMeshDescHandle is invalid")) && ensureMsgf(ISMInfosView.IsValidIndex(RepresentationFragment.StaticMeshDescHandle.ToIndex()), TEXT("Switching visualization while StaticMeshDescHandle is not a valid ISMInfo index, %d out of %d") , RepresentationFragment.StaticMeshDescHandle.ToIndex(), ISMInfosView.Num()))
75       Объявляет — const int32 ISMInfoIndex = RepresentationFragment.StaticMeshDescHandle.ToIndex();
76       Если (ensureMsgf(ISMInfosView.IsValidIndex(ISMInfoIndex), TEXT("Invalid handle index %u for ISMInfosView"), ISMInfoIndex))
78         Объявляет — FMassInstancedStaticMeshInfo& ISMInfo = ISMInfosView[ISMInfoIndex];
82         Вызывает ISMInfo.RemoveInstance(EntityHandle, RepresentationFragment.PrevLODSignificance)
88     Записывает в RepresentationFragment.PrevRepresentation значение EMassRepresentationType::None
91   Записывает в RepresentationFragment.StaticMeshDescHandle значение NewStaticMeshDescHandle
```

<a id="sym-662580"></a>

## UInstancedActorsVisualizationSwitcherProcessor::SwitchEntitySkinnedMeshDesc

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationSwitcherProcessor.cpp, строка 95 · function

```
void UInstancedActorsVisualizationSwitcherProcessor::SwitchEntitySkinnedMeshDesc(FMassInstancedSkinnedMeshInfoArrayView & MeshInfosView,FMassRepresentationFragment & RepresentationFragment,FMassEntityHandle EntityHandle,FSkinnedMeshInstanceVisualizationDescHandle NewMeshDescHandle)
```

AST · строки 95–122

```
97 Если (NewMeshDescHandle != RepresentationFragment.SkinnedMeshDescHandle)
101   Если (RepresentationFragment.PrevRepresentation == EMassRepresentationType::SkinnedMeshInstance)
103     Если (ensureMsgf(RepresentationFragment.SkinnedMeshDescHandle.IsValid(), TEXT("Switching visualization while MeshDescHandle is invalid")) && ensureMsgf(MeshInfosView.IsValidIndex(RepresentationFragment.SkinnedMeshDescHandle.ToIndex()), TEXT("Switching visualization while MeshDescHandle is not a valid MeshInfo index, %d out of %d") , RepresentationFragment.SkinnedMeshDescHandle.ToIndex(), MeshInfosView.Num()))
107       Объявляет — const int32 MeshInfoIndex = RepresentationFragment.SkinnedMeshDescHandle.ToIndex();
108       Объявляет — FMassInstancedSkinnedMeshInfo& MeshInfo = MeshInfosView[MeshInfoIndex];
112       Вызывает MeshInfo.RemoveInstance(EntityHandle, RepresentationFragment.PrevLODSignificance)
117     Записывает в RepresentationFragment.PrevRepresentation значение EMassRepresentationType::None
120   Записывает в RepresentationFragment.SkinnedMeshDescHandle значение NewMeshDescHandle
```

<a id="sym-662581"></a>

## UInstancedActorsVisualizationTrait::UInstancedActorsVisualizationTrait

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationTrait.cpp, строка 18 · function

```
UInstancedActorsVisualizationTrait::UInstancedActorsVisualizationTrait(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–33

```
20 Записывает в Params.RepresentationActorManagementClass значение UInstancedActorsRepresentationActorManagement::StaticClass()
21 Записывает в Params.LODRepresentation[EMassLOD::High] значение EMassRepresentationType::HighResSpawnedActor
22 Записывает в Params.LODRepresentation[EMassLOD::Medium] значение EMassRepresentationType::HighResSpawnedActor
25 Записывает в Params.bKeepLowResActors значение false
27 Записывает в bAllowServerSideVisualization значение true
28 Записывает в RepresentationSubsystemClass значение UInstancedActorsRepresentationSubsystem::StaticClass()
32 Записывает в bRegisterStaticMeshDesc значение false
```

<a id="sym-662582"></a>

## UInstancedActorsVisualizationTrait::InitializeFromInstanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationTrait.cpp, строка 35 · function

```
void UInstancedActorsVisualizationTrait::InitializeFromInstanceData(UInstancedActorsData & InInstanceData)
```

AST · строки 35–80

```
37 Записывает в InstanceData значение &InInstanceData
39 Записывает в HighResTemplateActor значение InstanceData->ActorClass
41 Объявляет — const bool bIsClient = InInstanceData.GetManagerChecked().IsNetMode(NM_Client);
42 Если (bIsClient)
48   Записывает в Params.LODRepresentation[EMassLOD::High] значение EMassRepresentationType::StaticMeshInstance
49   Записывает в Params.LODRepresentation[EMassLOD::Medium] значение EMassRepresentationType::StaticMeshInstance
50   Записывает в Params.bForceActorRepresentationForExternalActors значение true
53 Объявляет — const FInstancedActorsSettings& Settings = InstanceData->GetSettings<const FInstancedActorsSettings>();
55 Записывает в StaticMeshInstanceDesc значение InstanceData->GetDefaultVisualizationChecked().VisualizationDesc.ToMassVisualizationDesc()
57 Если (StaticMeshInstanceDesc.Meshes.IsEmpty())
59   Вызывает ensure(InstanceData->GetDefaultVisualizationChecked().ISMComponents.IsEmpty())
60   Записывает в Params.LODRepresentation[EMassLOD::Low] значение EMassRepresentationType::None
62   Если (bIsClient)
66     Записывает в Params.LODRepresentation[EMassLOD::High] значение EMassRepresentationType::None
67     Записывает в Params.LODRepresentation[EMassLOD::Medium] значение EMassRepresentationType::None
71 Объявляет — double SettingsMaxInstanceDistance = FInstancedActorsSettings::DefaultMaxInstanceDistance;
72 Объявляет — float LODDistanceScale = 1.0f;
73 Объявляет — double GlobalMaxInstanceDistanceScale = 1.0;
74 Вызывает Settings.ComputeLODDistanceData(SettingsMaxInstanceDistance, GlobalMaxInstanceDistanceScale, LODDistanceScale)
76 Записывает в LODParams.LODDistance[EMassLOD::High] значение 0.f
77 Записывает в LODParams.LODDistance[EMassLOD::Medium] значение Settings.MaxActorDistance
78 Записывает в LODParams.LODDistance[EMassLOD::Low] значение Settings.MaxActorDistance
79 Записывает в LODParams.LODDistance[EMassLOD::Off] значение SettingsMaxInstanceDistance * GlobalMaxInstanceDistanceScale
```

<a id="sym-662583"></a>

## UInstancedActorsVisualizationTrait::BuildTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/InstancedActorsVisualizationTrait.cpp, строка 82 · function

```
void UInstancedActorsVisualizationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 82–150

```
84 Вызывает check(InstanceData.IsValid() || BuildContext.IsInspectingData())
86 Вызывает Super::BuildTemplate(BuildContext, World)
89 Вызывает BuildContext.RemoveTag<FMassVisualizationProcessorTag>()
91 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
93 Вызывает BuildContext.AddFragment<FTransformFragment>()
94 Вызывает BuildContext.AddFragment<FMassActorFragment>()
96 Объявляет — FInstancedActorsDataSharedFragment ManagerSharedFragment;
97 Записывает в ManagerSharedFragment.InstanceData значение InstanceData
98 Объявляет — FSharedStruct SubsystemFragment = EntityManager.GetOrCreateSharedFragment(ManagerSharedFragment);
100 Объявляет — FInstancedActorsDataSharedFragment* AsShared = SubsystemFragment.GetPtr<FInstancedActorsDataSharedFragment>();
101 Если (ensure(AsShared))
105   Если (AsShared->bInstancedActorsDataDespawnedEntities || AsShared->InstanceData != InstanceData)
107     Вызывает ensure(AsShared->bInstancedActorsDataDespawnedEntities || AsShared->InstanceData.IsValid() == false)
108     Записывает в AsShared->InstanceData значение InstanceData
111   Записывает в AsShared->bInstancedActorsDataDespawnedEntities значение false
115   Записывает в AsShared->BulkLOD значение EInstancedActorsBulkLOD::MAX
117   Если (BuildContext.IsInspectingData() == false)
119     Вызывает InstanceData->SetSharedInstancedActorDataStruct(SubsystemFragment)
126 Вызывает BuildContext.AddFragment_GetRef<FMassActorInstanceFragment>()
128 Объявляет — FInstancedActorsFragment& InstancedActorFragment = BuildContext.AddFragment_GetRef<FInstancedActorsFragment>();
129 Записывает в InstancedActorFragment.InstanceData значение InstanceData
131 Если (BuildContext.IsInspectingData() == false)
134   Если (ensure(InstanceData.IsValid()))
136     Объявляет — FMassRepresentationFragment* RepresentationFragment = BuildContext.GetFragment<FMassRepresentationFragment>();
137     Если (ensureMsgf(RepresentationFragment, TEXT("Configuration error, we always expect to have a FMassRepresentationFragment instance at this point")))
139       Записывает в RepresentationFragment->StaticMeshDescHandle значение InstanceData->GetDefaultVisualizationChecked().MassStaticMeshDescHandle
141       Если (RepresentationFragment->LowResTemplateActorIndex == INDEX_NONE)
145         Записывает в RepresentationFragment->LowResTemplateActorIndex значение RepresentationFragment->HighResTemplateActorIndex
```

<a id="sym-662584"></a>

## UServerInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ServerInstancedActorsSpawnerSubsystem.cpp, строка 16 · function

```
bool UServerInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 16–27

```
18 Если (!Super::ShouldCreateSubsystem(Outer))
20   Возвращает false
25 Объявляет — UWorld* World = Cast<UWorld>(Outer);
26 Возвращает (World != nullptr && World->GetNetMode() != NM_Client)
```

<a id="sym-662585"></a>

## UServerInstancedActorsSpawnerSubsystem::ReleaseActorToPool

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ServerInstancedActorsSpawnerSubsystem.cpp, строка 29 · function

```
bool UServerInstancedActorsSpawnerSubsystem::ReleaseActorToPool(AActor * Actor)
```

Возвращает результат Super::ReleaseActorToPool с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Super::ReleaseActorToPool(Actor)
```

<a id="sym-662586"></a>

## UServerInstancedActorsSpawnerSubsystem::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ServerInstancedActorsSpawnerSubsystem.cpp, строка 34 · function

```
void UServerInstancedActorsSpawnerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 34–41

```
36 Вызывает Super::Initialize(Collection)
38 Объявляет — UMassEntitySubsystem* EntitySubsystem = Collection.InitializeDependency<UMassEntitySubsystem>();
39 Вызывает check(EntitySubsystem)
40 Записывает в EntityManager значение EntitySubsystem->GetMutableEntityManager().AsShared()
```

<a id="sym-662587"></a>

## UServerInstancedActorsSpawnerSubsystem::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ServerInstancedActorsSpawnerSubsystem.cpp, строка 43 · function

```
void UServerInstancedActorsSpawnerSubsystem::Deinitialize()
```

AST · строки 43–48

```
45 Вызывает EntityManager.Reset()
47 Вызывает Super::Deinitialize()
```

<a id="sym-662588"></a>

## UServerInstancedActorsSpawnerSubsystem::SpawnActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ServerInstancedActorsSpawnerSubsystem.cpp, строка 50 · function

```
ESpawnRequestStatus UServerInstancedActorsSpawnerSubsystem::SpawnActor(const FSpawnArgs & Args,FActorSpawnParameters & InOutSpawnParameters) const
```

AST с фрагментами · строки 50–119

```
52 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UServerInstancedActorsSpawnerSubsystem::SpawnActor)
54 Объявляет — UWorld* World = Args.World;
55 Объявляет — const FMassActorSpawnRequest& SpawnRequest = Args.Request;
56 Объявляет — TObjectPtr<AActor>& OutSpawnedActor = Args.Request.SpawnedActor;
58 Вызывает check(World->GetNetMode() != NM_Client)
60 Объявляет — UInstancedActorsData* InstanceData = UInstancedActorsData::GetInstanceDataForEntity(*EntityManager, SpawnRequest.MassAgent);
61 Вызывает check(InstanceData)
62 Объявляет — const FInstancedActorsInstanceIndex InstanceIndex = InstanceData->GetInstanceIndexForEntity(SpawnRequest.MassAgent);
63 Объявляет — const FInstancedActorsInstanceHandle InstanceHandle(*InstanceData, InstanceIndex);
66 Записывает в TransientActorSpawningInstance значение InstanceHandle
67 Операция — ON_SCOPE_EXIT { TransientActorBeingSpawned = nullptr
70 Вызывает TransientActorSpawningInstance.Reset()
```

<a id="sym-662589"></a>

## UServerInstancedActorsSpawnerSubsystem::OnInstancedActorComponentInitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Private/ServerInstancedActorsSpawnerSubsystem.cpp, строка 121 · function

```
void UServerInstancedActorsSpawnerSubsystem::OnInstancedActorComponentInitialize(UInstancedActorsComponent & InstancedActorComponent) const
```

AST · строки 121–137

```
130 Если (InstancedActorComponent.GetOwner() == TransientActorBeingSpawned)
134   Вызывает check(TransientActorSpawningInstance.IsValid())
135   Вызывает InstancedActorComponent.InitializeComponentForInstance(TransientActorSpawningInstance)
```

<a id="sym-662590"></a>

## UClientInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ClientInstancedActorsSpawnerSubsystem.h, строка 23 · prototype

```
UE_API bool UClientInstancedActorsSpawnerSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662198)

Комментарий исходника

```
~ Begin USubsystem Overrides
```

<a id="sym-662591"></a>

## UClientInstancedActorsSpawnerSubsystem::SpawnActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ClientInstancedActorsSpawnerSubsystem.h, строка 27 · prototype

```
UE_API ESpawnRequestStatus UClientInstancedActorsSpawnerSubsystem::SpawnActor(const FSpawnArgs & Args,FActorSpawnParameters & InOutSpawnParameters) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662199)

Комментарий исходника

```
~ Begin UMassActorSpawnerSubsystem Overrides
```

<a id="sym-662592"></a>

## UClientInstancedActorsSpawnerSubsystem::ReleaseActorToPool

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/ClientInstancedActorsSpawnerSubsystem.h, строка 28 · prototype

```
UE_API bool UClientInstancedActorsSpawnerSubsystem::ReleaseActorToPool(AActor * Actor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662200)

<a id="sym-662593"></a>

## UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureActivating

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameFeatureAction_ConfigureInstancedActors.h, строка 20 · prototype

```
void UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

[Разбор связанной реализации](symbols-0663.md#sym-662201)

Комментарий исходника

```
~ Begin UGameFeatureAction interface
```

<a id="sym-662594"></a>

## UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureDeactivating

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameFeatureAction_ConfigureInstancedActors.h, строка 21 · prototype

```
void UGameFeatureAction_ConfigureInstancedActors::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0663.md#sym-662202)

<a id="sym-662595"></a>

## FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 21 · prototype

```
FGameplayDebuggerCategory_InstancedActors::FGameplayDebuggerCategory_InstancedActors()
```

[Разбор связанной реализации](symbols-0663.md#sym-662204)

<a id="sym-662596"></a>

## FGameplayDebuggerCategory_InstancedActors::~FGameplayDebuggerCategory_InstancedActors

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 22 · prototype

```
FGameplayDebuggerCategory_InstancedActors::~FGameplayDebuggerCategory_InstancedActors()
```

[Разбор связанной реализации](symbols-0663.md#sym-662207)

<a id="sym-662597"></a>

## FGameplayDebuggerCategory_InstancedActors::SetCachedEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 24 · prototype

```
void FGameplayDebuggerCategory_InstancedActors::SetCachedEntity(const FMassEntityHandle Entity,const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662209)

<a id="sym-662598"></a>

## FGameplayDebuggerCategory_InstancedActors::OnEntitySelected

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 25 · prototype

```
void FGameplayDebuggerCategory_InstancedActors::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662211)

<a id="sym-662599"></a>

## FGameplayDebuggerCategory_InstancedActors::ClearCachedEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 26 · prototype

```
void FGameplayDebuggerCategory_InstancedActors::ClearCachedEntity()
```

[Разбор связанной реализации](symbols-0663.md#sym-662210)

<a id="sym-662600"></a>

## FGameplayDebuggerCategory_InstancedActors::CollectData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 28 · prototype

```
void FGameplayDebuggerCategory_InstancedActors::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662213)

<a id="sym-662601"></a>

## FGameplayDebuggerCategory_InstancedActors::MakeInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 30 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_InstancedActors::MakeInstance()
```

[Разбор связанной реализации](symbols-0663.md#sym-662208)

<a id="sym-662602"></a>

## FGameplayDebuggerCategory_InstancedActors::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 35 · prototype

```
FGameplayDebuggerCategory_InstancedActors::DECLARE_MULTICAST_DELEGATE_OneParam(FOnConsoleCommandBroadcastDelegate,UWorld *)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConsoleCommandBroadcastDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-662603"></a>

## FGameplayDebuggerCategory_InstancedActors::OnToggleDebugLocalIAMs

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/GameplayDebuggerCategory_InstancedActors.h, строка 43 · prototype

```
void FGameplayDebuggerCategory_InstancedActors::OnToggleDebugLocalIAMs()
```

[Разбор связанной реализации](symbols-0663.md#sym-662212)

<a id="sym-662604"></a>

## IInstancedActorsModule::Get

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/IInstancedActorsModule.h, строка 24 · function

```
IInstancedActorsModule & IInstancedActorsModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked<IInstancedActorsModule>( "InstancedActors" )
```

<a id="sym-662605"></a>

## IInstancedActorsModule::IsAvailable

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/IInstancedActorsModule.h, строка 34 · function

```
bool IInstancedActorsModule::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "InstancedActors" )
```

<a id="sym-662606"></a>

## UE::InstancedActors::GetDetailedLODTags

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 16 · prototype

```
FMassTagBitSet & UE::InstancedActors::GetDetailedLODTags()
```

[Разбор связанной реализации](symbols-0663.md#sym-662215)

Комментарий исходника

```
Returns the bitset indicating all the gate-tags of the processors we want to run on Detailed-LOD entities
(i.e. not the Batched-LOD ones). These tags are switched by UInstancedActorsStationaryLODBatchProcessor
Modifying the bitset is the way for project-specific code to influence what gets executed.
```

<a id="sym-662607"></a>

## UE::InstancedActors::FBulkLODTagsChangeCommandBase::Add

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 22 · prototype

```
void UE::InstancedActors::FBulkLODTagsChangeCommandBase::Add(TNotNull<UInstancedActorsData * > InstanceData,EInstancedActorsBulkLOD NewLOD)
```

[Разбор связанной реализации](symbols-0663.md#sym-662216)

<a id="sym-662608"></a>

## UE::InstancedActors::FBulkLODTagsChangeCommandBase::Run

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 25 · prototype

```
void UE::InstancedActors::FBulkLODTagsChangeCommandBase::Run(FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662217)

<a id="sym-662609"></a>

## UE::InstancedActors::FBulkLODTagsChangeCommandBase::Reset

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 26 · prototype

```
void UE::InstancedActors::FBulkLODTagsChangeCommandBase::Reset()
```

[Разбор связанной реализации](symbols-0663.md#sym-662218)

<a id="sym-662610"></a>

## UE::InstancedActors::FEnableDetailedLODCommand::FEnableDetailedLODCommand

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 34 · prototype

```
UE::InstancedActors::FEnableDetailedLODCommand::FEnableDetailedLODCommand()
```

[Разбор связанной реализации](symbols-0663.md#sym-662219)

<a id="sym-662611"></a>

## UE::InstancedActors::FEnableBatchLODCommand::FEnableBatchLODCommand

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 41 · prototype

```
UE::InstancedActors::FEnableBatchLODCommand::FEnableBatchLODCommand()
```

[Разбор связанной реализации](symbols-0663.md#sym-662220)

<a id="sym-662612"></a>

## FMassCommandAddFragmentInstancesAndResaveIAPersistence::Add

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 54 · function

```
void FMassCommandAddFragmentInstancesAndResaveIAPersistence::Add(FMassEntityHandle Entity,typename TRemoveReference<TManagerType>::Type & ManagerToResave,TOthers...InFragments)
```

AST · строки 54–60

```
56 Операция — static_assert(TIsDerivedFrom<typename TRemoveReference<TManagerType>::Type, AInstancedActorsManager>::IsDerived, "TManagerType must be an AInstancedActorsManager");
58 Вызывает Super::Add(Entity, InFragments...)
59 Вызывает ManagersToResave.Add(&ManagerToResave)
```

<a id="sym-662613"></a>

## FMassCommandAddFragmentInstancesAndResaveIAPersistence::Reset

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 63 · function

```
void FMassCommandAddFragmentInstancesAndResaveIAPersistence::Reset()
```

AST · строки 63–67

```
65 Вызывает ManagersToResave.Reset()
66 Вызывает Super::Reset()
```

<a id="sym-662614"></a>

## FMassCommandAddFragmentInstancesAndResaveIAPersistence::GetAllocatedSize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 69 · function

```
SIZE_T FMassCommandAddFragmentInstancesAndResaveIAPersistence::GetAllocatedSize() const
```

AST · строки 69–72

```
71 Возвращает Super::GetAllocatedSize() + ManagersToResave.GetAllocatedSize()
```

<a id="sym-662615"></a>

## FMassCommandAddFragmentInstancesAndResaveIAPersistence::Run

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCommands.h, строка 74 · function

```
void FMassCommandAddFragmentInstancesAndResaveIAPersistence::Run(FMassEntityManager & EntityManager)
```

AST · строки 74–89

```
76 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddFragmentInstancesAndResaveIAPersistence_Execute)
79 Вызывает Super::Run(EntityManager)
82 Перебор — for (const TObjectPtr<AInstancedActorsManager>& ManagerToResave : ManagersToResave)
84   Если (IsValid(ManagerToResave))
86     Вызывает ManagerToResave->RequestPersistentDataSave()
```

<a id="sym-662616"></a>

## UInstancedActorsComponent::UInstancedActorsComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 34 · prototype

```
UE_API UInstancedActorsComponent::UInstancedActorsComponent()
```

[Разбор связанной реализации](symbols-0663.md#sym-662221)

<a id="sym-662617"></a>

## UInstancedActorsComponent::OnServerPreSpawnInitForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 41 · prototype

```
UE_API void UInstancedActorsComponent::OnServerPreSpawnInitForInstance(FInstancedActorsInstanceHandle InInstanceHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662222)

Комментарий исходника

```
Called on servers before InitializeComponent & BeginPlay in UServerInstancedActorsSpawnerSubsystem::SpawnActor for 
Actors spawned by the Instanced Actor system. 
Note: This is *not* called for BP constructed components which aren't added until after PreSpawnInit.
```

<a id="sym-662618"></a>

## UInstancedActorsComponent::InitializeComponentForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 48 · prototype

```
UE_API void UInstancedActorsComponent::InitializeComponentForInstance(FInstancedActorsInstanceHandle InInstanceHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662223)

Комментарий исходника

```
Called on servers during InitializeComponent for Actors spawned by the Instanced Actor system. 
Note: This *is* called for both native *and* BP contructed components, as opposed to OnServerPreSpawnInitForInstance which is only
called for natively added components.
```

<a id="sym-662619"></a>

## UInstancedActorsComponent::ModifyMassEntityConfig

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 62 · function

```
void UInstancedActorsComponent::ModifyMassEntityConfig(FMassEntityManager & InMassEntityManager,UInstancedActorsData * InstancedActorData,FMassEntityConfig & InOutMassEntityConfig) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-662620"></a>

## UInstancedActorsComponent::ModifyMassEntityTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 76 · function

```
void UInstancedActorsComponent::ModifyMassEntityTemplate(FMassEntityManager & InMassEntityManager,UInstancedActorsData * InstancedActorData,FMassEntityTemplateData & InOutMassEntityTemplateData) const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-662621"></a>

## UInstancedActorsComponent::GetInstancePersistenceDataID

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 82 · function

```
uint32 UInstancedActorsComponent::GetInstancePersistenceDataID() const
```

AST · строки 82–82

```
82 Возвращает 0
```

<a id="sym-662622"></a>

## UInstancedActorsComponent::ShouldSerializeInstancePersistenceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 88 · function

```
bool UInstancedActorsComponent::ShouldSerializeInstancePersistenceData(const FArchive & Archive,UInstancedActorsData * InstanceData,int64 TimeDelta) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-662623"></a>

## UInstancedActorsComponent::SerializeInstancePersistenceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 102 · function

```
void UInstancedActorsComponent::SerializeInstancePersistenceData(FStructuredArchive::FRecord Record,UInstancedActorsData * InstanceData,int64 TimeDelta) const
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-662624"></a>

## UInstancedActorsComponent::HasMassEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 112 · function

```
bool UInstancedActorsComponent::HasMassEntity() const
```

AST · строки 112–112

```
112 Возвращает GetMassEntityHandle().IsValid()
```

<a id="sym-662625"></a>

## UInstancedActorsComponent::GetMassEntityHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 119 · prototype

```
UE_API FMassEntityHandle UInstancedActorsComponent::GetMassEntityHandle() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662228)

Комментарий исходника

```
Handle to this Instanced Actor's Mass Entity, if this components Actor owner was spawned by the Instanced Actor system, invalid handle otherwise.
On servers, MassEntityHandle will be set in UInstancedActorsComponent::InitializeComponent (before component BeginPlay)
On clients, MassEntityHandle will be set after component BeginPlay.
```

<a id="sym-662626"></a>

## UInstancedActorsComponent::GetMassEntityManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 122 · prototype

```
UE_API TSharedPtr<FMassEntityManager> UInstancedActorsComponent::GetMassEntityManager() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662229)

Комментарий исходника

```
If HasMassEntity(), the Mass Entity Manager for MassEntityHandle
```

<a id="sym-662627"></a>

## UInstancedActorsComponent::GetMassEntityManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 124 · prototype

```
UE_API FMassEntityManager & UInstancedActorsComponent::GetMassEntityManagerChecked() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662230)

<a id="sym-662628"></a>

## UInstancedActorsComponent::AddFragmentDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 132 · prototype

```
void UInstancedActorsComponent::AddFragmentDeferred()
```

[Разбор связанной реализации](symbols-0663.md#sym-662637)

Комментарий исходника

```
If HasMassEntity(), adds a new default constructed FragmentType to this Instanced Actor's Mass entity, if not already 
present (no-op otherwise)
Performed deferred using FMassCommandBuffer to safely add fragments, as Mass may currently be performing parallel processing.
```

<a id="sym-662629"></a>

## UInstancedActorsComponent::AddOrUpdateFragmentsDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 139 · prototype

```
void UInstancedActorsComponent::AddOrUpdateFragmentsDeferred(FragmentTypes &&...NewFragments)
```

[Разбор связанной реализации](symbols-0663.md#sym-662638)

Комментарий исходника

```
If HasMassEntity(), adds or updates existing FragmentTypes for this Instanced Actor's Mass entity.
Performed deferred using FMassCommandBuffer to safely add fragments, as Mass may currently be performing parallel processing.
```

<a id="sym-662630"></a>

## UInstancedActorsComponent::AddOrUpdatePersistentFragmentsDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 149 · prototype

```
void UInstancedActorsComponent::AddOrUpdatePersistentFragmentsDeferred(FragmentTypes &&...NewFragments)
```

[Разбор связанной реализации](symbols-0663.md#sym-662639)

Комментарий исходника

```
If HasMassEntity(), adds or updates existing FragmentTypes for this Instanced Actor's Mass entity, then requests a
persistent data resave once the fragments are updated.
Performed deferred using FMassCommandBuffer to safely add fragments, as Mass may currently be performing parallel processing.
Note: The fragments are not automatically persisted (yet), it is assumed some other mechanism will read the new fragment values 
      during the persistence resave, e.g: SerializeInstancePersistenceData
```

<a id="sym-662631"></a>

## UInstancedActorsComponent::GetVolatileFragment

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 159 · prototype

```
const FragmentType * UInstancedActorsComponent::GetVolatileFragment() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662640)

Комментарий исходника

```
If HasMassEntity(), returns existing FragmentType fragment for this Instanced Actor's Mass Entity, if any. Otherwise returns nullptr.

Note: This is a synchronous call and whilst the returned fragment is guaranteed to be a valid pointer, the fragment may be getting written 
to by Mass processors on parallel threads, unless they have bRequiresGameThreadExecution = true. Thread-safety in this scenario is left to
the caller to either implement thread locking or ensure *all* processors reading and writing to this fragment have bRequiresGameThreadExecution = true.
```

<a id="sym-662632"></a>

## UInstancedActorsComponent::RemoveFragmentDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 166 · prototype

```
void UInstancedActorsComponent::RemoveFragmentDeferred()
```

[Разбор связанной реализации](symbols-0663.md#sym-662641)

Комментарий исходника

```
If HasMassEntity(), removes FragmentType from this Instanced Actor's Mass entity, if present (no-op otherwise)
Performed deferred using FMassCommandBuffer to safely add fragments, as Mass may currently be performing parallel processing.
```

<a id="sym-662633"></a>

## UInstancedActorsComponent::OnRep_InstanceHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 180 · prototype

```
UE_API void UInstancedActorsComponent::OnRep_InstanceHandle()
```

[Разбор связанной реализации](symbols-0663.md#sym-662225)

<a id="sym-662634"></a>

## UInstancedActorsComponent::GetLifetimeReplicatedProps

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 183 · prototype

```
UE_API void UInstancedActorsComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662224)

Комментарий исходника

```
~ Begin UObject Overrides
```

<a id="sym-662635"></a>

## UInstancedActorsComponent::InitializeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 187 · prototype

```
UE_API void UInstancedActorsComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0663.md#sym-662226)

Комментарий исходника

```
~ Begin AActorComponent Overrides
```

<a id="sym-662636"></a>

## UInstancedActorsComponent::EndPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 188 · prototype

```
UE_API void UInstancedActorsComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0663.md#sym-662227)

<a id="sym-662637"></a>

## UInstancedActorsComponent::AddFragmentDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 194 · function

```
void UInstancedActorsComponent::AddFragmentDeferred()
```

AST · строки 194–201

```
196 Объявляет — FMassEntityHandle MassEntityHandle = GetMassEntityHandle();
197 Если (ensure(MassEntityHandle.IsValid()))
199   Вызывает GetMassEntityManagerChecked().Defer().AddFragment<FragmentType>(MassEntityHandle)
```

<a id="sym-662638"></a>

## UInstancedActorsComponent::AddOrUpdateFragmentsDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 204 · function

```
void UInstancedActorsComponent::AddOrUpdateFragmentsDeferred(FragmentTypes &&...NewFragments)
```

AST · строки 204–211

```
206 Объявляет — FMassEntityHandle MassEntityHandle = GetMassEntityHandle();
207 Если (ensure(MassEntityHandle.IsValid()))
209   Вызывает GetMassEntityManagerChecked().Defer().PushCommand<FMassCommandAddFragmentInstances>(MassEntityHandle, Forward<FragmentTypes>(NewFragments)...)
```

<a id="sym-662639"></a>

## UInstancedActorsComponent::AddOrUpdatePersistentFragmentsDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 214 · function

```
void UInstancedActorsComponent::AddOrUpdatePersistentFragmentsDeferred(FragmentTypes &&...NewFragments)
```

AST · строки 214–221

```
216 Объявляет — FMassEntityHandle MassEntityHandle = GetMassEntityHandle();
217 Если (ensure(MassEntityHandle.IsValid()))
219   Вызывает GetMassEntityManagerChecked().Defer().PushCommand<FMassCommandAddFragmentInstancesAndResaveIAPersistence>(MassEntityHandle, InstanceHandle.GetManagerChecked(), Forward<FragmentTypes>(NewFragments)...)
```

<a id="sym-662640"></a>

## UInstancedActorsComponent::GetVolatileFragment

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 224 · function

```
const FragmentType * UInstancedActorsComponent::GetVolatileFragment() const
```

AST · строки 224–233

```
226 Объявляет — FMassEntityHandle MassEntityHandle = GetMassEntityHandle();
227 Если (ensure(MassEntityHandle.IsValid()))
229   Возвращает GetMassEntityManagerChecked().GetFragmentDataPtr<FragmentType>(MassEntityHandle)
232 Возвращает nullptr
```

<a id="sym-662641"></a>

## UInstancedActorsComponent::RemoveFragmentDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsComponent.h, строка 236 · function

```
void UInstancedActorsComponent::RemoveFragmentDeferred()
```

AST · строки 236–243

```
238 Объявляет — FMassEntityHandle MassEntityHandle = GetMassEntityHandle();
239 Если (ensure(MassEntityHandle.IsValid()))
241   Вызывает GetMassEntityManagerChecked().Defer().RemoveFragment<FragmentType>(MassEntityHandle)
```

<a id="sym-662642"></a>

## FInstancedActorsCustomVersion::FInstancedActorsCustomVersion

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsCustomVersion.h, строка 25 · function

```
FInstancedActorsCustomVersion::FInstancedActorsCustomVersion()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-662643"></a>

## UE::InstancedActors::FExemplarActorData::~FExemplarActorData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 30 · prototype

```
UE::InstancedActors::FExemplarActorData::~FExemplarActorData()
```

[Разбор связанной реализации](symbols-0663.md#sym-662233)

<a id="sym-662644"></a>

## UE::InstancedActors::FExemplarActorData::FExemplarActorData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 34 · function

```
UE::InstancedActors::FExemplarActorData::FExemplarActorData(AActor * InActor,UInstancedActorsSubsystem * InInstancedActorSubsystem)
```

AST · строки 34–38

```
35 Инициализирует — : Actor(InActor) , InstancedActorsSubsystem(InInstancedActorSubsystem)
37 Пустое тело функции.
```

<a id="sym-662645"></a>

## UInstancedActorsData::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 63 · prototype

```
UE_API void UInstancedActorsData::Initialize()
```

[Разбор связанной реализации](symbols-0663.md#sym-662234)

Комментарий исходника

```
Called early in AInstancedActorsManager::InitializeModifyAndSpawnEntities to intitalize Settings, default visualization & Mass entity template
```

<a id="sym-662646"></a>

## UInstancedActorsData::SpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 66 · prototype

```
UE_API void UInstancedActorsData::SpawnEntities()
```

[Разбор связанной реализации](symbols-0663.md#sym-662241)

Комментарий исходника

```
Called in AInstancedActorsManager::InitializeModifyAndSpawnEntities to spawn Mass entities for each instance
```

<a id="sym-662647"></a>

## UInstancedActorsData::DespawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 71 · prototype

```
UE_API void UInstancedActorsData::DespawnEntities()
```

[Разбор связанной реализации](symbols-0663.md#sym-662243)

Комментарий исходника

```
Called early in AInstancedActorsManager::EndPlay to reconstruct cooked data state from runtime Mass entities as best we can,
then despawn all Mass entities and reset any other runtime instance data.
Note: does NOT nullify the shared fragment, that is done in Deinitialize(), which is only called on true teardown
and not on subsystem switch, allowing the fragment to be reused by an immediate respawn.
```

<a id="sym-662648"></a>

## UInstancedActorsData::DespawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 74 · prototype

```
UE_API void UInstancedActorsData::DespawnEntities(bool bIsSwitchingSubsystems)
```

[Разбор связанной реализации](symbols-0663.md#sym-662246)

<a id="sym-662649"></a>

## UInstancedActorsData::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 78 · prototype

```
UE_API void UInstancedActorsData::Deinitialize()
```

[Разбор связанной реализации](symbols-0663.md#sym-662235)

Комментарий исходника

```
Called from the parent's AInstancedActorsManager::EndPlay. Nullifies the shared fragment and can release
the entity template and exemplar Actor from memory.
```

<a id="sym-662650"></a>

## UInstancedActorsData::GetManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 81 · prototype

```
UE_API AInstancedActorsManager * UInstancedActorsData::GetManager() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662247)

<a id="sym-662651"></a>

## UInstancedActorsData::GetManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 83 · prototype

```
UE_API AInstancedActorsManager & UInstancedActorsData::GetManagerChecked() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662248)

<a id="sym-662652"></a>

## UInstancedActorsData::GetInstanceDataForEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 87 · prototype

```
UE_API UInstancedActorsData * UInstancedActorsData::GetInstanceDataForEntity(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662249)

Комментарий исходника

```
Returns the 'owning' UInstancedActorsData for EntityHandle by checking it's FInstancedActorsFragment (if any)
returning nullptr for unknown entities.
```

<a id="sym-662653"></a>

## UInstancedActorsData::GetInstanceIndexForEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 89 · prototype

```
UE_API FInstancedActorsInstanceIndex UInstancedActorsData::GetInstanceIndexForEntity(const FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662259)

<a id="sym-662654"></a>

## UInstancedActorsData::GetEntity

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 91 · prototype

```
UE_API FMassEntityHandle UInstancedActorsData::GetEntity(FInstancedActorsInstanceIndex InstanceIndex) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662260)

<a id="sym-662655"></a>

## UInstancedActorsData::SetSharedInstancedActorDataStruct

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 93 · prototype

```
UE_API void UInstancedActorsData::SetSharedInstancedActorDataStruct(FSharedStruct InSharedStruct)
```

[Разбор связанной реализации](symbols-0663.md#sym-662261)

<a id="sym-662656"></a>

## UInstancedActorsData::GetBulkLOD

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 96 · function

```
EInstancedActorsBulkLOD UInstancedActorsData::GetBulkLOD() const
```

AST · строки 96–104

```
98 Если (const FInstancedActorsDataSharedFragment* DataFragment = SharedInstancedActorDataStruct.GetPtr<FInstancedActorsDataSharedFragment>())
100   Возвращает DataFragment->BulkLOD
102 Вызывает ensureMsgf(bHasEverInitialized == false, TEXT("We expect to hit this path only if the IAD instance has not been initialized yet."))
103 Возвращает EInstancedActorsBulkLOD::MAX
```

<a id="sym-662657"></a>

## UInstancedActorsData::GetAdditionalTags

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 115 · function

```
const FInstancedActorsTagSet & UInstancedActorsData::GetAdditionalTags() const
```

Границы Ctags · строки 115–118

```
117 Возвращает AdditionalTags
```

<a id="sym-662658"></a>

## UInstancedActorsData::GetSettingsPtr

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 121 · function

```
const std::remove_const_t<T> * UInstancedActorsData::GetSettingsPtr() const
```

AST · строки 121–124

```
123 Возвращает SharedSettings.GetPtr<const std::remove_const_t<T>>()
```

<a id="sym-662659"></a>

## UInstancedActorsData::GetSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 127 · function

```
const std::remove_const_t<T> & UInstancedActorsData::GetSettings() const
```

Границы Ctags · строки 127–130

```
129 Возвращает SharedSettings.Get<const std::remove_const_t<T>>()
```

<a id="sym-662660"></a>

## UInstancedActorsData::SetSharedSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 132 · function

```
void UInstancedActorsData::SetSharedSettings(const FConstSharedStruct & InSharedSettings)
```

Выполняет присваивание SharedSettings из InSharedSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в SharedSettings значение InSharedSettings
```

<a id="sym-662661"></a>

## UInstancedActorsData::OnBulkLODChanged

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 138 · function

```
void UInstancedActorsData::OnBulkLODChanged(EInstancedActorsBulkLOD NewBulkLOD)
```

AST · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-662662"></a>

## UInstancedActorsData::OnInitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 144 · function

```
void UInstancedActorsData::OnInitialize()
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-662663"></a>

## UInstancedActorsData::OnSpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 148 · function

```
void UInstancedActorsData::OnSpawnEntities()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-662664"></a>

## UInstancedActorsData::OnDespawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 152 · function

```
void UInstancedActorsData::OnDespawnEntities()
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-662665"></a>

## UInstancedActorsData::OnDeinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 156 · function

```
void UInstancedActorsData::OnDeinitialize()
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-662666"></a>

## UInstancedActorsData::OnEditorPreviewISMCsCreated

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 163 · function

```
void UInstancedActorsData::OnEditorPreviewISMCsCreated()
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-662667"></a>

## UInstancedActorsData::HasSpawnedEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 232 · prototype

```
UE_API bool UInstancedActorsData::HasSpawnedEntities() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662250)

Комментарий исходника

```
Returns true if InstanceTransforms has been consumed to spawn Mass entities
```

<a id="sym-662668"></a>

## UInstancedActorsData::CanHydrate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 234 · prototype

```
bool UInstancedActorsData::CanHydrate() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662730)

<a id="sym-662669"></a>

## UInstancedActorsData::GetNumInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 238 · prototype

```
UE_API int32 UInstancedActorsData::GetNumInstances() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662251)

Комментарий исходника

```
Returns the total instance count, including both valid & invalid instances e.g: GetNumFreeInstances() + NumValidInstances
Useful for iterating by FInstancedActorsInstanceIndex or allocating same-sized instance data arrays
```

<a id="sym-662670"></a>

## UInstancedActorsData::GetNumFreeInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 241 · prototype

```
UE_API int32 UInstancedActorsData::GetNumFreeInstances() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662252)

Комментарий исходника

```
Returns the current invalid instance count, if any (i.e: GetNumInstances() - NumValidInstances)
```

<a id="sym-662671"></a>

## UInstancedActorsData::IsValidInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 245 · prototype

```
UE_API bool UInstancedActorsData::IsValidInstance(const FInstancedActorsInstanceHandle & InstanceHandle) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662253)

Комментарий исходника

```
Returns true if InstanceHandle refers to this instance data and we have current information for an
instance at InstanceHandle.InstanceIndex
```

<a id="sym-662672"></a>

## UInstancedActorsData::SetupLoadedInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 249 · prototype

```
UE_API void UInstancedActorsData::SetupLoadedInstances()
```

[Разбор связанной реализации](symbols-0663.md#sym-662266)

Комментарий исходника

```
Performs setup after all Instances have been loaded. Canonically called from PostLoad(), but may need to be called manually
if this UInstancedActorsData is created at cook/runtime
```

<a id="sym-662673"></a>

## UInstancedActorsData::AddInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 254 · prototype

```
UE_API FInstancedActorsInstanceHandle UInstancedActorsData::AddInstance(const FTransform & Transform,const bool bWorldSpace=false)
```

[Разбор связанной реализации](symbols-0663.md#sym-662254)

Комментарий исходника

```
Add's an instance of this actor type at Transform
@see AInstancedActorsManager::AddActorInstance
```

<a id="sym-662674"></a>

## UInstancedActorsData::SetInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 259 · prototype

```
UE_API bool UInstancedActorsData::SetInstanceTransform(const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & Transform,const bool bWorldSpace)
```

[Разбор связанной реализации](symbols-0663.md#sym-662257)

Комментарий исходника

```
Set/update the transform for an instance.
```

<a id="sym-662675"></a>

## UInstancedActorsData::RemoveInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 270 · prototype

```
UE_API bool UInstancedActorsData::RemoveInstance(const FInstancedActorsInstanceHandle & InstanceToRemove)
```

[Разбор связанной реализации](symbols-0663.md#sym-662256)

Комментарий исходника

```
Removes all instance data for InstanceHandle.

This simply adds this instance to a FreeList which incurs extra cost to process at runtime before instance spawning.

Note: By default UInstancedActorsSubsystem::RemoveActorInstance will destroy empty managers on
last instance removal, implicitly clearing this for subsequent instance adds which would create
a fresh manager.

@see IA.CompactInstances console command
```

<a id="sym-662676"></a>

## UInstancedActorsData::ForEachEditorPreviewISMC

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 274 · prototype

```
UE_API void UInstancedActorsData::ForEachEditorPreviewISMC(TFunctionRef<bool (UInstancedStaticMeshComponent &)> InFunction) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662258)

Комментарий исходника

```
Iterates all ISMCs created in GetOrCreateActorInstanceData.
@param InFunction						The function to call for each ISMC.
```

<a id="sym-662677"></a>

## UInstancedActorsData::RuntimeRemoveInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 283 · prototype

```
UE_API void UInstancedActorsData::RuntimeRemoveInstances(TConstArrayView<FInstancedActorsInstanceIndex> RuntimeRemoveInstances)
```

[Разбор связанной реализации](symbols-0663.md#sym-662279)

Комментарий исходника

```
Removes RuntimeRemoveInstances as if they were never present i.e: these removals are not persisted as
if made by a player.
Prior to entity spawning this simply invalidates InstanceTransforms entries, post entity spawning this
destroys spawned entities.

Note: Any RuntimeRemoveInstances that have already been removed are safely skipped.
```

<a id="sym-662678"></a>

## UInstancedActorsData::RuntimeRemoveAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 291 · prototype

```
UE_API void UInstancedActorsData::RuntimeRemoveAllInstances()
```

[Разбор связанной реализации](symbols-0663.md#sym-662280)

Комментарий исходника

```
Removes all instances as if they were never present i.e: these removals are not persisted as
if made by a player.
Prior to entity spawning this simply invalidates InstanceTransforms entries, post entity spawning this
destroys spawned entities.

Note: Any RuntimeRemoveInstances that have already been removed are safely skipped.
```

<a id="sym-662679"></a>

## UInstancedActorsData::DestroyInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 298 · prototype

```
UE_API void UInstancedActorsData::DestroyInstance(FInstancedActorsInstanceIndex InstanceToDestroy)
```

[Разбор связанной реализации](symbols-0663.md#sym-662295)

Комментарий исходника

```
Authority: Permanently destroy InstanceToDestroy by adding it to the persistent DestroyedInstances list
and deleting it's Mass entity (deleting any Mass-spawned actors in turn).
DestroyedInstances modifications are then replicated to clients.
Non-authority: 'Predict' replicated destruction by removing the instance to prevent ISMC instance addition
once actor destruction completes.
```

<a id="sym-662680"></a>

## UInstancedActorsData::EjectInstanceActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 304 · prototype

```
UE_API void UInstancedActorsData::EjectInstanceActor(FInstancedActorsInstanceIndex InstanceToEject,AActor & ActorToEject)
```

[Разбор связанной реализации](symbols-0663.md#sym-662281)

Комментарий исходника

```
Authority: `Eject` an instance by unlinking it's Actor from Mass, setting the actor to persist itself and
then destroying the manager instance. This effectively transfers the actor to the persistence
system.
Non-authority: Perform the same unlinking and entity removal locally to release the Actor from Mass.
```

<a id="sym-662681"></a>

## UInstancedActorsData::SetReplicatedActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 309 · prototype

```
UE_API void UInstancedActorsData::SetReplicatedActor(FInstancedActorsInstanceIndex Instance,AActor & ReplicatedActor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662282)

Комментарий исходника

```
Called in UInstancedActorsComponent::OnRep_InstanceHandle on clients to set ReplicatedActor as the current
actor for Instance's mass entity. As we set bForceActorRepresentationWhileAvailable in UInstancedActorsVisualizationTrait
this then forces the entity to switch to Actor representation on clients.
```

<a id="sym-662682"></a>

## UInstancedActorsData::ClearReplicatedActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 315 · prototype

```
UE_API void UInstancedActorsData::ClearReplicatedActor(FInstancedActorsInstanceIndex Instance,AActor & ExpectedActor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662283)

Комментарий исходника

```
Called in UInstancedActorsComponent::EndPlay on clients to clear / unset the current
actor for Instance's mass entity.
As we set bForceActorRepresentationWhileAvailable in UInstancedActorsVisualizationTrait
this then allows the natural WantedRepresentationType (ISMC) to restore
```

<a id="sym-662683"></a>

## UInstancedActorsData::GetDefaultVisualizationChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 319 · function

```
const FInstancedActorsVisualizationInfo & UInstancedActorsData::GetDefaultVisualizationChecked() const
```

Возвращает результат GetVisualizationChecked с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 319–319

```
319 Возвращает GetVisualizationChecked(0)
```

<a id="sym-662684"></a>

## UInstancedActorsData::GetVisualizationChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 325 · function

```
const FInstancedActorsVisualizationInfo & UInstancedActorsData::GetVisualizationChecked(uint8 VisualizationIndex) const
```

Границы Ctags · строки 325–332

```
327 Вызывает check(InstanceVisualizations.IsValidIndex(VisualizationIndex))
328 Вызывает check(InstanceVisualizationAllocationFlags.IsValidIndex(VisualizationIndex))
329 Объявляет — const FInstancedActorsVisualizationInfo& VisualizationInfo = InstanceVisualizations[VisualizationIndex];
330 Вызывает check(InstanceVisualizationAllocationFlags[VisualizationIndex] == true)
331 Возвращает VisualizationInfo
```

<a id="sym-662685"></a>

## UInstancedActorsData::GetVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 338 · function

```
const FInstancedActorsVisualizationInfo * UInstancedActorsData::GetVisualization(uint8 VisualizationIndex) const
```

AST · строки 338–350

```
340 Если (InstanceVisualizations.IsValidIndex(VisualizationIndex))
342   Вызывает check(InstanceVisualizationAllocationFlags.IsValidIndex(VisualizationIndex))
343   Если (InstanceVisualizationAllocationFlags[VisualizationIndex] == true)
345     Возвращает &InstanceVisualizations[VisualizationIndex]
349 Возвращает nullptr
```

<a id="sym-662686"></a>

## UInstancedActorsData::AddVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 356 · prototype

```
UE_API uint8 UInstancedActorsData::AddVisualization(FInstancedActorsVisualizationDesc & InOutVisualizationDesc)
```

[Разбор связанной реализации](symbols-0663.md#sym-662288)

Комментарий исходника

```
Register additional / alternate VisualizationDesc for instances to switch to, creating ISMC's
for each VisualizationDesc.InstancedMeshes
@warning No more than 254 visualizations may be registered at any time to allow for uint8 indexing.
@return Index handle to refer to the registered visualization
```

<a id="sym-662687"></a>

## UInstancedActorsData::AddVisualizationAsync

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 362 · prototype

```
UE_API uint8 UInstancedActorsData::AddVisualizationAsync(const FInstancedActorsSoftVisualizationDesc & SoftVisualizationDesc)
```

[Разбор связанной реализации](symbols-0663.md#sym-662289)

Комментарий исходника

```
Register additional / alternate VisualizationDesc for instances to switch to, creating ISMC's
for each VisualizationDesc.InstancedMeshes
@warning No more than 254 visualizations may be registered at any time to allow for uint8 indexing.
@return Index handle to refer to the registered visualization
```

<a id="sym-662688"></a>

## UInstancedActorsData::ForEachVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 370 · prototype

```
UE_API void UInstancedActorsData::ForEachVisualization(TFunctionRef<bool (uint8,const FInstancedActorsVisualizationInfo &)> InFunction,bool bSkipAsyncLoadingVisualizations=true) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662291)

Комментарий исходника

```
Iterates all currently 'allocated' visualizations previously added with AddVisualization or AddVisualizationAsync
@param InFunction						The function to call for each allocated visualization.
@param bSkipAsyncLoadingVisualizations	If true, skips visualizations that are still async loading
(FInstancedActorsVisualizationInfo::IsAsyncLoading() = true) which won't have been
initialized yet i.e: won't yet have a valid Desc, ISMComponents or MassStaticMeshDescIndex
yet.
```

<a id="sym-662689"></a>

## UInstancedActorsData::SwitchInstanceVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 381 · prototype

```
UE_API void UInstancedActorsData::SwitchInstanceVisualization(FInstancedActorsInstanceIndex InstanceToSwitch,uint8 NewVisualizationIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662292)

Комментарий исходника

```
Switches InstanceToSwitch to use the 'visualization' at NewVisualizationIndex, previoulsy added via
AddVisualzation. ISMC instances will be removed from the current /former visualization for these instances
and new instances will be added to the ISMC's of the new visualization.

Note: This is performed via a mass deferred command to add a 'pending' FInstancedActorsMeshSwitchFragment
to the instances entity. UInstancedActorsVisualizationSwitcherProcessor will then process this switch
fragment to remove the current visualization's ISMC instances if any and setup NewVisualizationIndex
to be instanced instead.
```

<a id="sym-662690"></a>

## UInstancedActorsData::RemoveVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 384 · prototype

```
UE_API void UInstancedActorsData::RemoveVisualization(uint8 VisualizationIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662293)

Комментарий исходника

```
Remove previously registered instance visualization, deleting all ISMC's
```

<a id="sym-662691"></a>

## UInstancedActorsData::RemoveAllVisualizations

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 387 · prototype

```
UE_API void UInstancedActorsData::RemoveAllVisualizations()
```

[Разбор связанной реализации](symbols-0663.md#sym-662294)

Комментарий исходника

```
Remove all previously registered instance visualization, deleting all ISMC's
```

<a id="sym-662692"></a>

## UInstancedActorsData::OnInstancedActorDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 390 · prototype

```
UE_API void UInstancedActorsData::OnInstancedActorDestroyed(AActor & DestroyedActor,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662296)

Комментарий исходника

```
Called by UInstancedActorsRepresentationActorManagement when a managed actor is destroyed
```

<a id="sym-662693"></a>

## UInstancedActorsData::OnInstancedActorMoved

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 394 · prototype

```
UE_API bool UInstancedActorsData::OnInstancedActorMoved(AActor & MovedActor,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662297)

Комментарий исходника

```
Called by UInstancedActorsRepresentationActorManagement when a managed actor is moved
@return true if MovedActor was ejected
```

<a id="sym-662694"></a>

## UInstancedActorsData::OnPersistentDataRestored

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 397 · prototype

```
UE_API void UInstancedActorsData::OnPersistentDataRestored()
```

[Разбор связанной реализации](symbols-0663.md#sym-662298)

Комментарий исходника

```
Called when persistent data has been applied / restored
```

<a id="sym-662695"></a>

## UInstancedActorsData::GetMutableInstanceDeltaList

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 399 · function

```
FInstancedActorsDeltaList & UInstancedActorsData::GetMutableInstanceDeltaList()
```

Границы Ctags · строки 399–399

```
399 Возвращает InstanceDeltas
```

<a id="sym-662696"></a>

## UInstancedActorsData::GetInstanceDeltaList

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 401 · function

```
const FInstancedActorsDeltaList & UInstancedActorsData::GetInstanceDeltaList() const
```

Границы Ctags · строки 401–401

```
401 Возвращает InstanceDeltas
```

<a id="sym-662697"></a>

## UInstancedActorsData::OnRep_InstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 404 · prototype

```
UE_API void UInstancedActorsData::OnRep_InstanceDeltas(TConstArrayView<int32> UpdatedInstanceDeltaIndices)
```

[Разбор связанной реализации](symbols-0663.md#sym-662299)

Комментарий исходника

```
Called by FInstancedActorsDeltaList::PostReplicatedAdd and PostReplicatedChanged on InstanceDelta replication
```

<a id="sym-662698"></a>

## UInstancedActorsData::OnRep_PreRemoveInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 407 · prototype

```
UE_API void UInstancedActorsData::OnRep_PreRemoveInstanceDeltas(TConstArrayView<int32> RemovedInstanceDeltaIndices)
```

[Разбор связанной реализации](symbols-0663.md#sym-662300)

Комментарий исходника

```
Called by FInstancedActorsDeltaList::PreReplicatedRemove on InstanceDelta removal replication (just before the actual array element removal)
```

<a id="sym-662699"></a>

## UInstancedActorsData::ApplyInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 413 · prototype

```
UE_API void UInstancedActorsData::ApplyInstanceDeltas()
```

[Разбор связанной реализации](symbols-0663.md#sym-662274)

Комментарий исходника

```
Called on both server and client to apply instance delta changes to mass entities
On servers: Called by OnPersistentDataRestored after persistence record has deserialized the delta data
On clients: Called by OnRep_InstanceDeltas when new delta data has replicated from the server
@param InstanceDeltaIndices Indices into InsanceDeltas.GetInstanceDeltas() of the upated deltas to apply
```

<a id="sym-662700"></a>

## UInstancedActorsData::ApplyInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 414 · prototype

```
UE_API void UInstancedActorsData::ApplyInstanceDeltas(TConstArrayView<int32> InstanceDeltaIndices)
```

[Разбор связанной реализации](symbols-0663.md#sym-662275)

<a id="sym-662701"></a>

## UInstancedActorsData::RollbackInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 418 · prototype

```
UE_API void UInstancedActorsData::RollbackInstanceDeltas(TConstArrayView<int32> InstanceDeltaIndices)
```

[Разбор связанной реализации](symbols-0663.md#sym-662276)

Комментарий исходника

```
Called on clients by OnRep_PreRemoveInstanceDeltas to revert instance delta change to mass entities
@param InstanceDeltaIndices Indices into InsanceDeltas.GetInstanceDeltas() of the deltas to revert
```

<a id="sym-662702"></a>

## UInstancedActorsData::GetDebugName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 422 · prototype

```
UE_API FString UInstancedActorsData::GetDebugName(bool bCompact=false) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662262)

Комментарий исходника

```
Returns a string useful for identifying this instance data object withing it's owning manager
@param bCompact if true, this IAD's pointer is used, otherwise the full manager object path is included
```

<a id="sym-662703"></a>

## UInstancedActorsData::UpdateCullDistance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 424 · prototype

```
UE_API void UInstancedActorsData::UpdateCullDistance()
```

[Разбор связанной реализации](symbols-0663.md#sym-662267)

<a id="sym-662704"></a>

## UInstancedActorsData::SetInstanceCurrentLifecyclePhase

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 429 · prototype

```
UE_API void UInstancedActorsData::SetInstanceCurrentLifecyclePhase(FInstancedActorsInstanceIndex InstanceIndex,uint8 InCurrentLifecyclePhaseIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662271)

Комментарий исходника

```
mz@todo IA: move this section back
Server-only. Used by LifecycleComponent & LifecycleProcessor to replicate & persist lifecycle changes
@todo Provide generic fragment persistence & replication
```

<a id="sym-662705"></a>

## UInstancedActorsData::RemoveInstanceLifecyclePhaseDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 435 · prototype

```
UE_API void UInstancedActorsData::RemoveInstanceLifecyclePhaseDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662272)

Комментарий исходника

```
mz@todo IA: move this section back
Server-only. Used by LifecycleComponent & LifecycleProcessor to remove replicated & persisted lifecycle
changes (triggering a rollback to default values on clients)
@todo Provide generic fragment persistence & replication
```

<a id="sym-662706"></a>

## UInstancedActorsData::RemoveInstanceLifecyclePhaseTimeElapsedDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 441 · prototype

```
UE_API void UInstancedActorsData::RemoveInstanceLifecyclePhaseTimeElapsedDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662273)

Комментарий исходника

```
mz@todo IA: move this section back
Server-only. Used by LifecycleComponent & LifecycleProcessor to remove the lifecycle time elapsed
delta record for InstanceIndex from InstanceDeltas (if any)
@todo Provide generic fragment persistence & replication
```

<a id="sym-662707"></a>

## UInstancedActorsData::GetInstanceDataID

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 443 · function

```
int32 UInstancedActorsData::GetInstanceDataID() const
```

AST · строки 443–443

```
443 Возвращает (int32)ID
```

<a id="sym-662708"></a>

## UInstancedActorsData::GetCachedLocalBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 445 · function

```
const FBox & UInstancedActorsData::GetCachedLocalBounds() const
```

Границы Ctags · строки 445–445

```
445 Возвращает CachedLocalBounds
```

<a id="sym-662709"></a>

## UInstancedActorsData::GetEntityHandleForIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 447 · function

```
FMassEntityHandle UInstancedActorsData::GetEntityHandleForIndex(const FInstancedActorsInstanceIndex Index) const
```

AST · строки 447–450

```
449 Возвращает Entities.IsValidIndex(Index.GetIndex()) ? Entities[Index.GetIndex()] : FMassEntityHandle()
```

<a id="sym-662710"></a>

## UInstancedActorsData::GetMassEntityManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 452 · prototype

```
UE_API FMassEntityManager & UInstancedActorsData::GetMassEntityManagerChecked() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662268)

<a id="sym-662711"></a>

## UInstancedActorsData::GetEntityIndexFromCollisionIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 454 · prototype

```
UE_API int32 UInstancedActorsData::GetEntityIndexFromCollisionIndex(const UInstancedStaticMeshComponent & ISMComponent,const int32 CollisionIndex) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662301)

<a id="sym-662712"></a>

## UInstancedActorsData::GetCombinedTags

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 456 · function

```
const FGameplayTagContainer & UInstancedActorsData::GetCombinedTags() const
```

Границы Ctags · строки 456–456

```
456 Возвращает CombinedTags
```

<a id="sym-662713"></a>

## UInstancedActorsData::PopAllEntitiesPendingDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 463 · prototype

```
void UInstancedActorsData::PopAllEntitiesPendingDestruction(TArray<FMassEntityHandle> & InOutEntities)
```

[Разбор связанной реализации](symbols-0663.md#sym-662263)

Комментарий исходника

```
Moves the current list of entities pending destruction (added via QueueEntitiesForDestruction) to InOutEntities
This 'consumes' these pending entities with the assumption they will get destroyed by next command flush.
@see UInstancedActorsRuntimeRemovalProcessor, RuntimeRemoveInstances
```

<a id="sym-662714"></a>

## UInstancedActorsData::GetEntityHandleForIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 466 · function

```
FMassEntityHandle UInstancedActorsData::GetEntityHandleForIndex(const int32 Index) const
```

AST · строки 466–469

```
468 Возвращает Entities.IsValidIndex(Index) ? Entities[Index] : FMassEntityHandle()
```

<a id="sym-662715"></a>

## UInstancedActorsData::PostDuplicate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 472 · prototype

```
UE_API void UInstancedActorsData::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0663.md#sym-662264)

Комментарий исходника

```
~ Begin UObject Overrides
```

<a id="sym-662716"></a>

## UInstancedActorsData::PostLoad

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 473 · prototype

```
UE_API void UInstancedActorsData::PostLoad()
```

[Разбор связанной реализации](symbols-0663.md#sym-662265)

<a id="sym-662717"></a>

## UInstancedActorsData::GetLifetimeReplicatedProps

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 474 · prototype

```
UE_API void UInstancedActorsData::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662269)

<a id="sym-662718"></a>

## UInstancedActorsData::RegisterReplicationFragments

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 475 · prototype

```
UE_API void UInstancedActorsData::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0663.md#sym-662270)

<a id="sym-662719"></a>

## UInstancedActorsData::IsNameStableForNetworking

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 476 · function

```
bool UInstancedActorsData::IsNameStableForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 476–476

```
476 Возвращает true
```

<a id="sym-662720"></a>

## UInstancedActorsData::CreateEntityTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 480 · prototype

```
UE_API void UInstancedActorsData::CreateEntityTemplate(const AActor & ExemplarActor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662236)

Комментарий исходника

```
Called on BeginPlay to create default entity template
```

<a id="sym-662721"></a>

## UInstancedActorsData::ModifyEntityTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 481 · prototype

```
UE_API void UInstancedActorsData::ModifyEntityTemplate(FMassEntityTemplateData & ModifiedTemplate,const AActor & ExemplarActor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662239)

<a id="sym-662722"></a>

## UInstancedActorsData::ReleaseEntityTemplate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 484 · prototype

```
UE_API void UInstancedActorsData::ReleaseEntityTemplate()
```

[Разбор связанной реализации](symbols-0663.md#sym-662240)

Комментарий исходника

```
Called from Deinitialize to destroy the owned FMassEntityTemplate
```

<a id="sym-662723"></a>

## UInstancedActorsData::ApplyInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 488 · prototype

```
UE_API void UInstancedActorsData::ApplyInstanceDelta(FMassEntityManager & EntityManager,const FInstancedActorsDelta & InstanceDelta,TArray<FInstancedActorsInstanceIndex> & OutEntitiesToRemove)
```

[Разбор связанной реализации](symbols-0663.md#sym-662277)

Комментарий исходника

```
Helper function used in ApplyInstanceDeltas to apply a single delta
@see ApplyInstanceDeltas
```

<a id="sym-662724"></a>

## UInstancedActorsData::RollbackInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 492 · prototype

```
UE_API void UInstancedActorsData::RollbackInstanceDelta(FMassEntityManager & EntityManager,const FInstancedActorsDelta & InstanceDelta)
```

[Разбор связанной реализации](symbols-0663.md#sym-662278)

Комментарий исходника

```
Helper function used in RollbackInstanceDeltas to rollback a single delta
@see RollbackInstanceDeltas
```

<a id="sym-662725"></a>

## UInstancedActorsData::UnlinkActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 502 · prototype

```
UE_API AActor * UInstancedActorsData::UnlinkActor(FInstancedActorsInstanceIndex InstanceToUnlink)
```

[Разбор связанной реализации](symbols-0663.md#sym-662284)

Комментарий исходника

```
Unlink InstanceToUnlink's Actor (if any) from Mass by clearing the entities reference to it
and disconnecting from any subscribed actor signals, essentially 'forgetting' about the actor.

Called by EjectInstanceActor to transfer the actor's management to persistence system and OnInstancedActorDestroyed
to allow the Actor to complete death process in the background after we've destroyed the Mass entity (which
would have otherwise force-destroyed the associated actor)

@return The unlinked actor (if one was currently linked, nullptr otherwise)
```

<a id="sym-662726"></a>

## UInstancedActorsData::AllocateVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 532 · prototype

```
UE_API uint8 UInstancedActorsData::AllocateVisualization()
```

[Разбор связанной реализации](symbols-0663.md#sym-662285)

Комментарий исходника

```
Adds or reuses a previously removed entry in InstanceVisualizations
@return The 'visualization index` of the new or reused entry in InstanceVisualizations
@see AddVisualization, AddVisualizationAsync
```

<a id="sym-662727"></a>

## UInstancedActorsData::InitializeVisualization

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 537 · prototype

```
UE_API void UInstancedActorsData::InitializeVisualization(uint8 AllocatedVisualizationIndex,const FInstancedActorsVisualizationDesc & VisualizationDesc)
```

[Разбор связанной реализации](symbols-0663.md#sym-662286)

Комментарий исходника

```
Creates ISMCs for VisualizationDesc.InstancedMeshes, registers them with Mass and sets
FInstancedActorsVisualizationInfo::MassStaticMeshDescIndex with the newly registed ISMC decription index
@see AddVisualization, AddVisualizationAsync
```

<a id="sym-662728"></a>

## UInstancedActorsData::QueueEntitiesForDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 549 · prototype

```
void UInstancedActorsData::QueueEntitiesForDestruction(TArray<FMassEntityHandle> && EntitiesToDestroy)
```

[Разбор связанной реализации](symbols-0663.md#sym-662287)

<a id="sym-662729"></a>

## UInstancedActorsData::FSetReplicatedActorRequests::FSetReplicatedActorRequests

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 579 · function

```
UInstancedActorsData::FSetReplicatedActorRequests::FSetReplicatedActorRequests(FInstancedActorsInstanceIndex InInstanceIndex,TWeakObjectPtr<AActor> InActor)
```

AST · строки 579–582

```
580 Инициализирует — : InstanceIndex(InInstanceIndex), Actor(InActor)
581 Пустое тело функции.
```

<a id="sym-662730"></a>

## UInstancedActorsData::CanHydrate

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsData.h, строка 593 · function

```
bool UInstancedActorsData::CanHydrate() const
```

AST · строки 593–596

```
595 Возвращает bCanHydrate
```

<a id="sym-662731"></a>

## UE::InstancedActors::Debug::ShouldDebugDraw

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 38 · function

```
bool UE::InstancedActors::Debug::ShouldDebugDraw(const int32 & DebugDrawMode)
```

AST · строки 38–38

```
38 Возвращает DebugDrawMode == DrawMode::DebugDraw || DebugDrawMode >= DrawMode::Both
```

<a id="sym-662732"></a>

## UE::InstancedActors::Debug::ShouldVisLog

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 39 · function

```
bool UE::InstancedActors::Debug::ShouldVisLog(const int32 & DebugDrawMode)
```

AST · строки 39–39

```
39 Возвращает DebugDrawMode == DrawMode::VisLog || DebugDrawMode >= DrawMode::Both
```

<a id="sym-662733"></a>

## UE::InstancedActors::Debug::DebugDrawManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 41 · prototype

```
void UE::InstancedActors::Debug::DebugDrawManager(const int32 & DebugDrawMode,const AInstancedActorsManager & Manager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662306)

<a id="sym-662734"></a>

## UE::InstancedActors::Debug::LogInstanceCountsOnScreen

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 42 · prototype

```
void UE::InstancedActors::Debug::LogInstanceCountsOnScreen(const int32 & DebugDrawMode,const AInstancedActorsManager & Manager,float TimeToDisplay=4.0f,FColor Color=FColor::Magenta)
```

[Разбор связанной реализации](symbols-0663.md#sym-662307)

<a id="sym-662735"></a>

## UE::InstancedActors::Debug::DebugDrawAllInstanceLocations

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 43 · prototype

```
void UE::InstancedActors::Debug::DebugDrawAllInstanceLocations(const int32 & DebugDrawMode,ELogVerbosity::Type Verbosity,const AInstancedActorsManager & Manager,const TOptional<FColor> Color,const UObject * LogOwner,const FName & CategoryName=TEXT ("LogInstancedActors"))
```

[Разбор связанной реализации](symbols-0663.md#sym-662308)

<a id="sym-662736"></a>

## UE::InstancedActors::Debug::DebugDrawModifierVolumeBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 44 · prototype

```
void UE::InstancedActors::Debug::DebugDrawModifierVolumeBounds(const int32 & DebugDrawMode,const UInstancedActorsModifierVolumeComponent & ModifierVolume,const FColor & Color)
```

[Разбор связанной реализации](symbols-0663.md#sym-662311)

<a id="sym-662737"></a>

## UE::InstancedActors::Debug::DebugDrawModifierVolumeAddedToManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 45 · prototype

```
void UE::InstancedActors::Debug::DebugDrawModifierVolumeAddedToManager(const int32 & DebugDrawMode,const AInstancedActorsManager & Manager,const UInstancedActorsModifierVolumeComponent & AddedModifierVolume)
```

[Разбор связанной реализации](symbols-0663.md#sym-662312)

<a id="sym-662738"></a>

## UE::InstancedActors::Debug::DebugDrawLocation

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 48 · function

```
void UE::InstancedActors::Debug::DebugDrawLocation(const int32 & DebugDrawMode,const UWorld * World,const UObject * LogOwner,const CategoryType & CategoryName,ELogVerbosity::Type Verbosity,const FVector & Location,float Size,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 48–63

```
50 Если (ShouldDebugDraw(DebugDrawMode))
52   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
53     Вызывает ::DrawDebugPoint(World, Location, Size, Color, /*bPersistent*/true)
56 Если (ShouldVisLog(DebugDrawMode))
58   Ветка препроцессора — #if ENABLE_VISUAL_LOG
60     Если (FVisualLogger::IsRecording())
60       Вызывает FVisualLogger::LocationLogf(LogOwner, CategoryName, Verbosity, Location, Size, Color, Fmt, Args...)
```

<a id="sym-662739"></a>

## UE::InstancedActors::Debug::DebugDrawSphere

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 66 · function

```
void UE::InstancedActors::Debug::DebugDrawSphere(const int32 & DebugDrawMode,const UWorld * World,const UObject * LogOwner,const CategoryType & CategoryName,ELogVerbosity::Type Verbosity,const FSphere & Sphere,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 66–81

```
68 Если (ShouldDebugDraw(DebugDrawMode))
70   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
71     Вызывает ::DrawDebugSphere(World, Sphere.Center, Sphere.W, /*Segments*/10, Color, /*bPersistent*/true)
74 Если (ShouldVisLog(DebugDrawMode))
76   Ветка препроцессора — #if ENABLE_VISUAL_LOG
78     Если (FVisualLogger::IsRecording())
78       Вызывает FVisualLogger::SphereLogf(LogOwner, CategoryName, Verbosity, Sphere.Center, Sphere.W, Color, /*bWireframe = */false, Fmt, Args...)
```

<a id="sym-662740"></a>

## UE::InstancedActors::Debug::DrawDebugSolidBox

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebug.h, строка 84 · function

```
void UE::InstancedActors::Debug::DrawDebugSolidBox(const int32 & DebugDrawMode,const UWorld * World,const UObject * LogOwner,const CategoryType & CategoryName,ELogVerbosity::Type Verbosity,const FBox & Box,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 84–99

```
86 Если (ShouldDebugDraw(DebugDrawMode))
88   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
89     Вызывает ::DrawDebugSolidBox(World, Box, Color, FTransform::Identity, /*bPersistent*/true)
92 Если (ShouldVisLog(DebugDrawMode))
94   Ветка препроцессора — #if ENABLE_VISUAL_LOG
96     Если (FVisualLogger::IsRecording())
96       Вызывает FVisualLogger::BoxLogf(LogOwner, CategoryName, Verbosity, Box, FMatrix::Identity, Color, /*bWireframe = */false, Fmt, Args...)
```

<a id="sym-662741"></a>

## UInstancedActorsDebugProcessor::UInstancedActorsDebugProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebugProcessor.h, строка 19 · prototype

```
UInstancedActorsDebugProcessor::UInstancedActorsDebugProcessor()
```

[Разбор связанной реализации](symbols-0663.md#sym-662318)

<a id="sym-662742"></a>

## UInstancedActorsDebugProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebugProcessor.h, строка 21 · prototype

```
void UInstancedActorsDebugProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662319)

<a id="sym-662743"></a>

## UInstancedActorsDebugProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsDebugProcessor.h, строка 23 · prototype

```
void UInstancedActorsDebugProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0663.md#sym-662320)

<a id="sym-662744"></a>

## FInstancedActorsInstanceIndex::FInstancedActorsInstanceIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 25 · prototype

```
FInstancedActorsInstanceIndex::FInstancedActorsInstanceIndex()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-662745"></a>

## FInstancedActorsInstanceIndex::FInstancedActorsInstanceIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 26 · function

```
FInstancedActorsInstanceIndex::FInstancedActorsInstanceIndex(const int32 InIndex)
```

AST · строки 26–30

```
28 Вызывает check(InIndex >= 0 && InIndex <= INSTANCED_INDEX_MAX)
29 Записывает в Index значение InIndex
```

<a id="sym-662746"></a>

## operator <<

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,FInstancedActorsInstanceIndex & InstanceIndex)
```

Границы Ctags · строки 32–36

```
34 Операция — Ar << InstanceIndex.Index
35 Возвращает Ar
```

<a id="sym-662747"></a>

## operator <<

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 38 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FInstancedActorsInstanceIndex & InstanceIndex)
```

AST · строки 38–41

```
40 Операция — Slot << InstanceIndex.Index
```

<a id="sym-662748"></a>

## GetTypeHash

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 43 · function

```
uint32 GetTypeHash(const FInstancedActorsInstanceIndex & InstanceIndex)
```

Возвращает результат uint32 с аргументами InstanceIndex.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает uint32(InstanceIndex.Index)
```

<a id="sym-662749"></a>

## FInstancedActorsInstanceIndex::IsValid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 48 · function

```
bool FInstancedActorsInstanceIndex::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INSTANCED_INDEX_NONE.

AST · строки 48–48

```
48 Возвращает Index != INSTANCED_INDEX_NONE
```

<a id="sym-662750"></a>

## FInstancedActorsInstanceIndex::GetDebugName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 51 · prototype

```
UE_API FString FInstancedActorsInstanceIndex::GetDebugName() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662323)

Комментарий исходника

```
Returns a string suitable for debug logging to identify this instance.
```

<a id="sym-662751"></a>

## FInstancedActorsInstanceIndex::operator ==

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 53 · prototype

```
bool FInstancedActorsInstanceIndex::operator ==(const FInstancedActorsInstanceIndex &) const
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-662752"></a>

## FInstancedActorsInstanceIndex::GetIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 55 · function

```
int32 FInstancedActorsInstanceIndex::GetIndex() const
```

AST · строки 55–55

```
55 Возвращает Index
```

<a id="sym-662753"></a>

## FInstancedActorsInstanceIndex::BuildCompositeIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 57 · function

```
int32 FInstancedActorsInstanceIndex::BuildCompositeIndex(const uint16 InstanceDataID,const int32 InstanceIndex)
```

AST · строки 57–65

```
59 Вызывает check(InstanceIndex >= 0 && InstanceIndex <= INSTANCED_INDEX_MAX)
61 Объявляет — const uint32 HighBits = InstanceDataID;
62 Объявляет — const uint32 LowBits = InstanceIndex;
63 Вызывает check(LowBits <= MAX_uint16)
64 Возвращает static_cast<int32>((HighBits << InstanceIndexBits) | LowBits)
```

<a id="sym-662754"></a>

## FInstancedActorsInstanceIndex::ExtractInstanceDataID

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 67 · function

```
int32 FInstancedActorsInstanceIndex::ExtractInstanceDataID(const int32 CompositeIndex)
```

AST · строки 67–70

```
69 Возвращает CompositeIndex >> InstanceIndexBits
```

<a id="sym-662755"></a>

## FInstancedActorsInstanceIndex::ExtractInternalInstanceIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 72 · function

```
int32 FInstancedActorsInstanceIndex::ExtractInternalInstanceIndex(const int32 CompositeIndex)
```

AST · строки 72–75

```
74 Возвращает (CompositeIndex & InstanceIndexMask)
```

<a id="sym-662756"></a>

## FInstancedActorsInstanceHandle::FInstancedActorsInstanceHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 101 · prototype

```
FInstancedActorsInstanceHandle::FInstancedActorsInstanceHandle()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-662757"></a>

## FInstancedActorsInstanceHandle::FInstancedActorsInstanceHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 102 · prototype

```
UE_API FInstancedActorsInstanceHandle::FInstancedActorsInstanceHandle(UInstancedActorsData & InInstancedActorData,FInstancedActorsInstanceIndex InIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662322)

<a id="sym-662758"></a>

## FInstancedActorsInstanceHandle::GetInstanceActorData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 104 · function

```
UInstancedActorsData * FInstancedActorsInstanceHandle::GetInstanceActorData() const
```

Возвращает результат InstancedActorData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает InstancedActorData.Get()
```

<a id="sym-662759"></a>

## FInstancedActorsInstanceHandle::GetInstanceActorDataChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 105 · prototype

```
UE_API UInstancedActorsData & FInstancedActorsInstanceHandle::GetInstanceActorDataChecked() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662325)

<a id="sym-662760"></a>

## FInstancedActorsInstanceHandle::GetManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 107 · prototype

```
UE_API AInstancedActorsManager * FInstancedActorsInstanceHandle::GetManager() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662326)

<a id="sym-662761"></a>

## FInstancedActorsInstanceHandle::GetManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 108 · prototype

```
UE_API AInstancedActorsManager & FInstancedActorsInstanceHandle::GetManagerChecked() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662327)

<a id="sym-662762"></a>

## FInstancedActorsInstanceHandle::IsValid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 110 · prototype

```
UE_API bool FInstancedActorsInstanceHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662324)

<a id="sym-662763"></a>

## FInstancedActorsInstanceHandle::GetDebugName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 113 · prototype

```
UE_API FString FInstancedActorsInstanceHandle::GetDebugName() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662328)

Комментарий исходника

```
Returns a string suitable for debug logging to identify this instance.
```

<a id="sym-662764"></a>

## FInstancedActorsInstanceHandle::operator ==

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 115 · prototype

```
bool FInstancedActorsInstanceHandle::operator ==(const FInstancedActorsInstanceHandle &) const
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-662765"></a>

## FInstancedActorsInstanceHandle::GetInstanceIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 116 · function

```
FInstancedActorsInstanceIndex FInstancedActorsInstanceHandle::GetInstanceIndex() const
```

AST · строки 116–116

```
116 Возвращает Index
```

<a id="sym-662766"></a>

## FInstancedActorsInstanceHandle::GetIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 117 · function

```
int32 FInstancedActorsInstanceHandle::GetIndex() const
```

Возвращает результат Index.GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает Index.GetIndex()
```

<a id="sym-662767"></a>

## FInstancedActorsInstanceHandle::Reset

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIndex.h, строка 119 · function

```
void FInstancedActorsInstanceHandle::Reset()
```

AST · строки 119–123

```
121 Записывает в InstancedActorData значение nullptr
122 Записывает в Index значение FInstancedActorsInstanceIndex()
```

<a id="sym-662768"></a>

## UInstancedActorsInitializerProcessor::UInstancedActorsInitializerProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsInitializerProcessor.h, строка 27 · prototype

```
UInstancedActorsInitializerProcessor::UInstancedActorsInitializerProcessor()
```

[Разбор связанной реализации](symbols-0663.md#sym-662330)

<a id="sym-662769"></a>

## UInstancedActorsInitializerProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsInitializerProcessor.h, строка 30 · prototype

```
void UInstancedActorsInitializerProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662331)

<a id="sym-662770"></a>

## UInstancedActorsInitializerProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsInitializerProcessor.h, строка 31 · prototype

```
void UInstancedActorsInitializerProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0663.md#sym-662333)

<a id="sym-662771"></a>

## FInstancedActorsIterationContext::~FInstancedActorsIterationContext

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIteration.h, строка 30 · prototype

```
UE_API FInstancedActorsIterationContext::~FInstancedActorsIterationContext()
```

[Разбор связанной реализации](symbols-0663.md#sym-662335)

Комментарий исходника

```
Destructor to ensure no pending actions remain
```

<a id="sym-662772"></a>

## FInstancedActorsIterationContext::RemoveInstanceDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIteration.h, строка 40 · prototype

```
UE_API void FInstancedActorsIterationContext::RemoveInstanceDeferred(const FInstancedActorsInstanceHandle & InstanceHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662336)

Комментарий исходника

```
Safely marks InstanceHandle for destruction at the end of iteration, to ensure iteration
order isn't affected.
Note: These deletions will NOT be be persisted as if a player had performed them, rather the deletions will
      make it as if the items were never present.
Note: This is safe to call before entity spawning as source instance data will simply be invalidated,
      preventing later entity spawning.
```

<a id="sym-662773"></a>

## FInstancedActorsIterationContext::RemoveAllInstancesDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIteration.h, строка 50 · prototype

```
UE_API void FInstancedActorsIterationContext::RemoveAllInstancesDeferred(UInstancedActorsData & InstanceData)
```

[Разбор связанной реализации](symbols-0663.md#sym-662337)

Комментарий исходника

```
Safely marks all instances in InstanceData for destruction at the end of iteration, to ensure iteration
order isn't affected.
Note: These deletions will NOT be be persisted as if a player had performed them, rather the deletions will
      make it as if the items were never present.
Note: This is safe to call before entity spawning as source instance data will simply be invalidated,
      preventing later entity spawning.
```

<a id="sym-662774"></a>

## FInstancedActorsIterationContext::RemoveAllInstancesDeferred

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIteration.h, строка 60 · prototype

```
UE_API void FInstancedActorsIterationContext::RemoveAllInstancesDeferred(AInstancedActorsManager & Manager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662338)

Комментарий исходника

```
Safely marks all instances in Manager for destruction at the end of iteration, to ensure iteration
order isn't affected.
Note: These deletions will NOT be be persisted as if a player had performed them, rather the deletions will
      make it as if the items were never present.
Note: This is safe to call before entity spawning as source instance data will simply be invalidated,
      preventing later entity spawning.
```

<a id="sym-662775"></a>

## FInstancedActorsIterationContext::FlushDeferredActions

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIteration.h, строка 63 · prototype

```
UE_API void FInstancedActorsIterationContext::FlushDeferredActions()
```

[Разбор связанной реализации](symbols-0663.md#sym-662339)

Комментарий исходника

```
Perform deferred instance removals *
```

<a id="sym-662776"></a>

## FScopedInstancedActorsIterationContext::~FScopedInstancedActorsIterationContext

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsIteration.h, строка 75 · function

```
FScopedInstancedActorsIterationContext::~FScopedInstancedActorsIterationContext()
```

Передаёт управление FlushDeferredActions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает FlushDeferredActions()
```

<a id="sym-662777"></a>

## UE::InstancedActors::PassesBoundsTest

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 51 · prototype

```
bool UE::InstancedActors::PassesBoundsTest(const TBoundsType & QueryBounds,EBoundsTestType BoundsTestType,const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-662778"></a>

## AInstancedActorsManager::AInstancedActorsManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 75 · prototype

```
UE_API AInstancedActorsManager::AInstancedActorsManager()
```

[Разбор связанной реализации](symbols-0663.md#sym-662344)

<a id="sym-662779"></a>

## AInstancedActorsManager::OnAddedToSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 83 · prototype

```
UE_API void AInstancedActorsManager::OnAddedToSubsystem(UInstancedActorsSubsystem & InInstancedActorSubsystem,FInstancedActorsManagerHandle InManagerHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662347)

Комментарий исходника

```
Adds modifiers already registered with InInstancedActorSubsystem and either calls InitializeModifyAndSpawnEntities to spawn
entities immediately, or schedules deferred call by InInstancedActorSubsystem if IA.DeferSpawnEntities is enabled.
Called either in BeginPlay if InInstancedActorSubsystem was already initialized or latently once it is, in
UInstancedActorsSubsystem::Initialize
```

<a id="sym-662780"></a>

## AInstancedActorsManager::GetManagerHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 85 · prototype

```
FInstancedActorsManagerHandle AInstancedActorsManager::GetManagerHandle() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662858)

<a id="sym-662781"></a>

## AInstancedActorsManager::SetupLoadedInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 91 · prototype

```
UE_API void AInstancedActorsManager::SetupLoadedInstances()
```

[Разбор связанной реализации](symbols-0663.md#sym-662353)

Комментарий исходника

```
Performs setup after all Instances have been loaded. Canonically called from PostLoad(), but may need to be called manually
if this AInstancedActorsManager is created at cook/runtime
```

<a id="sym-662782"></a>

## AInstancedActorsManager::InitializeModifyAndSpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 99 · prototype

```
UE_API void AInstancedActorsManager::InitializeModifyAndSpawnEntities()
```

[Разбор связанной реализации](symbols-0663.md#sym-662349)

Комментарий исходника

```
Initializes all PerActorClassInstanceData, applies pre-spawn modifiers, spawns entities then applies post-spawn modifiers.

Called either directly in OnAddedToSubsystem or deferred and time-sliced in UInstancedActorsSubsystem::Tick if
IA.DeferSpawnEntities is enabled.
```

<a id="sym-662783"></a>

## AInstancedActorsManager::HasSpawnedEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 102 · prototype

```
bool AInstancedActorsManager::HasSpawnedEntities() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662860)

Комментарий исходника

```
@return true if InstanceTransforms have been consumed to spawn Mass entities in InitializeModifyAndSpawnEntities
```

<a id="sym-662784"></a>

## AInstancedActorsManager::AddActorInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 106 · prototype

```
UE_API FInstancedActorsInstanceHandle AInstancedActorsManager::AddActorInstance(TSubclassOf<AActor> ActorClass,FTransform InstanceTransform,bool bWorldSpace=true,const FInstancedActorsTagSet & AdditionalInstanceTags=FInstancedActorsTagSet ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662366)

Комментарий исходника

```
Adds an instance of ActorClass at InstanceTransform location to instance data
```

<a id="sym-662785"></a>

## AInstancedActorsManager::RemoveActorInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 119 · prototype

```
UE_API bool AInstancedActorsManager::RemoveActorInstance(const FInstancedActorsInstanceHandle & InstanceToRemove)
```

[Разбор связанной реализации](symbols-0663.md#sym-662367)

Комментарий исходника

```
Removes all instance data for InstanceHandle.

This simply adds this instance to a FreeList which incurs extra cost to process at runtime before instance spawning.

Note: By default UInstancedActorsSubsystem::RemoveActorInstance will destroy empty managers on
last instance removal, implicitly clearing this for subsequent instance adds which would create
a fresh manager.

@see IA.CompactInstances console command
```

<a id="sym-662786"></a>

## AInstancedActorsManager::FindInstanceDataByID

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 123 · prototype

```
UE_API UInstancedActorsData * AInstancedActorsManager::FindInstanceDataByID(uint16 InstanceDataID) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662368)

Комментарий исходника

```
Searches PerActorClassInstanceData, returning the IAD with matching UInstancedActorsData::ID, if any(nullptr otherwise)
```

<a id="sym-662787"></a>

## AInstancedActorsManager::GetAllInstanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 126 · prototype

```
TConstArrayView<TObjectPtr<UInstancedActorsData>> AInstancedActorsManager::GetAllInstanceData() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662861)

Комментарий исходника

```
@return the full set of instance data for this manager
```

<a id="sym-662788"></a>

## AInstancedActorsManager::RuntimeRemoveAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 136 · prototype

```
UE_API void AInstancedActorsManager::RuntimeRemoveAllInstances()
```

[Разбор связанной реализации](symbols-0663.md#sym-662369)

Комментарий исходника

```
Removes all instances as if they were never present i.e: these removals are not persisted as
if made by a player.
Prior to entity spawning this simply invalidates InstanceTransforms entries, post entity spawning this
destroys spawned entities.

Note: Any RuntimeRemoveInstances that have already been removed are safely skipped.
```

<a id="sym-662789"></a>

## AInstancedActorsManager::GetNumValidInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 139 · prototype

```
UE_API int32 AInstancedActorsManager::GetNumValidInstances() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662388)

Комментарий исходника

```
@return the current valid instance count (i.e: NumInstances - FreeList.Num()) sum for all instance datas
```

<a id="sym-662790"></a>

## AInstancedActorsManager::HasAnyValidInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 141 · prototype

```
UE_API bool AInstancedActorsManager::HasAnyValidInstances() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662389)

<a id="sym-662791"></a>

## AInstancedActorsManager::IsValidInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 147 · prototype

```
UE_API bool AInstancedActorsManager::IsValidInstance(const FInstancedActorsInstanceHandle & InstanceHandle) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662390)

Комментарий исходника

```
@return true if InstanceHandle refers to this manager and we have current information for an
instance at InstanceHandle.InstanceIndex in InstanceHandle.InstancedActorData
```

<a id="sym-662792"></a>

## AInstancedActorsManager::GetInstanceBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 150 · prototype

```
FBox AInstancedActorsManager::GetInstanceBounds() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662859)

Комментарий исходника

```
@return world space cumulative instance bounds. Only valid after BeginPlay.
```

<a id="sym-662793"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 172 · prototype

```
UE_API bool AInstancedActorsManager::ForEachInstance(FInstanceOperationFunc Operation) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662372)

Комментарий исходника

```
Call InOperation for each valid instance in this manager. Prior to entity spawning in BeginPlay, this iterates valid UInstancedActorsData::InstanceTransforms.
Once entities have been spawned, UInstancedActorsData::Entities are iterated.
@param Operation Function to call for each instance found within QueryBounds
@return false if InOperation ever returned false to break iteration, true otherwise.
```

<a id="sym-662794"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 173 · prototype

```
UE_API bool AInstancedActorsManager::ForEachInstance(FInstanceOperationFunc Operation,FInstancedActorsIterationContext & IterationContext,TOptional<FInstancedActorDataPredicateFunc> InstancedActorDataPredicate=TOptional<FInstancedActorDataPredicateFunc> ()) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662373)

<a id="sym-662795"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 183 · prototype

```
bool AInstancedActorsManager::ForEachInstance(const TBoundsType & QueryBounds,FInstanceOperationFunc InOperation) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662375)

Комментарий исходника

```
Call InOperation for each valid instance in this manager whose location falls within QueryBounds. Prior to entity spawning in BeginPlay, this iterates valid
UInstancedActorsData::InstanceTransforms. Once entities have been spawned, UInstancedActorsData::Entities are iterated.
@param QueryBounds A world space FBox or FSphere to test instance locations against using QueryBounds.IsInside(InstanceLocation)
@param InOperation Function to call for each instance found within QueryBounds
@return false if InOperation ever returned false to break iteration, true otherwise.
```

<a id="sym-662796"></a>

## AInstancedActorsManager::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 185 · prototype

```
bool AInstancedActorsManager::ForEachInstance(const TBoundsType & QueryBounds,FInstanceOperationFunc InOperation,FInstancedActorsIterationContext & IterationContext,TOptional<FInstancedActorDataPredicateFunc> InstancedActorDataPredicate=TOptional<FInstancedActorDataPredicateFunc> ()) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662376)

<a id="sym-662797"></a>

## AInstancedActorsManager::HasInstancesOfClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 195 · prototype

```
UE_API bool AInstancedActorsManager::HasInstancesOfClass(const FBox & QueryBounds,TSubclassOf<AActor> ActorClass,const bool bTestActorsIfSpawned=false,const EInstancedActorsBulkLODMask AllowedLODs=EInstancedActorsBulkLODMask::All) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662382)

Комментарий исходника

```
Checks whether there are any instanced actors within this manager, representing ActorClass or its subclasses inside QueryBounds.
The check doesn't differentiate between hydrated and dehydrated actors (i.e. whether there's an actor instance
associated with the instance or not).
@param bTestActorsIfSpawned if true then when an instance is found to overlap given bounds, and it has an actor 
spawned associated with it, then the actor itself will be tested against the bounds for more precise test.
```

<a id="sym-662798"></a>

## AInstancedActorsManager::IsInstanceInsideBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 203 · prototype

```
UE::InstancedActors::EInsideBoundsTestResult AInstancedActorsManager::IsInstanceInsideBounds(const TBoundsType & QueryBounds,const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform)
```

Комментарий исходника

```
Determines whether the actor instance given by InstanceHandle overlaps QueryBounds. The test involves calculating 
bounding box of the actor representation of the given instance (i.e. it's not only the transform that's being tested).
```

<a id="sym-662799"></a>

## AInstancedActorsManager::AuditInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 207 · prototype

```
UE_API void AInstancedActorsManager::AuditInstances(FOutputDevice & Ar,bool bDebugDraw=false,float DebugDrawDuration=10.0f) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662386)

Комментарий исходника

```
Outputs instance metrics to Ar
```

<a id="sym-662800"></a>

## AInstancedActorsManager::CompactInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 210 · prototype

```
UE_API void AInstancedActorsManager::CompactInstances(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0663.md#sym-662387)

Комментарий исходника

```
Called by IA.CompactInstances console command to fully remove FreeList instances
```

<a id="sym-662801"></a>

## AInstancedActorsManager::AddModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 212 · prototype

```
UE_API void AInstancedActorsManager::AddModifierVolume(UInstancedActorsModifierVolumeComponent & ModifierVolume)
```

[Разбор связанной реализации](symbols-0663.md#sym-662391)

<a id="sym-662802"></a>

## AInstancedActorsManager::RemoveModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 213 · prototype

```
UE_API void AInstancedActorsManager::RemoveModifierVolume(UInstancedActorsModifierVolumeComponent & ModifierVolume)
```

[Разбор связанной реализации](symbols-0663.md#sym-662392)

<a id="sym-662803"></a>

## AInstancedActorsManager::RemoveAllModifierVolumes

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 214 · prototype

```
UE_API void AInstancedActorsManager::RemoveAllModifierVolumes()
```

[Разбор связанной реализации](symbols-0663.md#sym-662393)

<a id="sym-662804"></a>

## AInstancedActorsManager::RequestPersistentDataSave

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 217 · prototype

```
UE_API void AInstancedActorsManager::RequestPersistentDataSave()
```

[Разбор связанной реализации](symbols-0663.md#sym-662397)

Комментарий исходника

```
Request the persistent data system to re-save this managers persistent data
```

<a id="sym-662805"></a>

## AInstancedActorsManager::CalculateBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 220 · prototype

```
UE_API FBox AInstancedActorsManager::CalculateBounds(TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-0663.md#sym-662395)

Комментарий исходника

```
Helper function to deduce appropriate instanced static mesh bounds for ActorClass
```

<a id="sym-662806"></a>

## AInstancedActorsManager::GetMassEntityManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 223 · prototype

```
TSharedPtr<FMassEntityManager> AInstancedActorsManager::GetMassEntityManager() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662862)

Комментарий исходника

```
@return the Mass entity manager used to spawn entities. Valid only after BeginPlay
```

<a id="sym-662807"></a>

## AInstancedActorsManager::GetMassEntityManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 224 · prototype

```
FMassEntityManager & AInstancedActorsManager::GetMassEntityManagerChecked() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662863)

<a id="sym-662808"></a>

## AInstancedActorsManager::GetInstancedActorSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 227 · prototype

```
UInstancedActorsSubsystem * AInstancedActorsManager::GetInstancedActorSubsystem() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662864)

Комментарий исходника

```
@return the Instanced Actor Subsystem this Manager is registered with. Valid only after BeginPlay
```

<a id="sym-662809"></a>

## AInstancedActorsManager::GetInstancedActorSubsystemChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 228 · prototype

```
UInstancedActorsSubsystem & AInstancedActorsManager::GetInstancedActorSubsystemChecked() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662865)

<a id="sym-662810"></a>

## AInstancedActorsManager::GetDefaultGridSize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 232 · prototype

```
UE_API uint32 AInstancedActorsManager::GetDefaultGridSize(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662358)

<a id="sym-662811"></a>

## AInstancedActorsManager::GetGridGuid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 233 · prototype

```
UE_API FGuid AInstancedActorsManager::GetGridGuid() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662359)

<a id="sym-662812"></a>

## AInstancedActorsManager::SetGridGuid

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 234 · prototype

```
UE_API void AInstancedActorsManager::SetGridGuid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0663.md#sym-662360)

<a id="sym-662813"></a>

## AInstancedActorsManager::UpdateInstanceStats

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 238 · prototype

```
UE_API void AInstancedActorsManager::UpdateInstanceStats(int32 InstanceCount,EInstancedActorsBulkLOD LODMode,bool Increment)
```

[Разбор связанной реализации](symbols-0663.md#sym-662396)

<a id="sym-662814"></a>

## AInstancedActorsManager::RegisterInstanceDatasComponents

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 243 · prototype

```
UE_API void AInstancedActorsManager::RegisterInstanceDatasComponents(const UInstancedActorsData & InstanceData,TConstArrayView<TObjectPtr<UInstancedStaticMeshComponent>> Components)
```

[Разбор связанной реализации](symbols-0663.md#sym-662400)

Комментарий исходника

```
Registers Components as related to InstanceData for IActorInstanceManagerInterface-related purposes.
```

<a id="sym-662815"></a>

## AInstancedActorsManager::UnregisterInstanceDatasComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 249 · prototype

```
UE_API void AInstancedActorsManager::UnregisterInstanceDatasComponent(UInstancedStaticMeshComponent & Component)
```

[Разбор связанной реализации](symbols-0663.md#sym-662401)

Комментарий исходника

```
Unregisters Component from IActorInstanceManagerInterface-related tracking. Note that the function will assert
whether the Component has been registered in the first place
```

<a id="sym-662816"></a>

## AInstancedActorsManager::CreateISMComponents

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 251 · prototype

```
UE_API void AInstancedActorsManager::CreateISMComponents(const FInstancedActorsVisualizationDesc & VisualizationDesc,FConstSharedStruct SharedSettings,TArray<TObjectPtr<UInstancedStaticMeshComponent>> & OutComponents,const bool bEditorPreviewISMCs=false)
```

[Разбор связанной реализации](symbols-0663.md#sym-662402)

<a id="sym-662817"></a>

## AInstancedActorsManager::Serialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 255 · prototype

```
UE_API void AInstancedActorsManager::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-0663.md#sym-662354)

Комментарий исходника

```
~ Begin UObject Overrides
```

<a id="sym-662818"></a>

## AInstancedActorsManager::RequestActorSave

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 260 · function

```
void AInstancedActorsManager::RequestActorSave(AActor * Actor)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-662819"></a>

## AInstancedActorsManager::OnInitializeModifyAndSpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 262 · function

```
void AInstancedActorsManager::OnInitializeModifyAndSpawnEntities()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-662820"></a>

## AInstancedActorsManager::OnReplicationStartedForIris

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 265 · prototype

```
UE_API void AInstancedActorsManager::OnReplicationStartedForIris(const FOnReplicationStartedParams &)
```

[Разбор связанной реализации](symbols-0663.md#sym-662345)

Комментарий исходника

```
~ Begin AActor Overrides
```

<a id="sym-662821"></a>

## AInstancedActorsManager::BeginPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 266 · prototype

```
UE_API void AInstancedActorsManager::BeginPlay()
```

[Разбор связанной реализации](symbols-0663.md#sym-662346)

<a id="sym-662822"></a>

## AInstancedActorsManager::EndPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 267 · prototype

```
UE_API void AInstancedActorsManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0663.md#sym-662350)

<a id="sym-662823"></a>

## AInstancedActorsManager::IsHLODRelevant

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 268 · prototype

```
UE_API bool AInstancedActorsManager::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662351)

<a id="sym-662824"></a>

## AInstancedActorsManager::PostLoad

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 269 · prototype

```
UE_API void AInstancedActorsManager::PostLoad()
```

[Разбор связанной реализации](symbols-0663.md#sym-662352)

<a id="sym-662825"></a>

## AInstancedActorsManager::IsUserManaged

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 271 · function

```
bool AInstancedActorsManager::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–271

```
271 Возвращает true
```

<a id="sym-662826"></a>

## AInstancedActorsManager::GetStreamingBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 272 · prototype

```
UE_API void AInstancedActorsManager::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662357)

<a id="sym-662827"></a>

## AInstancedActorsManager::ConvertCollisionIndexToInstanceIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 277 · prototype

```
UE_API int32 AInstancedActorsManager::ConvertCollisionIndexToInstanceIndex(int32 InIndex,const UPrimitiveComponent * RelevantComponent) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662404)

Комментарий исходника

```
~ Begin IActorInstanceManagerInterface Overrides
```

<a id="sym-662828"></a>

## AInstancedActorsManager::FindActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 278 · prototype

```
UE_API AActor * AInstancedActorsManager::FindActor(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662407)

<a id="sym-662829"></a>

## AInstancedActorsManager::FindOrCreateActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 279 · prototype

```
UE_API AActor * AInstancedActorsManager::FindOrCreateActor(const FActorInstanceHandle & Handle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662408)

<a id="sym-662830"></a>

## AInstancedActorsManager::GetRepresentedClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 280 · prototype

```
UE_API UClass * AInstancedActorsManager::GetRepresentedClass(const int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662409)

<a id="sym-662831"></a>

## AInstancedActorsManager::GetLevelForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 281 · prototype

```
UE_API ULevel * AInstancedActorsManager::GetLevelForInstance(const int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662410)

<a id="sym-662832"></a>

## AInstancedActorsManager::GetTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 282 · prototype

```
UE_API FTransform AInstancedActorsManager::GetTransform(const FActorInstanceHandle & Handle) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662411)

<a id="sym-662833"></a>

## AInstancedActorsManager::SerializeInstancePersistenceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 292 · prototype

```
UE_API void AInstancedActorsManager::SerializeInstancePersistenceData(FStructuredArchive::FRecord Record,UInstancedActorsData * InstanceData,int64 TimeDelta) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662355)

Комментарий исходника

```
Called by Serialize for SaveGame archives to save / load IAD persistence data
@param Record		The archive record to read / write IAD save data to
@param InstanceData	The InstanceData to serialize from / to. May be nullptr when loading if Record's IAD has been removed since saving.
						In this case, we still need to read Record to seek the archive past this IAD record consistently.
@param TimeDelta		Real time in seconds since serialization (0 when saving)
```

<a id="sym-662834"></a>

## AInstancedActorsManager::DespawnAllEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 295 · prototype

```
UE_API void AInstancedActorsManager::DespawnAllEntities()
```

[Разбор связанной реализации](symbols-0663.md#sym-662370)

Комментарий исходника

```
Despawns all entities spawned by individual UInstancedActorsData instances.
```

<a id="sym-662835"></a>

## AInstancedActorsManager::DespawnAllEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 298 · prototype

```
UE_API void AInstancedActorsManager::DespawnAllEntities(bool bIsSwitchingSubsystems)
```

[Разбор связанной реализации](symbols-0663.md#sym-662371)

<a id="sym-662836"></a>

## AInstancedActorsManager::TryRunPendingModifiers

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 304 · prototype

```
UE_API void AInstancedActorsManager::TryRunPendingModifiers()
```

[Разбор связанной реализации](symbols-0663.md#sym-662394)

Комментарий исходника

```
Attempts to run any 'pending' modifiers in ModifierVolumes where are appropriate to run given HasSpawnedEntities
Called in BeginPlay prior to, and then again after SpawnEntities. Also called in AddModifierVolume.
@see UInstancedActorsModifierBase::bRequiresSpawnedEntities
```

<a id="sym-662837"></a>

## AInstancedActorsManager::OnPersistentDataRestored

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 307 · prototype

```
UE_API void AInstancedActorsManager::OnPersistentDataRestored()
```

[Разбор связанной реализации](symbols-0663.md#sym-662398)

Комментарий исходника

```
Called when persistent data has been applied / restored
```

<a id="sym-662838"></a>

## AInstancedActorsManager::CalculateLocalInstanceBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 310 · prototype

```
UE_API FBox AInstancedActorsManager::CalculateLocalInstanceBounds() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662399)

Комментарий исходника

```
Calculate cumulative local space instance bounds for all PerActorClassInstanceData
```

<a id="sym-662839"></a>

## AInstancedActorsManager::GetOrCreateActorInstanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 315 · prototype

```
UE_API UInstancedActorsData & AInstancedActorsManager::GetOrCreateActorInstanceData(TSubclassOf<AActor> ActorClass,const FInstancedActorsTagSet & AdditionalInstanceTags,bool bCreateEditorPreviewISMCs=true)
```

[Разбор связанной реализации](symbols-0663.md#sym-662363)

Комментарий исходника

```
Helper function to create and initialize per-actor-class UInstancedActorsData's, optionally further partitioned by AdditionalInstanceTags
```

<a id="sym-662840"></a>

## AInstancedActorsManager::CreateNextInstanceActorData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 318 · prototype

```
UE_API UInstancedActorsData * AInstancedActorsManager::CreateNextInstanceActorData(TSubclassOf<AActor> ActorClass,const FInstancedActorsTagSet & AdditionalInstanceTags)
```

[Разбор связанной реализации](symbols-0663.md#sym-662361)

<a id="sym-662841"></a>

## AInstancedActorsManager::PreRegisterAllComponents

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 321 · prototype

```
UE_API void AInstancedActorsManager::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0663.md#sym-662365)

Комментарий исходника

```
Used to set the right properties on the editor ISMCs so we can do per-instance selection.
```

<a id="sym-662842"></a>

## AInstancedActorsManager::SetUpEditorPreviewISMComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 325 · prototype

```
UE_API void AInstancedActorsManager::SetUpEditorPreviewISMComponent(TNotNull<UInstancedStaticMeshComponent * > ISMComponent)
```

[Разбор связанной реализации](symbols-0663.md#sym-662403)

Комментарий исходника

```
Configures given ISMComponent for editor-preview purposes
```

<a id="sym-662843"></a>

## AInstancedActorsManager::GetSMInstanceDisplayName

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 402 · prototype

```
UE_API FText AInstancedActorsManager::GetSMInstanceDisplayName(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662412)

Комментарий исходника

```
~ Begin ISMInstanceManager Overrides
```

<a id="sym-662844"></a>

## AInstancedActorsManager::GetSMInstanceTooltip

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 403 · prototype

```
UE_API FText AInstancedActorsManager::GetSMInstanceTooltip(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662413)

<a id="sym-662845"></a>

## AInstancedActorsManager::CanEditSMInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 404 · prototype

```
UE_API bool AInstancedActorsManager::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662414)

<a id="sym-662846"></a>

## AInstancedActorsManager::CanMoveSMInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 405 · prototype

```
UE_API bool AInstancedActorsManager::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662415)

<a id="sym-662847"></a>

## AInstancedActorsManager::GetSMInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 406 · prototype

```
UE_API bool AInstancedActorsManager::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662416)

<a id="sym-662848"></a>

## AInstancedActorsManager::SetSMInstanceTransform

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 407 · prototype

```
UE_API bool AInstancedActorsManager::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-0663.md#sym-662417)

<a id="sym-662849"></a>

## AInstancedActorsManager::NotifySMInstanceMovementStarted

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 408 · prototype

```
UE_API void AInstancedActorsManager::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-0663.md#sym-662418)

<a id="sym-662850"></a>

## AInstancedActorsManager::NotifySMInstanceMovementOngoing

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 409 · prototype

```
UE_API void AInstancedActorsManager::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-0663.md#sym-662419)

<a id="sym-662851"></a>

## AInstancedActorsManager::NotifySMInstanceMovementEnded

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 410 · prototype

```
UE_API void AInstancedActorsManager::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-0663.md#sym-662420)

<a id="sym-662852"></a>

## AInstancedActorsManager::NotifySMInstanceSelectionChanged

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 411 · prototype

```
UE_API void AInstancedActorsManager::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-0663.md#sym-662421)

<a id="sym-662853"></a>

## AInstancedActorsManager::DeleteSMInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 412 · prototype

```
UE_API bool AInstancedActorsManager::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-0663.md#sym-662422)

<a id="sym-662854"></a>

## AInstancedActorsManager::DuplicateSMInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 413 · prototype

```
UE_API bool AInstancedActorsManager::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-0663.md#sym-662423)

<a id="sym-662855"></a>

## AInstancedActorsManager::FindActorInternal

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 420 · prototype

```
UE_API AActor * AInstancedActorsManager::FindActorInternal(const FActorInstanceHandle & Handle,FMassEntityView & OutEntityView,bool bEnsureOnMissingInstanceDataOrMassEntity) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662405)

Комментарий исходника

```
Try to extract the actor from the provided handle or from associated Mass Entity.
When unable to retrieve it returns nullptr but also the associated EntityView so caller could reuse it to create the actor.
```

<a id="sym-662856"></a>

## AInstancedActorsManager::GetActorForInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 422 · prototype

```
UE_API AActor * AInstancedActorsManager::GetActorForInstance(const UInstancedActorsData & InstanceData,const int32 InstancedActorIndex) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662406)

<a id="sym-662857"></a>

## AInstancedActorsManager::ActorInstanceHandleFromFSMInstanceId

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 424 · prototype

```
UE_API FInstancedActorsInstanceHandle AInstancedActorsManager::ActorInstanceHandleFromFSMInstanceId(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662424)

<a id="sym-662858"></a>

## AInstancedActorsManager::GetManagerHandle

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 431 · function

```
FInstancedActorsManagerHandle AInstancedActorsManager::GetManagerHandle() const
```

AST · строки 431–434

```
433 Возвращает ManagerHandle
```

<a id="sym-662859"></a>

## AInstancedActorsManager::GetInstanceBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 436 · function

```
FBox AInstancedActorsManager::GetInstanceBounds() const
```

AST · строки 436–439

```
438 Возвращает InstanceBounds
```

<a id="sym-662860"></a>

## AInstancedActorsManager::HasSpawnedEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 441 · function

```
bool AInstancedActorsManager::HasSpawnedEntities() const
```

AST · строки 441–444

```
443 Возвращает bHasSpawnedEntities
```

<a id="sym-662861"></a>

## AInstancedActorsManager::GetAllInstanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 446 · function

```
TConstArrayView<TObjectPtr<UInstancedActorsData>> AInstancedActorsManager::GetAllInstanceData() const
```

AST · строки 446–449

```
448 Возвращает PerActorClassInstanceData
```

<a id="sym-662862"></a>

## AInstancedActorsManager::GetMassEntityManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 451 · function

```
TSharedPtr<FMassEntityManager> AInstancedActorsManager::GetMassEntityManager() const
```

AST · строки 451–454

```
453 Возвращает MassEntityManager
```

<a id="sym-662863"></a>

## AInstancedActorsManager::GetMassEntityManagerChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 456 · function

```
FMassEntityManager & AInstancedActorsManager::GetMassEntityManagerChecked() const
```

Границы Ctags · строки 456–460

```
458 Вызывает check(MassEntityManager.IsValid())
459 Возвращает *MassEntityManager
```

<a id="sym-662864"></a>

## AInstancedActorsManager::GetInstancedActorSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 462 · function

```
UInstancedActorsSubsystem * AInstancedActorsManager::GetInstancedActorSubsystem() const
```

AST · строки 462–465

```
464 Возвращает InstancedActorSubsystem
```

<a id="sym-662865"></a>

## AInstancedActorsManager::GetInstancedActorSubsystemChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsManager.h, строка 467 · function

```
UInstancedActorsSubsystem & AInstancedActorsManager::GetInstancedActorSubsystemChecked() const
```

Границы Ctags · строки 467–471

```
469 Вызывает check(InstancedActorSubsystem)
470 Возвращает *InstancedActorSubsystem
```

<a id="sym-662866"></a>

## AInstancedActorsModifierVolume::AInstancedActorsModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolume.h, строка 22 · prototype

```
AInstancedActorsModifierVolume::AInstancedActorsModifierVolume(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662425)

<a id="sym-662867"></a>

## AInstancedActorsModifierVolume::GetModifierVolumeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolume.h, строка 24 · function

```
UInstancedActorsModifierVolumeComponent * AInstancedActorsModifierVolume::GetModifierVolumeComponent() const
```

AST · строки 24–27

```
26 Возвращает ModifierVolumeComponent
```

<a id="sym-662868"></a>

## AInstancedActorsRemovalModifierVolume::AInstancedActorsRemovalModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolume.h, строка 46 · prototype

```
AInstancedActorsRemovalModifierVolume::AInstancedActorsRemovalModifierVolume(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662426)

<a id="sym-662869"></a>

## UInstancedActorsModifierVolumeComponent::UInstancedActorsModifierVolumeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 34 · prototype

```
UInstancedActorsModifierVolumeComponent::UInstancedActorsModifierVolumeComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662428)

<a id="sym-662870"></a>

## UInstancedActorsModifierVolumeComponent::OnAddedToSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 83 · prototype

```
void UInstancedActorsModifierVolumeComponent::OnAddedToSubsystem(UInstancedActorsSubsystem & InstancedActorSubsystem,FInstancedActorsModifierVolumeHandle InModifierVolumeHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662430)

Комментарий исходника

```
Finds managers already registered with InInstancedActorSubsystem and adds this modifier to them.

Called either in BeginPlay if InInstancedActorSubsystem was already initialized or latently once it is, in
UInstancedActorsSubsystem::Initialize
```

<a id="sym-662871"></a>

## UInstancedActorsModifierVolumeComponent::OnAddedToManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 86 · prototype

```
void UInstancedActorsModifierVolumeComponent::OnAddedToManager(AInstancedActorsManager & Manager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662435)

Комментарий исходника

```
Called on addition to Manager in AInstancedActorsManager::AddModifierVolume
```

<a id="sym-662872"></a>

## UInstancedActorsModifierVolumeComponent::OnRemovedFromManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 89 · prototype

```
void UInstancedActorsModifierVolumeComponent::OnRemovedFromManager(AInstancedActorsManager & Manager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662436)

Комментарий исходника

```
Called on removal from Manager in AInstancedActorsManager::RemoveModifierVolume
```

<a id="sym-662873"></a>

## UInstancedActorsModifierVolumeComponent::TryRunPendingModifiers

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 108 · prototype

```
bool UInstancedActorsModifierVolumeComponent::TryRunPendingModifiers(AInstancedActorsManager & Manager,TBitArray<> & InOutPendingModifiers)
```

[Разбор связанной реализации](symbols-0663.md#sym-662437)

Комментарий исходника

```
Executes Modifiers for all instances in Manager overlapped by this volume.

If the entire Manager is enveloped by this volume, UInstancedActorsModifierBase::ModifyAllInstances 
will be called, providing a fast path opportunity for whole-manager modification. By default, this simply
calls UInstancedActorsModifierBase::ModifyInstance for all instances.

For partial overlaps, UInstancedActorsModifierBase::ModifyInstance will be called for only
those instances in Manager whos instance locations are contained within this volume.

@param Manager				The Manager to execute Modifiers on.
@param InOutPendingModifiers	Bit-flag array with flag per Modifiers whether the modifier is pending execution 
								for Manager. 
								If the modifier can run (@see UInstancedActorsModifierBase::bRequiresSpawnedEntities)
								the bit-flag will be set false after execution.
@return true if all pending modifiers were run, false if any remain pending.
```

<a id="sym-662874"></a>

## UInstancedActorsModifierVolumeComponent::GetLifetimeReplicatedProps

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 111 · prototype

```
void UInstancedActorsModifierVolumeComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662434)

Комментарий исходника

```
~ Begin UObject overrides
```

<a id="sym-662875"></a>

## UInstancedActorsModifierVolumeComponent::BeginPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 115 · prototype

```
void UInstancedActorsModifierVolumeComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0663.md#sym-662429)

Комментарий исходника

```
~ Begin UActorComponent overrides
```

<a id="sym-662876"></a>

## UInstancedActorsModifierVolumeComponent::EndPlay

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 116 · prototype

```
void UInstancedActorsModifierVolumeComponent::EndPlay(EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0663.md#sym-662432)

<a id="sym-662877"></a>

## UInstancedActorsModifierVolumeComponent::CalcBounds

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 120 · prototype

```
FBoxSphereBounds UInstancedActorsModifierVolumeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662439)

Комментарий исходника

```
~ Begin USceneComponent overrides
```

<a id="sym-662878"></a>

## UInstancedActorsModifierVolumeComponent::CreateSceneProxy

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 124 · prototype

```
FPrimitiveSceneProxy * UInstancedActorsModifierVolumeComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0663.md#sym-662440)

Комментарий исходника

```
~ Begin USceneComponent overrides
```

<a id="sym-662879"></a>

## URemoveInstancesModifierVolumeComponent::URemoveInstancesModifierVolumeComponent

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifierVolumeComponent.h, строка 142 · prototype

```
URemoveInstancesModifierVolumeComponent::URemoveInstancesModifierVolumeComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662447)

<a id="sym-662880"></a>

## UInstancedActorsModifierBase::DoesRequireSpawnedEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 44 · function

```
bool UInstancedActorsModifierBase::DoesRequireSpawnedEntities() const
```

AST · строки 44–44

```
44 Возвращает bRequiresSpawnedEntities
```

<a id="sym-662881"></a>

## UInstancedActorsModifierBase::ModifyAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 56 · prototype

```
UE_API void UInstancedActorsModifierBase::ModifyAllInstances(AInstancedActorsManager & Manager,FInstancedActorsIterationContext & IterationContext)
```

[Разбор связанной реализации](symbols-0663.md#sym-662448)

Комментарий исходника

```
Callback to modify all instances in Manager, providing a 'fast path' opportunity for modifiers to perform whole-manager operations.
By default this simply calls ModifyInstance for all instances.

@param Manager			The whole manager to modify. If bRequiresSpawnedEntities = false, this Manager may or may not have spawned 
							entities yet. @see bRequiresSpawnedEntities
@param InterationContext Provides useful functionality while iterating instances like safe instance deletion

@see AInstancedActorsManager::ForEachInstance
```

<a id="sym-662882"></a>

## UInstancedActorsModifierBase::ModifyInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 70 · function

```
bool UInstancedActorsModifierBase::ModifyInstance(const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform,FInstancedActorsIterationContext & IterationContext)
```

Границы Ctags · строки 70–119

```
87 Объявляет — UE::InstancedActors::EBoundsTestType InstancedActorsDataBoundsTestType{UE::InstancedActors::EBoundsTestType::Default};
89 Вызывает Manager.ForEachInstance([this, &Bounds, &InstancedActorsDataBoundsTestType](const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext) { if (UE::InstancedActors::PassesBoundsTest(Bounds, InstancedActorsDataBoundsTestType, InstanceHandle, InstanceTransform)) { return ModifyInstance(InstanceHandle, InstanceTransform, IterationContext); } return true; }, IterationContext, /*Predicate*/TOptional<AInstancedActorsManager::FInstancedActorDataPredicateFunc>([this, &InstancedActorsDataBoundsTestType](const UInstancedActorsData& InstancedActorData) { // Allow settings to stop modifiers affect this instance type. const FInstancedActorsSettings* Settings = InstancedActorData.GetSettingsPtr<const FInstancedActorsSettings>(); if (Settings && Settings->bOverride_bIgnoreModifierVolumes && Settings->bIgnoreModifierVolumes) { return false; } if (InstanceTagsQuery.IsEmpty() || InstancedActorData.GetCombinedTags().MatchesQuery(InstanceTagsQuery)) { // modify the EBoundsTestType for this set of Entities that are associated with this IAD, if the settings require it InstancedActorsDataBoundsTestType = (Settings != nullptr && Settings->bModifierVolumeCheckFullyEnclosed) ? UE::InstancedActors::EBoundsTestType::Enclosed : UE::InstancedActors::EBoundsTestType::Intersect; return true; } return false; }))
```

<a id="sym-662883"></a>

## UInstancedActorsModifierBase::ModifyInstance::__anonb946a45c0102

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 90 · function

```
UInstancedActorsModifierBase::ModifyInstance::__anonb946a45c0102(const FInstancedActorsInstanceHandle& InstanceHandle, const FTransform& InstanceTransform, FInstancedActorsIterationContext& IterationContext)
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — [this, &Bounds, &InstancedActorsDataBoundsTestType]
91 Если (UE::InstancedActors::PassesBoundsTest(Bounds, InstancedActorsDataBoundsTestType, InstanceHandle, InstanceTransform))
93   Возвращает ModifyInstance(InstanceHandle, InstanceTransform, IterationContext)
95 Возвращает true
```

<a id="sym-662884"></a>

## UInstancedActorsModifierBase::ModifyInstance::__anonb946a45c0202

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 99 · function

```
UInstancedActorsModifierBase::ModifyInstance::__anonb946a45c0202(const UInstancedActorsData& InstancedActorData)
```

Лямбда AST · строки 99–118

```
98 Захват лямбды — [this, &InstancedActorsDataBoundsTestType]
101 Объявляет — const FInstancedActorsSettings* Settings = InstancedActorData.GetSettingsPtr<const FInstancedActorsSettings>();
102 Если (Settings && Settings->bOverride_bIgnoreModifierVolumes && Settings->bIgnoreModifierVolumes)
104   Возвращает false
107 Если (InstanceTagsQuery.IsEmpty() || InstancedActorData.GetCombinedTags().MatchesQuery(InstanceTagsQuery))
110   Записывает в InstancedActorsDataBoundsTestType значение (Settings != nullptr && Settings->bModifierVolumeCheckFullyEnclosed) ? UE::InstancedActors::EBoundsTestType::Enclosed : UE::InstancedActors::EBoundsTestType::Intersect
114   Возвращает true
117 Возвращает false
```

<a id="sym-662885"></a>

## URemoveInstancedActorsModifier::URemoveInstancedActorsModifier

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 148 · prototype

```
URemoveInstancedActorsModifier::URemoveInstancedActorsModifier()
```

[Разбор связанной реализации](symbols-0663.md#sym-662451)

<a id="sym-662886"></a>

## URemoveInstancedActorsModifier::ModifyAllInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 150 · prototype

```
void URemoveInstancedActorsModifier::ModifyAllInstances(AInstancedActorsManager & Manager,FInstancedActorsIterationContext & IterationContext)
```

[Разбор связанной реализации](symbols-0663.md#sym-662452)

<a id="sym-662887"></a>

## URemoveInstancedActorsModifier::ModifyInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsModifiers.h, строка 151 · prototype

```
bool URemoveInstancedActorsModifier::ModifyInstance(const FInstancedActorsInstanceHandle & InstanceHandle,const FTransform & InstanceTransform,FInstancedActorsIterationContext & IterationContext)
```

[Разбор связанной реализации](symbols-0663.md#sym-662453)

<a id="sym-662888"></a>

## FInstancedActorsDelta::FInstancedActorsDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 21 · function

```
FInstancedActorsDelta::FInstancedActorsDelta(FInstancedActorsInstanceIndex InInstanceIndex)
```

AST · строки 21–23

```
22 Инициализирует — : InstanceIndex(InInstanceIndex)
23 Пустое тело функции.
```

<a id="sym-662889"></a>

## FInstancedActorsDelta::FInstancedActorsDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 25 · prototype

```
FInstancedActorsDelta::FInstancedActorsDelta()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-662890"></a>

## FInstancedActorsDelta::HasAnyDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 31 · function

```
bool FInstancedActorsDelta::HasAnyDeltas() const
```

AST с фрагментами · строки 31–39

```
33 Возвращает IsDestroyed() || HasCurrentLifecyclePhase() #if WITH_SERVER_CODE || HasCurrentLifecyclePhaseTimeElapsed() #endif
```

<a id="sym-662891"></a>

## FInstancedActorsDelta::GetInstanceIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 41 · function

```
FInstancedActorsInstanceIndex FInstancedActorsDelta::GetInstanceIndex() const
```

AST · строки 41–41

```
41 Возвращает InstanceIndex
```

<a id="sym-662892"></a>

## FInstancedActorsDelta::IsDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 43 · function

```
bool FInstancedActorsDelta::IsDestroyed() const
```

AST · строки 43–43

```
43 Возвращает bDestroyed
```

<a id="sym-662893"></a>

## FInstancedActorsDelta::HasCurrentLifecyclePhase

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 45 · function

```
const bool FInstancedActorsDelta::HasCurrentLifecyclePhase() const
```

AST · строки 45–45

```
45 Возвращает CurrentLifecyclePhaseIndex != (uint8)INDEX_NONE
```

<a id="sym-662894"></a>

## FInstancedActorsDelta::GetCurrentLifecyclePhaseIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 46 · function

```
uint8 FInstancedActorsDelta::GetCurrentLifecyclePhaseIndex() const
```

AST · строки 46–46

```
46 Возвращает CurrentLifecyclePhaseIndex
```

<a id="sym-662895"></a>

## FInstancedActorsDelta::HasCurrentLifecyclePhaseTimeElapsed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 51 · function

```
const bool FInstancedActorsDelta::HasCurrentLifecyclePhaseTimeElapsed() const
```

Результат определяет оператор > для левого операнда CurrentLifecyclePhaseTimeElapsed и правого операнда 0.0f.

AST · строки 51–51

```
51 Возвращает CurrentLifecyclePhaseTimeElapsed > 0.0f
```

<a id="sym-662896"></a>

## FInstancedActorsDelta::GetCurrentLifecyclePhaseTimeElapsed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 52 · function

```
FFloat16 FInstancedActorsDelta::GetCurrentLifecyclePhaseTimeElapsed() const
```

AST · строки 52–52

```
52 Возвращает CurrentLifecyclePhaseTimeElapsed
```

<a id="sym-662897"></a>

## FInstancedActorsDelta::SetDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 60 · function

```
bool FInstancedActorsDelta::SetDestroyed(bool bInDestroyed)
```

AST · строки 60–60

```
60 Возвращает bDestroyed = bInDestroyed
```

<a id="sym-662898"></a>

## FInstancedActorsDelta::SetCurrentLifecyclePhaseIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 61 · function

```
void FInstancedActorsDelta::SetCurrentLifecyclePhaseIndex(uint8 InCurrentLifecyclePhaseIndex)
```

Выполняет присваивание CurrentLifecyclePhaseIndex из InCurrentLifecyclePhaseIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в CurrentLifecyclePhaseIndex значение InCurrentLifecyclePhaseIndex
```

<a id="sym-662899"></a>

## FInstancedActorsDelta::ResetLifecyclePhaseIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 62 · function

```
void FInstancedActorsDelta::ResetLifecyclePhaseIndex()
```

AST · строки 62–62

```
62 Записывает в CurrentLifecyclePhaseIndex значение (uint8)INDEX_NONE
```

<a id="sym-662900"></a>

## FInstancedActorsDelta::SetCurrentLifecyclePhaseTimeElapsed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 74 · function

```
void FInstancedActorsDelta::SetCurrentLifecyclePhaseTimeElapsed(FFloat16 InCurrentLifecyclePhaseTimeElapsed)
```

Выполняет присваивание CurrentLifecyclePhaseTimeElapsed из InCurrentLifecyclePhaseTimeElapsed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в CurrentLifecyclePhaseTimeElapsed значение InCurrentLifecyclePhaseTimeElapsed
```

<a id="sym-662901"></a>

## FInstancedActorsDelta::ResetLifecyclePhaseTimeElapsed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 75 · function

```
void FInstancedActorsDelta::ResetLifecyclePhaseTimeElapsed()
```

Выполняет присваивание CurrentLifecyclePhaseTimeElapsed из -1.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в CurrentLifecyclePhaseTimeElapsed значение -1.0f
```

<a id="sym-662902"></a>

## FInstancedActorsDeltaList::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 88 · prototype

```
UE_API void FInstancedActorsDeltaList::Initialize(UInstancedActorsData & InOwnerInstancedActorData)
```

[Разбор связанной реализации](symbols-0663.md#sym-662458)

<a id="sym-662903"></a>

## FInstancedActorsDeltaList::GetInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 90 · function

```
const TArray<FInstancedActorsDelta> & FInstancedActorsDeltaList::GetInstanceDeltas() const
```

Границы Ctags · строки 90–90

```
90 Возвращает InstanceDeltas
```

<a id="sym-662904"></a>

## FInstancedActorsDeltaList::Reset

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 94 · prototype

```
UE_API void FInstancedActorsDeltaList::Reset(bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0663.md#sym-662471)

Комментарий исходника

```
Clear the InstanceDeltas list and resets InstancedActorData
@param bMarkDirty If true, marks InstanceDeltas dirty for fast array replication
```

<a id="sym-662905"></a>

## FInstancedActorsDeltaList::SetInstanceDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 100 · prototype

```
UE_API void FInstancedActorsDeltaList::SetInstanceDestroyed(FInstancedActorsInstanceIndex InstanceIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662465)

Комментарий исходника

```
Adds or modifies a FInstancedActorsDelta for InstanceIndex, marking the instance as destroyed and marks the
delta as dirty for replication and application on clients.
This delta will also be persisted @see AInstancedActorsManager::SerializeInstancePersistenceData
Note: This does not request a persistence re-save
```

<a id="sym-662906"></a>

## FInstancedActorsDeltaList::RemoveDestroyedInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 102 · prototype

```
UE_API void FInstancedActorsDeltaList::RemoveDestroyedInstanceDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662466)

<a id="sym-662907"></a>

## FInstancedActorsDeltaList::SetCurrentLifecyclePhaseIndex

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 107 · prototype

```
UE_API void FInstancedActorsDeltaList::SetCurrentLifecyclePhaseIndex(FInstancedActorsInstanceIndex InstanceIndex,uint8 InCurrentLifecyclePhaseIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662467)

Комментарий исходника

```
Adds or modifies a FInstancedActorsDelta for InstanceIndex, specifying a new lifecycle phase to switch the instance
to, and marks the delta as dirty for replication and application on clients
Note: This does not request a persistence re-save
```

<a id="sym-662908"></a>

## FInstancedActorsDeltaList::RemoveLifecyclePhaseDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 109 · prototype

```
UE_API void FInstancedActorsDeltaList::RemoveLifecyclePhaseDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662468)

<a id="sym-662909"></a>

## FInstancedActorsDeltaList::SetCurrentLifecyclePhaseTimeElapsed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 115 · prototype

```
UE_API void FInstancedActorsDeltaList::SetCurrentLifecyclePhaseTimeElapsed(FInstancedActorsInstanceIndex InstanceIndex,FFloat16 InCurrentLifecyclePhaseTimeElapsed)
```

[Разбор связанной реализации](symbols-0663.md#sym-662469)

Комментарий исходника

```
Adds or modifies a FInstancedActorsDelta for InstanceIndex, specifying a new elapse time for the current lifecycle phase.
Note: This is a server-only delta and is NOT replicated to clients. It's simply stored in the delta list alongside the lifecycle
phase index so they can be restored together from persistence and applied on the server in OnPersistentDataRestored -> ApplyInstanceDeltas
```

<a id="sym-662910"></a>

## FInstancedActorsDeltaList::RemoveLifecyclePhaseTimeElapsedDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 117 · prototype

```
UE_API void FInstancedActorsDeltaList::RemoveLifecyclePhaseTimeElapsedDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662470)

<a id="sym-662911"></a>

## FInstancedActorsDeltaList::GetNumDestroyedInstanceDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 120 · function

```
const uint16 FInstancedActorsDeltaList::GetNumDestroyedInstanceDeltas() const
```

AST · строки 120–120

```
120 Возвращает NumDestroyedInstanceDeltas
```

<a id="sym-662912"></a>

## FInstancedActorsDeltaList::GetNumLifecyclePhaseDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 121 · function

```
const uint16 FInstancedActorsDeltaList::GetNumLifecyclePhaseDeltas() const
```

AST · строки 121–121

```
121 Возвращает NumLifecyclePhaseDeltas
```

<a id="sym-662913"></a>

## FInstancedActorsDeltaList::GetNumLifecyclePhaseTimeElapsedDeltas

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 122 · function

```
const uint16 FInstancedActorsDeltaList::GetNumLifecyclePhaseTimeElapsedDeltas() const
```

AST · строки 122–122

```
122 Возвращает NumLifecyclePhaseTimeElapsedDeltas
```

<a id="sym-662914"></a>

## FInstancedActorsDeltaList::NetDeltaSerialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 125 · prototype

```
UE_API bool FInstancedActorsDeltaList::NetDeltaSerialize(FNetDeltaSerializeInfo & DeltaParams)
```

[Разбор связанной реализации](symbols-0663.md#sym-662461)

Комментарий исходника

```
UStruct overrides
```

<a id="sym-662915"></a>

## FInstancedActorsDeltaList::PostReplicatedAdd

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 128 · prototype

```
UE_API void FInstancedActorsDeltaList::PostReplicatedAdd(const TArrayView<int32> & AddedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-0663.md#sym-662462)

Комментарий исходника

```
FFastArraySerializer overrides
```

<a id="sym-662916"></a>

## FInstancedActorsDeltaList::PostReplicatedChange

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 129 · prototype

```
UE_API void FInstancedActorsDeltaList::PostReplicatedChange(const TArrayView<int32> & ChangedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-0663.md#sym-662463)

<a id="sym-662917"></a>

## FInstancedActorsDeltaList::PreReplicatedRemove

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 130 · prototype

```
UE_API void FInstancedActorsDeltaList::PreReplicatedRemove(const TArrayView<int32> & RemovedIndices,int32 FinalSize)
```

[Разбор связанной реализации](symbols-0663.md#sym-662464)

<a id="sym-662918"></a>

## FInstancedActorsDeltaList::FindOrAddInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 134 · prototype

```
UE_API FInstancedActorsDelta & FInstancedActorsDeltaList::FindOrAddInstanceDelta(FInstancedActorsInstanceIndex InstanceIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662459)

<a id="sym-662919"></a>

## FInstancedActorsDeltaList::RemoveInstanceDelta

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsReplication.h, строка 135 · prototype

```
UE_API void FInstancedActorsDeltaList::RemoveInstanceDelta(uint16 DeltaIndex)
```

[Разбор связанной реализации](symbols-0663.md#sym-662460)

<a id="sym-662920"></a>

## UInstancedActorsRepresentationActorManagement::FindOrInstantlySpawnActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationActorManagement.h, строка 19 · prototype

```
AActor * UInstancedActorsRepresentationActorManagement::FindOrInstantlySpawnActor(UMassRepresentationSubsystem & RepresentationSubsystem,FMassEntityManager & EntityManager,FMassEntityView & EntityView)
```

[Разбор связанной реализации](symbols-0663.md#sym-662479)

<a id="sym-662921"></a>

## UInstancedActorsRepresentationActorManagement::OnActorUnlinked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationActorManagement.h, строка 22 · prototype

```
void UInstancedActorsRepresentationActorManagement::OnActorUnlinked(AActor & Actor)
```

[Разбор связанной реализации](symbols-0663.md#sym-662476)

Комментарий исходника

```
Called by UInstancedActorsData::UnlinkActor to cleanup actor delegate callbacks
```

<a id="sym-662922"></a>

## UInstancedActorsRepresentationActorManagement::OnPostActorSpawn

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationActorManagement.h, строка 26 · prototype

```
EMassActorSpawnRequestAction UInstancedActorsRepresentationActorManagement::OnPostActorSpawn(const FMassActorSpawnRequestHandle & SpawnRequestHandle,FConstStructView SpawnRequest,TSharedRef<FMassEntityManager> EntityManager) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662472)

Комментарий исходника

```
~ Begin UMassRepresentationActorManagement Overrides
```

<a id="sym-662923"></a>

## UInstancedActorsRepresentationActorManagement::SetActorEnabled

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationActorManagement.h, строка 31 · prototype

```
void UInstancedActorsRepresentationActorManagement::SetActorEnabled(const EMassActorEnabledType EnabledType,AActor & Actor,const int32 EntityIdx,FMassCommandBuffer & CommandBuffer) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662473)

Комментарий исходника

```
Overriding to make sure ticking doesn't get enabled on spawned actors - we don't want that for handled actors
```

<a id="sym-662924"></a>

## UInstancedActorsRepresentationActorManagement::TeleportActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationActorManagement.h, строка 35 · prototype

```
void UInstancedActorsRepresentationActorManagement::TeleportActor(const FTransform & Transform,AActor & Actor,FMassCommandBuffer & CommandBuffer) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662475)

Комментарий исходника

```
Overridden to skip transform updates for replicated actors on clients
```

<a id="sym-662925"></a>

## UInstancedActorsRepresentationActorManagement::OnSpawnedActorDestroyed

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationActorManagement.h, строка 38 · prototype

```
void UInstancedActorsRepresentationActorManagement::OnSpawnedActorDestroyed(AActor & DestroyedActor,FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662477)

<a id="sym-662926"></a>

## UInstancedActorsRepresentationActorManagement::OnSpawnedActorMoved

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationActorManagement.h, строка 39 · prototype

```
void UInstancedActorsRepresentationActorManagement::OnSpawnedActorMoved(USceneComponent * MovedActorRootComponent,EUpdateTransformFlags TransformUpdateFlags,ETeleportType TeleportType,FMassEntityHandle EntityHandle) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662478)

<a id="sym-662927"></a>

## UInstancedActorsRepresentationSubsystem::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationSubsystem.h, строка 16 · prototype

```
void UInstancedActorsRepresentationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0663.md#sym-662480)

Комментарий исходника

```
~ Begin USubsystem Overrides
```

<a id="sym-662928"></a>

## UInstancedActorsRepresentationSubsystem::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationSubsystem.h, строка 17 · prototype

```
void UInstancedActorsRepresentationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0663.md#sym-662481)

<a id="sym-662929"></a>

## UInstancedActorsRepresentationSubsystem::OnSettingsChanged

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRepresentationSubsystem.h, строка 20 · prototype

```
void UInstancedActorsRepresentationSubsystem::OnSettingsChanged()
```

[Разбор связанной реализации](symbols-0663.md#sym-662482)

<a id="sym-662930"></a>

## UInstancedActorsRuntimeRemovalProcessor::UInstancedActorsRuntimeRemovalProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRuntimeRemovalProcessor.h, строка 21 · prototype

```
UInstancedActorsRuntimeRemovalProcessor::UInstancedActorsRuntimeRemovalProcessor()
```

[Разбор связанной реализации](symbols-0663.md#sym-662483)

<a id="sym-662931"></a>

## UInstancedActorsRuntimeRemovalProcessor::ShouldAllowQueryBasedPruning

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRuntimeRemovalProcessor.h, строка 24 · function

```
bool UInstancedActorsRuntimeRemovalProcessor::ShouldAllowQueryBasedPruning(const bool bRuntimeMode=true) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-662932"></a>

## UInstancedActorsRuntimeRemovalProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRuntimeRemovalProcessor.h, строка 25 · prototype

```
void UInstancedActorsRuntimeRemovalProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662484)

<a id="sym-662933"></a>

## UInstancedActorsRuntimeRemovalProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsRuntimeRemovalProcessor.h, строка 26 · prototype

```
void UInstancedActorsRuntimeRemovalProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0663.md#sym-662485)

<a id="sym-662934"></a>

## UInstancedActorsProjectSettings::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 56 · prototype

```
UInstancedActorsProjectSettings::DECLARE_MULTICAST_DELEGATE(FOnSettingsChanged)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-662935"></a>

## UInstancedActorsProjectSettings::UInstancedActorsProjectSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 58 · prototype

```
UInstancedActorsProjectSettings::UInstancedActorsProjectSettings()
```

[Разбор связанной реализации](symbols-0663.md#sym-662486)

<a id="sym-662936"></a>

## UInstancedActorsProjectSettings::GetServerActorSpawnerSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 60 · prototype

```
TSubclassOf<UMassActorSpawnerSubsystem> UInstancedActorsProjectSettings::GetServerActorSpawnerSubsystemClass() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662489)

<a id="sym-662937"></a>

## UInstancedActorsProjectSettings::GetClientActorSpawnerSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 61 · prototype

```
TSubclassOf<UMassActorSpawnerSubsystem> UInstancedActorsProjectSettings::GetClientActorSpawnerSubsystemClass() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662490)

<a id="sym-662938"></a>

## UInstancedActorsProjectSettings::GetInstancedActorsSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 62 · prototype

```
TSubclassOf<UInstancedActorsSubsystem> UInstancedActorsProjectSettings::GetInstancedActorsSubsystemClass() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662491)

<a id="sym-662939"></a>

## UInstancedActorsProjectSettings::GetStationaryVisualizationTraitClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 63 · prototype

```
TSubclassOf<UMassStationaryDistanceVisualizationTrait> UInstancedActorsProjectSettings::GetStationaryVisualizationTraitClass() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662492)

<a id="sym-662940"></a>

## UInstancedActorsProjectSettings::RegisterConfigOverride

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 65 · prototype

```
void UInstancedActorsProjectSettings::RegisterConfigOverride(UObject & Owner,const FInstancedActorsConfig & Config)
```

[Разбор связанной реализации](symbols-0663.md#sym-662493)

<a id="sym-662941"></a>

## UInstancedActorsProjectSettings::UnregisterConfigOverride

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 66 · prototype

```
void UInstancedActorsProjectSettings::UnregisterConfigOverride(UObject & Owner)
```

[Разбор связанной реализации](symbols-0663.md#sym-662495)

<a id="sym-662942"></a>

## UInstancedActorsProjectSettings::GetOnSettingsUpdated

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 68 · function

```
FOnSettingsChanged & UInstancedActorsProjectSettings::GetOnSettingsUpdated()
```

Границы Ctags · строки 68–68

```
68 Возвращает OnSettingsUpdated
```

<a id="sym-662943"></a>

## UInstancedActorsProjectSettings::PostInitProperties

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 71 · prototype

```
void UInstancedActorsProjectSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0663.md#sym-662487)

<a id="sym-662944"></a>

## UInstancedActorsProjectSettings::PostEditChangeProperty

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 73 · prototype

```
void UInstancedActorsProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0663.md#sym-662488)

<a id="sym-662945"></a>

## UInstancedActorsProjectSettings::CompileSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettings.h, строка 76 · prototype

```
void UInstancedActorsProjectSettings::CompileSettings()
```

[Разбор связанной реализации](symbols-0663.md#sym-662497)

<a id="sym-662946"></a>

## FInstancedActorsSettings::PostSerialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettingsTypes.h, строка 242 · function

```
void FInstancedActorsSettings::PostSerialize(const FArchive & Ar)
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-662947"></a>

## FInstancedActorsSettings::ComputeLODDistanceData

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettingsTypes.h, строка 245 · prototype

```
UE_API void FInstancedActorsSettings::ComputeLODDistanceData(double & OutMaxInstanceDistance,double & MaxDrawDistanceScale,float & OutLODDistanceScale) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662499)

<a id="sym-662948"></a>

## FInstancedActorsSettings::GetAffectDistanceFieldLighting

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettingsTypes.h, строка 247 · prototype

```
UE_API bool FInstancedActorsSettings::GetAffectDistanceFieldLighting() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662500)

<a id="sym-662949"></a>

## FInstancedActorsSettings::OverrideIfDefault

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettingsTypes.h, строка 251 · prototype

```
UE_API void FInstancedActorsSettings::OverrideIfDefault(FConstStructView OverrideSettings,const FName & OverrideSettingsName)
```

[Разбор связанной реализации](symbols-0663.md#sym-662503)

Комментарий исходника

```
Apply OverrideSettings to settings not already overridden
Note: This is designed for applying settings in reverse order i.e: applying highest priority settings first.
```

<a id="sym-662950"></a>

## FInstancedActorsSettings::DebugToString

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettingsTypes.h, строка 253 · prototype

```
UE_API FString FInstancedActorsSettings::DebugToString(bool bOverridesOnly=true) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662504)

<a id="sym-662951"></a>

## FInstancedActorsClassSettingsBase::MakeOverrideSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettingsTypes.h, строка 314 · function

```
FInstancedStruct FInstancedActorsClassSettingsBase::MakeOverrideSettings() const
```

AST · строки 314–314

```
314 Возвращает FInstancedStruct::Make<FInstancedActorsSettings>()
```

<a id="sym-662952"></a>

## FInstancedActorsClassSettings::MakeOverrideSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSettingsTypes.h, строка 336 · function

```
FInstancedStruct FInstancedActorsClassSettings::MakeOverrideSettings() const
```

AST · строки 336–336

```
336 Возвращает FInstancedStruct::Make<FInstancedActorsSettings>(OverrideSettings)
```

<a id="sym-662953"></a>

## UInstancedActorsStationaryLODBatchProcessor::UInstancedActorsStationaryLODBatchProcessor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsStationaryLODBatchProcessor.h, строка 18 · prototype

```
UInstancedActorsStationaryLODBatchProcessor::UInstancedActorsStationaryLODBatchProcessor()
```

[Разбор связанной реализации](symbols-0663.md#sym-662508)

<a id="sym-662954"></a>

## UInstancedActorsStationaryLODBatchProcessor::ShouldAllowQueryBasedPruning

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsStationaryLODBatchProcessor.h, строка 21 · function

```
bool UInstancedActorsStationaryLODBatchProcessor::ShouldAllowQueryBasedPruning(const bool bRuntimeMode=true) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-662955"></a>

## UInstancedActorsStationaryLODBatchProcessor::ConfigureQueries

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsStationaryLODBatchProcessor.h, строка 22 · prototype

```
void UInstancedActorsStationaryLODBatchProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662509)

<a id="sym-662956"></a>

## UInstancedActorsStationaryLODBatchProcessor::Execute

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsStationaryLODBatchProcessor.h, строка 23 · prototype

```
void UInstancedActorsStationaryLODBatchProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0663.md#sym-662510)

<a id="sym-662957"></a>

## UInstancedActorsSubsystem::UInstancedActorsSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 41 · prototype

```
UInstancedActorsSubsystem::UInstancedActorsSubsystem()
```

[Разбор связанной реализации](symbols-0663.md#sym-662516)

<a id="sym-662958"></a>

## UInstancedActorsSubsystem::Get

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 43 · prototype

```
UInstancedActorsSubsystem * UInstancedActorsSubsystem::Get(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0663.md#sym-662517)

<a id="sym-662959"></a>

## UInstancedActorsSubsystem::GetChecked

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 45 · prototype

```
UInstancedActorsSubsystem & UInstancedActorsSubsystem::GetChecked(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0663.md#sym-662518)

<a id="sym-662960"></a>

## UInstancedActorsSubsystem::InstanceActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 53 · prototype

```
FInstancedActorsInstanceHandle UInstancedActorsSubsystem::InstanceActor(TSubclassOf<AActor> ActorClass,FTransform InstanceTransform,ULevel * Level,const FGameplayTagContainer & AdditionalInstanceTags=FGameplayTagContainer ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662532)

Комментарий исходника

```
Adds an instance of ActorClass at InstanceTransform location by spawning or reusing a AInstancedActorsManager at InstanceTransform's grid cell location.
@param AdditionalInstanceTags Gameplay tags that will get appended to class-based FInstancedActorsSettings::GameplayTags
@see UInstancedActorsProjectSettings::GridSize
```

<a id="sym-662961"></a>

## UInstancedActorsSubsystem::InstanceActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 62 · prototype

```
FInstancedActorsInstanceHandle UInstancedActorsSubsystem::InstanceActor(TSubclassOf<AActor> ActorClass,FTransform InstanceTransform,ULevel * Level,const FGameplayTagContainer & AdditionalInstanceTags,TSubclassOf<AInstancedActorsManager> ManagerClass)
```

[Разбор связанной реализации](symbols-0663.md#sym-662533)

Комментарий исходника

```
Adds an instance of ActorClass at InstanceTransform location by spawning or reusing a AInstancedActorsManager at InstanceTransform's grid cell location.
* @param AdditionalInstanceTags Gameplay tags that will get appended to class-based FInstancedActorsSettings::GameplayTags
@see UInstancedActorsProjectSettings::GridSize
```

<a id="sym-662962"></a>

## UInstancedActorsSubsystem::RemoveActorInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 77 · prototype

```
bool UInstancedActorsSubsystem::RemoveActorInstance(const FInstancedActorsInstanceHandle & InstanceHandle,bool bDestroyManagerIfEmpty=true)
```

[Разбор связанной реализации](symbols-0663.md#sym-662535)

Комментарий исходника

```
Removes all instance data for InstanceHandle.	

This simply adds this instance to a FreeList which incurs extra cost to process at runtime before instance spawning. 

@param InstanceHandle         Instance to remove
@param bDestroyManagerIfEmpty If true, and InstanceHandle is the last instance in its manager, destroy the 
                              now-empty manager. This implicitly clears the FreeList which is stored per-manager. 
                              Any subsequent instance adds will then create a fresh manager.
@see IA.CompactInstances console command
```

<a id="sym-662963"></a>

## UInstancedActorsSubsystem::ForEachManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 80 · prototype

```
void UInstancedActorsSubsystem::ForEachManager(const FBox & QueryBounds,TFunctionRef<bool (AInstancedActorsManager &)> InOperation,TSubclassOf<AInstancedActorsManager> ManagerClass=AInstancedActorsManager::StaticClass ()) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662536)

<a id="sym-662964"></a>

## UInstancedActorsSubsystem::ForEachModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 82 · prototype

```
void UInstancedActorsSubsystem::ForEachModifierVolume(const FBox & QueryBounds,TFunctionRef<bool (UInstancedActorsModifierVolumeComponent &)> InOperation) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662537)

<a id="sym-662965"></a>

## UInstancedActorsSubsystem::ForEachInstance

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 83 · prototype

```
void UInstancedActorsSubsystem::ForEachInstance(const FBox & QueryBounds,TFunctionRef<bool (const FInstancedActorsInstanceHandle &,const FTransform &,FInstancedActorsIterationContext &)> InOperation) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662538)

<a id="sym-662966"></a>

## UInstancedActorsSubsystem::HasInstancesOfClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 94 · prototype

```
bool UInstancedActorsSubsystem::HasInstancesOfClass(const FBox & QueryBounds,TSubclassOf<AActor> ActorClass,const bool bTestActorsIfSpawned=false,const EInstancedActorsBulkLODMask AllowedLODs=EInstancedActorsBulkLODMask::All) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662540)

Комментарий исходника

```
Checks whether there are any instanced actors representing ActorClass or its subclasses inside QueryBounds.
The check doesn't differentiate between hydrated and dehydrated actors (i.e. whether there's an actor instance 
associated with the instance or not).
@param bTestActorsIfSpawned if true then when an instance is found to overlap given bounds, and it has an actor
spawned associated with it, then the actor itself will be tested against the bounds for more precise test.
@param AllowedLODs if provided will be used to filter out InstancedActorData that are at LOD not matching the flags in AllowedLODs
```

<a id="sym-662967"></a>

## UInstancedActorsSubsystem::AddManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 97 · prototype

```
FInstancedActorsManagerHandle UInstancedActorsSubsystem::AddManager(AInstancedActorsManager & Manager)
```

[Разбор связанной реализации](symbols-0663.md#sym-662524)

<a id="sym-662968"></a>

## UInstancedActorsSubsystem::RemoveManager

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 98 · prototype

```
void UInstancedActorsSubsystem::RemoveManager(FInstancedActorsManagerHandle ManagerHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662525)

<a id="sym-662969"></a>

## UInstancedActorsSubsystem::AddModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 100 · prototype

```
FInstancedActorsModifierVolumeHandle UInstancedActorsSubsystem::AddModifierVolume(UInstancedActorsModifierVolumeComponent & ModifierVolume)
```

[Разбор связанной реализации](symbols-0663.md#sym-662530)

<a id="sym-662970"></a>

## UInstancedActorsSubsystem::RemoveModifierVolume

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 101 · prototype

```
void UInstancedActorsSubsystem::RemoveModifierVolume(FInstancedActorsModifierVolumeHandle ModifierVolumeHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662531)

<a id="sym-662971"></a>

## UInstancedActorsSubsystem::RequestDeferredSpawnEntities

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 104 · prototype

```
void UInstancedActorsSubsystem::RequestDeferredSpawnEntities(FInstancedActorsManagerHandle ManagerHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662526)

Комментарий исходника

```
Adds ManagerHandle to PendingManagersToSpawnEntities for later processing in Tick -> ExecutePendingDeferredSpawnEntitiesRequests
```

<a id="sym-662972"></a>

## UInstancedActorsSubsystem::CancelDeferredSpawnEntitiesRequest

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 111 · prototype

```
bool UInstancedActorsSubsystem::CancelDeferredSpawnEntitiesRequest(FInstancedActorsManagerHandle ManagerHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662527)

Комментарий исходника

```
Removes ManagerHandle from PendingManagersToSpawnEntities if present 
@return	true if ManagerHandle was present in PendingManagersToSpawnEntities and subsequently removed. False otherwise (list is empty
		or didn't contain ManagerHandle)
```

<a id="sym-662973"></a>

## UInstancedActorsSubsystem::ExecutePendingDeferredSpawnEntitiesRequests

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 119 · prototype

```
bool UInstancedActorsSubsystem::ExecutePendingDeferredSpawnEntitiesRequests(double StopAfterSeconds=INFINITY)
```

[Разбор связанной реализации](symbols-0663.md#sym-662528)

Комментарий исходника

```
Calls AInstancedActorsManager::InitializeModifyAndSpawnEntities for all pending managers in PendingManagersToSpawnEntities
added via RequestDeferredSpawnEntities.
@param	StopAfterSeconds	If < INFINITY, requests processing will stop after this time, leaving remaining requests for the next 
							ExecutePendingDeferredSpawnEntitiesRequests to continue.
```

<a id="sym-662974"></a>

## UInstancedActorsSubsystem::HasPendingDeferredSpawnEntitiesRequests

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 122 · prototype

```
bool UInstancedActorsSubsystem::HasPendingDeferredSpawnEntitiesRequests() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662529)

Комментарий исходника

```
Return true if any deferred spawn entities requests are pending execution by the next ExecutePendingDeferredSpawnEntitiesRequests
```

<a id="sym-662975"></a>

## UInstancedActorsSubsystem::GetOrCreateExemplarActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 132 · prototype

```
TSharedRef<UE::InstancedActors::FExemplarActorData> UInstancedActorsSubsystem::GetOrCreateExemplarActor(TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-0663.md#sym-662542)

Комментарий исходника

```
Retrieves existing or spawns a new ActorClass for introspecting exemplary instance data.

Actors are spawned into ExemplarActorWorld, a separated 'inactive' UWorld, to ensure no conflict or modifications in
the main game world.

These 'exemplar' actors are fully constructed, including BP construction scripts up to (but not including) BeginPlay.
```

<a id="sym-662976"></a>

## UInstancedActorsSubsystem::UnregisterExemplarActorClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 137 · prototype

```
void UInstancedActorsSubsystem::UnregisterExemplarActorClass(TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-0663.md#sym-662543)

Комментарий исходника

```
Removes exemplar actor class from the map
```

<a id="sym-662977"></a>

## UInstancedActorsSubsystem::GetOrCompileSettingsForActorClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 148 · prototype

```
FSharedStruct UInstancedActorsSubsystem::GetOrCompileSettingsForActorClass(TSubclassOf<AActor> ActorClass)
```

[Разбор связанной реализации](symbols-0663.md#sym-662544)

Комментарий исходника

```
Compiles and caches finalized settings for ActorClass based off FInstancedActorsClassSettingsBase found in 
UInstancedActorsProjectSettings::ActorClassSettingsRegistryType data registry, for ActorClass and it's 
inherited super classes.

Note: FInstancedActorsClassSettingsBase are indexed by class FName (*not* the full path) in the data registry, 
      for quick lookup in CompileSettingsForActorClass. This means unique class names must be used for 
      per-class settings.
```

<a id="sym-662978"></a>

## UInstancedActorsSubsystem::DoesActorClassHaveRegisteredSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 158 · prototype

```
bool UInstancedActorsSubsystem::DoesActorClassHaveRegisteredSettings(TSubclassOf<AActor> ActorClass,bool bIncludeSuperClasses=true)
```

[Разбор связанной реализации](symbols-0663.md#sym-662545)

Комментарий исходника

```
Returns true if ActorClass has a matching FInstancedActorsClassSettingsBase entry in 
UInstancedActorsProjectSettings::ActorClassSettingsRegistryType data registry.
Note: This relies on the registry being loaded at the time of calling i.e: in editor the registry must be
      set to preload in editor.
@param bIncludeSuperClasses	If true and ActorClass doesn't have a direct entry in ActorClassSettingsRegistryType,
								ActorClass's super classes will be successively tried instead.
```

<a id="sym-662979"></a>

## UInstancedActorsSubsystem::MarkInstanceRepresentationDirty

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 166 · prototype

```
void UInstancedActorsSubsystem::MarkInstanceRepresentationDirty(FInstancedActorsInstanceHandle InstanceHandle)
```

[Разбор связанной реализации](symbols-0663.md#sym-662549)

Комментарий исходника

```
Adds InstanceHandle to a list of pending instances that require an explicit representation update e.g: to remove/add ISMCs when a
replicated actor is spawned / despawned. This ensures their representation is updated even if the are currently in a non-detailed
bulk LOD.
@see UInstancedActorsStationaryLODBatchProcessor
```

<a id="sym-662980"></a>

## UInstancedActorsSubsystem::PopAllDirtyRepresentationInstances

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 174 · prototype

```
void UInstancedActorsSubsystem::PopAllDirtyRepresentationInstances(TArray<FInstancedActorsInstanceHandle> & OutInstances)
```

[Разбор связанной реализации](symbols-0663.md#sym-662550)

Комментарий исходника

```
Copies the current list of instances requiring explicit representation updates (added via MarkInstanceRepresentationDirty) to
OutInstances and clears the internal list. This 'consumes' these pending instances with the assumption they will then receive a
representation update by the calling code.
@see MarkInstanceRepresentationDirty, UInstancedActorsStationaryLODBatchProcessor
```

<a id="sym-662981"></a>

## UInstancedActorsSubsystem::CreateVisualDescriptionFromActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 176 · prototype

```
FInstancedActorsVisualizationDesc UInstancedActorsSubsystem::CreateVisualDescriptionFromActor(const AActor & ExemplarActor) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662551)

<a id="sym-662982"></a>

## UInstancedActorsSubsystem::ModifyVisualDescriptionForActor

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 180 · function

```
void UInstancedActorsSubsystem::ModifyVisualDescriptionForActor(const TNotNull<AActor * > ExemplarActor,FInstancedActorsVisualizationDesc & InOutVisualization) const
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-662983"></a>

## UInstancedActorsSubsystem::Tick

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 183 · prototype

```
void UInstancedActorsSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0663.md#sym-662522)

Комментарий исходника

```
~ Begin UTickableWorldSubsystem Overrides
```

<a id="sym-662984"></a>

## UInstancedActorsSubsystem::GetStatId

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 184 · prototype

```
TStatId UInstancedActorsSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0663.md#sym-662523)

<a id="sym-662985"></a>

## UInstancedActorsSubsystem::ShouldCreateSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 188 · prototype

```
bool UInstancedActorsSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662519)

Комментарий исходника

```
~ Begin USubsystem Overrides
```

<a id="sym-662986"></a>

## UInstancedActorsSubsystem::Initialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 189 · prototype

```
void UInstancedActorsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0663.md#sym-662520)

<a id="sym-662987"></a>

## UInstancedActorsSubsystem::Deinitialize

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 190 · prototype

```
void UInstancedActorsSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0663.md#sym-662521)

<a id="sym-662988"></a>

## UInstancedActorsSubsystem::FNextTickSharedFragment::operator <

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 198 · function

```
bool UInstancedActorsSubsystem::FNextTickSharedFragment::operator <(const FNextTickSharedFragment & Other) const
```

Результат определяет оператор < для левого операнда NextTickTime и правого операнда Other.NextTickTime.

AST · строки 198–201

```
200 Возвращает NextTickTime < Other.NextTickTime
```

<a id="sym-662989"></a>

## UInstancedActorsSubsystem::GetTickableSharedFragments

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 204 · prototype

```
TArray<UInstancedActorsSubsystem::FNextTickSharedFragment> & UInstancedActorsSubsystem::GetTickableSharedFragments()
```

[Разбор связанной реализации](symbols-0663.md#sym-662552)

<a id="sym-662990"></a>

## UInstancedActorsSubsystem::UpdateAndResetTickTime

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 205 · prototype

```
void UInstancedActorsSubsystem::UpdateAndResetTickTime(TConstStructView<FInstancedActorsDataSharedFragment> InstancedActorsDataSharedFragment)
```

[Разбор связанной реализации](symbols-0663.md#sym-662553)

<a id="sym-662991"></a>

## UInstancedActorsSubsystem::GetInstancedActorsManagerClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 207 · function

```
TSubclassOf<AInstancedActorsManager> UInstancedActorsSubsystem::GetInstancedActorsManagerClass() const
```

AST · строки 207–210

```
209 Возвращает InstancedActorsManagerClass
```

<a id="sym-662992"></a>

## UInstancedActorsSubsystem::MarkIADDirtyWithEntitiesPendingDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 216 · prototype

```
void UInstancedActorsSubsystem::MarkIADDirtyWithEntitiesPendingDestruction(UInstancedActorsData & InstancedActorsData)
```

[Разбор связанной реализации](symbols-0663.md#sym-662554)

Комментарий исходника

```
Adds InstancedActorsData to a list of pending IAD which contains entities that should be destroyed
@see UInstancedActorsRuntimeRemovalProcessor, UInstancedActorsData::RuntimeRemoveInstances
```

<a id="sym-662993"></a>

## UInstancedActorsSubsystem::PopAllDirtyIADWithEntitiesPendingDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 223 · prototype

```
void UInstancedActorsSubsystem::PopAllDirtyIADWithEntitiesPendingDestruction(TArray<TWeakObjectPtr<UInstancedActorsData>> & OutInstancedActorsData)
```

[Разбор связанной реализации](symbols-0663.md#sym-662555)

Комментарий исходника

```
Moves the current list of IAD with entities pending destruction (added via MarkIadDirtyWithEntitiesPendingDestruction) to
OutInstancedActorsData and clears the internal list. This 'consumes' these pending IAD with the assumption the entities pending
destruction it contains will get destroyed by next command flush.
@see UInstancedActorsRuntimeRemovalProcessor, UInstancedActorsData::RuntimeRemoveInstances
```

<a id="sym-662994"></a>

## UInstancedActorsSubsystem::ContainsDirtyIADWithEntitiesPendingDestruction

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 224 · function

```
bool UInstancedActorsSubsystem::ContainsDirtyIADWithEntitiesPendingDestruction() const
```

AST · строки 224–227

```
226 Возвращает DirtyIadWithEntitiesPendingDestruction.Num() > 0
```

<a id="sym-662995"></a>

## UInstancedActorsSubsystem::RegisterNewSharedFragmentsInternal

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 236 · prototype

```
bool UInstancedActorsSubsystem::RegisterNewSharedFragmentsInternal(TConstStructView<FInstancedActorsDataSharedFragment> InstancedActorsDataSharedFragment=TConstStructView<FInstancedActorsDataSharedFragment> ())
```

[Разбор связанной реализации](symbols-0663.md#sym-662556)

Комментарий исходника

```
Fetches all registered FInstancedActorsDataSharedFragment from the EntityManager and adds the missing ones to SortedSharedFragments
@param InstancedActorsDataSharedFragment optionally the function can check if given shared fragment is amongst 
the newly added fragments
@param returns whether InstancedActorsDataSharedFragment has been found, or `true` if that param is not provided.
```

<a id="sym-662996"></a>

## UInstancedActorsSubsystem::CompileSettingsForActorClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 289 · prototype

```
FSharedStruct UInstancedActorsSubsystem::CompileSettingsForActorClass(TSubclassOf<AActor> ActorClass) const
```

[Разбор связанной реализации](symbols-0663.md#sym-662546)

Комментарий исходника

```
Called in GetOrCompileSettingsForActorClass to compile finalized settings for ActorClass based off
FInstancedActorsClassSettingsBase found in UInstancedActorsProjectSettings::ActorClassSettingsRegistryType
data registry, for ActorClass and it's inherited super classes.
```

<a id="sym-662997"></a>

## UInstancedActorsSubsystem::HandleRefreshSettings

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsSubsystem.h, строка 292 · prototype

```
void UInstancedActorsSubsystem::HandleRefreshSettings(IConsoleVariable * InCVar)
```

[Разбор связанной реализации](symbols-0663.md#sym-662548)

<a id="sym-662998"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 60 · prototype

```
ENUM_CLASS_FLAGS(EInstancedActorsFragmentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-662999"></a>

## UE::InstancedActors::Utils::DetermineActorSpawnerSubsystemClass

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 64 · prototype

```
TSubclassOf<UMassActorSpawnerSubsystem> UE::InstancedActors::Utils::DetermineActorSpawnerSubsystemClass(const UWorld & World)
```

[Разбор связанной реализации](symbols-0663.md#sym-662558)

<a id="sym-663000"></a>

## UE::InstancedActors::Utils::GetServerInstancedActorsSpawnerSubsystem

Plugins/Runtime/InstancedActors/Source/InstancedActors/Public/InstancedActorsTypes.h, строка 65 · prototype

```
UServerInstancedActorsSpawnerSubsystem * UE::InstancedActors::Utils::GetServerInstancedActorsSpawnerSubsystem(const UWorld & World)
```

[Разбор связанной реализации](symbols-0663.md#sym-662559)

