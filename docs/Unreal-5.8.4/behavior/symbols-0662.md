# Записи 661001–662000

[По модулям](README.md) · [Предыдущий том](symbols-0661.md) · [Следующий том](symbols-0663.md)

<a id="sym-661001"></a>

## FMidiTrack::SetName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 69 · function

```
void FMidiTrack::SetName(const FString & InName)
```

AST · строки 69–84

```
71 Перебор — for (auto& Event : Events)
73   Если (Event.GetMsg().MsgType() == FMidiMsg::EType::Text)
75     Объявляет — FMidiMsg& Message = Event.GetMsg();
76     Если (Message.GetTextType() == Harmonix::Midi::Constants::GMeta_TrackName)
78       Записывает в Strings[Message.GetTextIndex()] значение InName
79       Завершает вызов без значения
83 Вызывает UE_LOGF(LogMIDI, Warning, "Cannot set name of track to %ls: track does not contain a track name event", *InName)
```

<a id="sym-661002"></a>

## FMidiTrack::GetName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 86 · function

```
const FString * FMidiTrack::GetName() const
```

AST · строки 86–100

```
88 Перебор — for (auto& Event : Events)
90   Если (Event.GetMsg().MsgType() == FMidiMsg::EType::Text)
92     Объявляет — const FMidiMsg& Message = Event.GetMsg();
93     Если (Message.GetTextType() == Harmonix::Midi::Constants::GMeta_TrackName)
95       Возвращает &GetTextAtIndex(Message.GetTextIndex())
99 Возвращает nullptr
```

<a id="sym-661003"></a>

## FMidiTrack::AddEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 102 · function

```
void FMidiTrack::AddEvent(const FMidiEvent & Event)
```

AST · строки 102–133

```
104 Если (!Events.IsEmpty() && Event < Events.Last())
106   Записывает в Sorted значение false
109 Если (PrimaryMidiChannel == -1 && Event.GetMsg().MsgType() == FMidiMsg::EType::Std)
111   Записывает в PrimaryMidiChannel значение Event.GetMsg().GetStdChannel()
115 Если (Event.GetTick() == 0 && Event.GetMsg().MsgType() == FMidiMsg::EType::Text && Event.GetMsg().GetTextType() == Harmonix::Midi::Constants::GMeta_TrackName)
117   Перебор — for (auto& ExistingEvent : Events)
119     Если (ExistingEvent.GetTick() != 0)
121       Выходит из ближайшего цикла или switch — break;
123     Объявляет — const FMidiMsg& Message = ExistingEvent.GetMsg();
124     Если (Message.MsgType() == FMidiMsg::EType::Text && Message.GetTextType() == Harmonix::Midi::Constants::GMeta_TrackName)
126       Записывает в ExistingEvent значение Event
127       Завершает вызов без значения
132 Вызывает Events.Add(Event)
```

<a id="sym-661004"></a>

## FMidiTrack::ChangeTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 135 · function

```
void FMidiTrack::ChangeTick(FMidiEventList::TIterator Iterator,int32 NewTick)
```

AST · строки 135–143

```
138 Вызывает check(Iterator.GetIndex() < Events.Num())
141 Записывает в Iterator->Tick значение NewTick
142 Записывает в Sorted значение false
```

<a id="sym-661005"></a>

## FMidiTrack::WriteStdMidi

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 145 · function

```
void FMidiTrack::WriteStdMidi(FMidiWriter & Writer) const
```

AST · строки 145–155

```
147 Вызывает ensureAlwaysMsgf(Sorted, TEXT("Midi events on track \"%s\" are not sorted! Code that built this midi track should call Sort() before attempting to export Standard MIDI file."), GetName() ? **GetName() : TEXT("<unnamed>"))
149 Перебор — for (auto& Event : Events)
151   Вызывает Event.WriteStdMidi(Writer, *this)
154 Вызывает Writer.EndOfTrack()
```

<a id="sym-661006"></a>

## FMidiTrack::Sort

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 157 · function

```
void FMidiTrack::Sort()
```

AST · строки 157–167

```
159 Если (Sorted)
161   Завершает вызов без значения
164 Вызывает Events.StableSort()
166 Записывает в Sorted значение true
```

<a id="sym-661007"></a>

## FMidiTrack::ClearEventsAfter

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 169 · function

```
void FMidiTrack::ClearEventsAfter(int32 Tick,bool IncludeTick)
```

AST · строки 169–181

```
172 Цикл — for (int32 i = Events.Num() - 1; i > 0 && Events[i].GetTick() >= Tick; --i)
174   Объявляет — FMidiEvent& Event = Events[i];
175   Если (Event.GetTick() > Tick || (Event.GetTick() == Tick && IncludeTick))
177     Вызывает Events.RemoveAt(i, EAllowShrinking::No)
180 Вызывает Events.Shrink()
```

<a id="sym-661008"></a>

## FMidiTrack::ClearEventsBefore

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 183 · function

```
void FMidiTrack::ClearEventsBefore(int32 Tick,bool IncludeTick)
```

AST · строки 183–191

```
186 Цикл с условием — while (Events.Num() > 0 && (Events[0].GetTick() < Tick || (Events[0].GetTick() == Tick && IncludeTick)))
188   Вызывает Events.RemoveAt(0, EAllowShrinking::No)
190 Вызывает Events.Shrink()
```

<a id="sym-661009"></a>

## FMidiTrack::CopyEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 193 · function

```
int32 FMidiTrack::CopyEvents(FMidiTrack & SourceTrack,int32 FromTick,int32 ThruTick,int32 TickOffset,bool Clear,int32 MinNote,int32 MaxNote,int32 NoteTranspose,bool FilterTrackName)
```

AST · строки 193–260

```
196 Если (Clear)
198   Вызывает Events.Empty()
201 Объявляет — int32 NumCopied = 0;
202 Объявляет — const FMidiEventList& SourceEvents = SourceTrack.GetRawEvents();
203 Перебор — for (auto& SourceEvent : SourceEvents)
205   Если (SourceEvent.GetTick() < FromTick)
207     Переходит к следующей итерации — continue;
209   Если (SourceEvent.GetTick() > ThruTick)
211     Выходит из ближайшего цикла или switch — break;
214   Объявляет — const FMidiMsg& SourceMessage = SourceEvent.GetMsg();
215   Если (SourceMessage.MsgType() == FMidiMsg::EType::Std && (SourceMessage.GetStdStatusType() == Harmonix::Midi::Constants::GNoteOn || SourceMessage.GetStdStatusType() == Harmonix::Midi::Constants::GNoteOff))
220     Объявляет — int32 NoteNum = SourceMessage.GetStdData1();
221     Если (NoteNum < MinNote || NoteNum > MaxNote)
223       Переходит к следующей итерации — continue;
225     Объявляет — FMidiMsg NewMessage(SourceMessage.GetStdStatus(), SourceMessage.GetStdData1() + NoteTranspose, SourceMessage.GetStdData2());
226     Вызывает AddEvent(FMidiEvent(SourceEvent.GetTick() + TickOffset, NewMessage))
228   Иначе
228     Если (SourceMessage.MsgType() == FMidiMsg::EType::Text)
233       Если (SourceMessage.GetTextType() == Harmonix::Midi::Constants::GMeta_TrackName && FilterTrackName)
235         Переходит к следующей итерации — continue;
239       Объявляет — const FString& EventText = SourceTrack.GetTextAtIndex(SourceMessage.GetTextIndex());
242       Объявляет — int32 TextIndex = AddText(EventText);
245       Объявляет — FMidiMsg NewMessage = FMidiMsg::CreateText(TextIndex, SourceMessage.GetTextType());
248       Вызывает AddEvent(FMidiEvent(SourceEvent.GetTick() + TickOffset, NewMessage))
250     Иначе
252       Вызывает AddEvent(FMidiEvent(SourceEvent.GetTick() + TickOffset, SourceEvent.GetMsg()))
254   Операция — NumCopied++
257 Вызывает Sort()
259 Возвращает NumCopied
```

<a id="sym-661010"></a>

## FMidiTrack::GetAllocatedSize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiTrack.cpp, строка 262 · function

```
SIZE_T FMidiTrack::GetAllocatedSize() const
```

AST · строки 262–270

```
264 Объявляет — SIZE_T AllocatedSize = sizeof(FMidiTrack) + Events.GetAllocatedSize() + Strings.GetAllocatedSize();
265 Перебор — for (const FString& String : Strings)
267   Обновляет AllocatedSize операцией += с String.GetAllocatedSize()
269 Возвращает AllocatedSize
```

<a id="sym-661011"></a>

## FMidiVoiceGeneratorBase::FMidiVoiceGeneratorBase

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiVoiceId.cpp, строка 8 · function

```
FMidiVoiceGeneratorBase::FMidiVoiceGeneratorBase()
```

AST · строки 8–17

```
10 Объявляет — FScopeLock Lock(&GeneratorIdLock);
11 Записывает в IdBits значение NextGeneratorId++
12 Если (NextGeneratorId >= (1L << IdWidth))
14   Записывает в NextGeneratorId значение 1
16 Обновляет IdBits операцией <<= с (32 - IdWidth)
```

<a id="sym-661012"></a>

## FMidiWriter::FMidiWriter

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 9 · function

```
FMidiWriter::FMidiWriter(FArchive & OutArchive,int32 InTicksPerQuarterNote)
```

AST · строки 9–21

```
10 Инициализирует — : Archive(OutArchive) , TicksPerQuarterNote(InTicksPerQuarterNote) , CurTick(0) , Closed(false)
15 Вызывает check (!OutArchive.IsLoading())
16 Записывает в OutArchive.ArForceByteSwapping значение PLATFORM_LITTLE_ENDIAN == 1
18 Объявляет — TSharedPtr<FBufferWriter> Writer = MakeShared<FBufferWriter>(FMemory::Malloc(1024), 1024, EBufferWriterFlags::TakeOwnership | EBufferWriterFlags::AllowResize);
19 Вызывает TrackWriters.Add(Writer)
20 Записывает в CurrentWriter значение TrackWriters.Last()
```

<a id="sym-661013"></a>

## FMidiWriter::~FMidiWriter

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 23 · function

```
FMidiWriter::~FMidiWriter()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Close()
```

<a id="sym-661014"></a>

## FMidiWriter::Close

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 28 · function

```
void FMidiWriter::Close()
```

AST · строки 28–38

```
30 Если (Closed)
32   Завершает вызов без значения
34 Вызывает Write()
35 Вызывает TrackWriters.Empty()
36 Записывает в CurrentWriter значение nullptr
37 Записывает в Closed значение true
```

<a id="sym-661015"></a>

## FMidiWriter::EndOfTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 40 · function

```
void FMidiWriter::EndOfTrack()
```

AST · строки 40–50

```
42 Вызывает ProcessTick(CurTick)
43 Вызывает _WRITE_TRACK_MIDI_BYTE(Harmonix::Midi::Constants::GFile_Meta)
44 Вызывает _WRITE_TRACK_MIDI_BYTE(Harmonix::Midi::Constants::GMeta_EndOfTrack)
45 Вызывает _WRITE_TRACK_MIDI_BYTE(0)
46 Объявляет — TSharedPtr<FBufferWriter> Writer = MakeShared<FBufferWriter>(FMemory::Malloc(1024), 1024, EBufferWriterFlags::TakeOwnership | EBufferWriterFlags::AllowResize);
47 Вызывает TrackWriters.Add(Writer)
48 Записывает в CurrentWriter значение TrackWriters.Last()
49 Записывает в CurTick значение 0
```

<a id="sym-661016"></a>

## FMidiWriter::MidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 52 · function

```
void FMidiWriter::MidiMessage(int32 Tick,uint8 Status,uint8 Data1,uint8 Data2)
```

AST · строки 52–80

```
54 Объявляет — using namespace Harmonix::Midi::Constants;
55 Вызывает ProcessTick(Tick)
57 Операция — *CurrentWriter << Status
60 Выбор ветви — switch (Status & GMessageTypeMask)
62   Ветка GNoteOn
63   Ветка GNoteOff
64   Ветка GControl
65   Ветка GPitch
66   Ветка GPolyPres
67     Операция — *CurrentWriter << Data1 << Data2
68     Выходит из ближайшего цикла или switch — break;
71   Ветка GProgram
72   Ветка GChanPres
73     Операция — *CurrentWriter << Data1
74     Выходит из ближайшего цикла или switch — break;
76   Ветка default
77     Вызывает checkNoEntry()
78     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-661017"></a>

## FMidiWriter::Tempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 82 · function

```
void FMidiWriter::Tempo(int32 Tick,int32 Tempo)
```

AST · строки 82–93

```
84 Объявляет — using namespace Harmonix::Midi::Constants;
85 Вызывает check(Tempo <= 0xFFFFFF)
86 Вызывает ProcessTick(Tick)
87 Вызывает _WRITE_TRACK_MIDI_BYTE(GFile_Meta)
88 Вызывает _WRITE_TRACK_MIDI_BYTE(GMeta_Tempo)
89 Вызывает _WRITE_TRACK_MIDI_BYTE(0x03)
90 Вызывает _WRITE_TRACK_MIDI_BYTE(uint8((Tempo >> 16) & 0xFF))
91 Вызывает _WRITE_TRACK_MIDI_BYTE(uint8((Tempo >> 8) & 0xFF))
92 Вызывает _WRITE_TRACK_MIDI_BYTE(uint8(Tempo & 0xFF))
```

<a id="sym-661018"></a>

## FMidiWriter::Text

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 95 · function

```
void FMidiWriter::Text(int32 Tick,const TCHAR * Str,uint8 Type)
```

AST · строки 95–106

```
97 Вызывает check(Type >= 0x01 && Type <= 0x07)
98 Вызывает ProcessTick(Tick)
99 Вызывает _WRITE_TRACK_MIDI_BYTE(Harmonix::Midi::Constants::GFile_Meta)
100 Вызывает _WRITE_TRACK_MIDI_BYTE(Type)
102 Объявляет — auto TextAsUtf8 = StringCast<UTF8CHAR>(Str);
103 Объявляет — int32 Length = TextAsUtf8.Length();
104 Вызывает Midi::VarLenNumber::Write(*CurrentWriter, (int32)Length)
105 Вызывает CurrentWriter->Serialize(const_cast<FGenericPlatformTypes::UTF8CHAR*>(TextAsUtf8.Get()), Length)
```

<a id="sym-661019"></a>

## FMidiWriter::TimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 108 · function

```
void FMidiWriter::TimeSignature(int32 Tick,int32 Numerator,int32 Denominator)
```

AST · строки 108–125

```
110 Объявляет — using namespace Harmonix::Midi::Constants;
111 Вызывает check(Numerator > 0)
112 Вызывает check(Denominator > 0)
113 Вызывает ProcessTick(Tick)
114 Вызывает _WRITE_TRACK_MIDI_BYTE(GFile_Meta)
115 Вызывает _WRITE_TRACK_MIDI_BYTE(GMeta_TimeSig)
116 Вызывает _WRITE_TRACK_MIDI_BYTE(0x04)
117 Вызывает _WRITE_TRACK_MIDI_BYTE(uint8(Numerator))
120 Вызывает _WRITE_TRACK_MIDI_BYTE(uint8(FMath::Log2(float(Denominator))))
123 Вызывает _WRITE_TRACK_MIDI_BYTE(24)
124 Вызывает _WRITE_TRACK_MIDI_BYTE(8)
```

<a id="sym-661020"></a>

## FMidiWriter::ProcessTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 128 · function

```
void FMidiWriter::ProcessTick(int32 Tick)
```

AST · строки 128–134

```
130 Вызывает check(!Closed)
131 Вызывает check(Tick >= CurTick)
132 Вызывает Midi::VarLenNumber::Write(*CurrentWriter, uint32(Tick - CurTick))
133 Записывает в CurTick значение Tick
```

<a id="sym-661021"></a>

## FMidiWriter::Write

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 136 · function

```
void FMidiWriter::Write()
```

AST · строки 136–149

```
140 Вызывает check(TrackWriters.Last()->Tell() == 0)
141 Вызывает TrackWriters.SetNum(TrackWriters.Num()-1)
143 Вызывает WriteFileHeader()
145 Перебор — for (auto& Writer : TrackWriters)
147   Вызывает WriteTrack(*Writer)
```

<a id="sym-661022"></a>

## FMidiWriter::WriteFileHeader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 151 · function

```
void FMidiWriter::WriteFileHeader()
```

AST · строки 151–165

```
153 Вызывает _WRITE_FILE_MIDI_BYTE('M')
154 Вызывает _WRITE_FILE_MIDI_BYTE('T')
155 Вызывает _WRITE_FILE_MIDI_BYTE('h')
156 Вызывает _WRITE_FILE_MIDI_BYTE('d')
157 Объявляет — uint32 Uint32Buffer = 6;
158 Операция — Archive << Uint32Buffer
159 Объявляет — uint16 Uint16Buffer = 1;
160 Операция — Archive << Uint16Buffer
161 Записывает в Uint16Buffer значение TrackWriters.Num()
162 Операция — Archive << Uint16Buffer
163 Записывает в Uint16Buffer значение TicksPerQuarterNote
164 Операция — Archive << Uint16Buffer
```

<a id="sym-661023"></a>

## FMidiWriter::WriteTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MidiWriter.cpp, строка 167 · function

```
void FMidiWriter::WriteTrack(FBufferWriter & TrackArchive)
```

AST · строки 167–176

```
169 Вызывает _WRITE_FILE_MIDI_BYTE('M')
170 Вызывает _WRITE_FILE_MIDI_BYTE('T')
171 Вызывает _WRITE_FILE_MIDI_BYTE('r')
172 Вызывает _WRITE_FILE_MIDI_BYTE('k')
173 Объявляет — uint32 TrackBytes = TrackArchive.Tell();
174 Операция — Archive << TrackBytes
175 Вызывает Archive.Serialize(TrackArchive.GetWriterData(), TrackBytes)
```

<a id="sym-661024"></a>

## FMusicalTimeSpan::CalcPositionInSpan

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpan.cpp, строка 10 · function

```
float FMusicalTimeSpan::CalcPositionInSpan(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

AST · строки 10–23

```
12 Если (Position.TimeSigDenominator == 0)
14   Возвращает 0.0f
17 Если (Offset != 0)
19   Возвращает CalcPositionInSpanWithOffset(Position, Maps)
22 Возвращает CalcPositionInSpanNoOffset(Position, Maps)
```

<a id="sym-661025"></a>

## FMusicalTimeSpan::CalcPositionInSpanWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpan.cpp, строка 25 · function

```
float FMusicalTimeSpan::CalcPositionInSpanWithOffset(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

AST · строки 25–108

```
27 Объявляет — using namespace Harmonix::Midi::Constants;
28 Объявляет — FMidiSongPos OffsetPosition;
30 Объявляет — int32 UnadjustedTick = Maps.MsToTick(Position.SecondsIncludingCountIn * 1000.0f);
31 Объявляет — int32 AdjustedTick = -1;
32 Выбор ветви — switch (OffsetUnits)
34   Ветка EMusicTimeSpanOffsetUnits::Ms
36     Вызывает OffsetPosition.SetByTime(Position.SecondsIncludingCountIn * 1000.0f - Offset, Maps)
38     Выходит из ближайшего цикла или switch — break;
39   Ветка EMusicTimeSpanOffsetUnits::Bars
41     Объявляет — float FractionalBar = Position.BarsIncludingCountIn + Maps.GetStartBar() - Offset;
42     Объявляет — int32 Tick = Maps.FractionalBarIncludingCountInToTick(FractionalBar);
43     Вызывает OffsetPosition.SetByTick((float)Tick, Maps)
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EMusicTimeSpanOffsetUnits::Beats
48     Объявляет — float Beat = Position.BeatsIncludingCountIn - Offset;
49     Вызывает OffsetPosition.SetByTime(Maps.GetMsAtBeat(Beat), Maps)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EMusicTimeSpanOffsetUnits::ThirtySecondNotes
53     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset / 8
54     Выходит из ближайшего цикла или switch — break;
55   Ветка EMusicTimeSpanOffsetUnits::SixteenthNotes
56     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset / 4
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EMusicTimeSpanOffsetUnits::EighthNotes
59     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset / 2
60     Выходит из ближайшего цикла или switch — break;
61   Ветка EMusicTimeSpanOffsetUnits::QuarterNotes
62     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset
63     Выходит из ближайшего цикла или switch — break;
64   Ветка EMusicTimeSpanOffsetUnits::HalfNotes
65     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 2
66     Выходит из ближайшего цикла или switch — break;
67   Ветка EMusicTimeSpanOffsetUnits::WholeNotes
68     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 4
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EMusicTimeSpanOffsetUnits::DottedSixteenthNotes
71     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 3 / 8
72     Выходит из ближайшего цикла или switch — break;
73   Ветка EMusicTimeSpanOffsetUnits::DottedEighthNotes
74     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 3 / 4
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EMusicTimeSpanOffsetUnits::DottedQuarterNotes
77     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 3 / 2
78     Выходит из ближайшего цикла или switch — break;
79   Ветка EMusicTimeSpanOffsetUnits::DottedHalfNotes
80     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 3
81     Выходит из ближайшего цикла или switch — break;
82   Ветка EMusicTimeSpanOffsetUnits::DottedWholeNotes
83     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 6
84     Выходит из ближайшего цикла или switch — break;
85   Ветка EMusicTimeSpanOffsetUnits::SixteenthNoteTriplets
86     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset / 6
87     Выходит из ближайшего цикла или switch — break;
88   Ветка EMusicTimeSpanOffsetUnits::EighthNoteTriplets
89     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset / 3
90     Выходит из ближайшего цикла или switch — break;
91   Ветка EMusicTimeSpanOffsetUnits::QuarterNoteTriplets
92     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 2 / 3
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EMusicTimeSpanOffsetUnits::HalfNoteTriplets
95     Записывает в AdjustedTick значение UnadjustedTick - GTicksPerQuarterNoteInt * Offset * 4 / 3
96     Выходит из ближайшего цикла или switch — break;
97   Ветка default
98     Вызывает checkNoEntry()
99     Выходит из ближайшего цикла или switch — break;
102 Если (AdjustedTick > 0)
104   Вызывает OffsetPosition.SetByTick(AdjustedTick, Maps)
107 Возвращает CalcPositionInSpanNoOffset(OffsetPosition, Maps)
```

<a id="sym-661026"></a>

## FMusicalTimeSpan::CalcPositionInSpanNoOffset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpan.cpp, строка 110 · function

```
float FMusicalTimeSpan::CalcPositionInSpanNoOffset(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

AST · строки 110–117

```
112 Если (LengthUnits == EMusicTimeSpanLengthUnits::Bars || LengthUnits == EMusicTimeSpanLengthUnits::Beats)
114   Возвращает CalculateEnclosingVariableSizeSpanExtents(Position, Maps)
116 Возвращает CalculateEnclosingFixedSizeSpanExtents(Position, Maps)
```

<a id="sym-661027"></a>

## FMusicalTimeSpan::CalcPositionInSpan

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpan.cpp, строка 120 · function

```
float FMusicalTimeSpan::CalcPositionInSpan(float Ms,const ISongMapEvaluator & Maps) const
```

AST · строки 120–125

```
122 Объявляет — FMidiSongPos Position;
123 Вызывает Position.SetByTime(Ms, Maps)
124 Возвращает CalcPositionInSpan(Position, Maps)
```

<a id="sym-661028"></a>

## FMusicalTimeSpan::CalculateEnclosingVariableSizeSpanExtents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpan.cpp, строка 127 · function

```
float FMusicalTimeSpan::CalculateEnclosingVariableSizeSpanExtents(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

AST · строки 127–154

```
129 Выбор ветви — switch (LengthUnits)
131   Ветка EMusicTimeSpanLengthUnits::Bars
133     Объявляет — float Progress = FMath::Fractional(Position.BarsIncludingCountIn / Length);
134     Если (Progress < 0.0f)
136       Обновляет Progress операцией += с 1.0f
138     Возвращает Progress
140   Ветка EMusicTimeSpanLengthUnits::Beats
142     Объявляет — float Progress = FMath::Fractional(Position.BeatsIncludingCountIn / Length);
143     Если (Progress < 0.0f)
145       Обновляет Progress операцией += с 1.0f
147     Возвращает Progress
149   Ветка default
150     Вызывает checkNoEntry()
151     Выходит из ближайшего цикла или switch — break;
153 Возвращает 0.0f
```

<a id="sym-661029"></a>

## FMusicalTimeSpan::CalculateEnclosingFixedSizeSpanExtents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpan.cpp, строка 156 · function

```
float FMusicalTimeSpan::CalculateEnclosingFixedSizeSpanExtents(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

AST · строки 156–216

```
158 Объявляет — int32 Tick = Maps.MsToTick(Position.SecondsIncludingCountIn * 1000.0f);
159 Объявляет — int32 MidiTTQ = Maps.GetTicksPerQuarterNote();
160 Объявляет — int32 GridUnitTicks = 1;
161 Выбор ветви — switch (LengthUnits)
163   Ветка EMusicTimeSpanLengthUnits::ThirtySecondNotes
164     Записывает в GridUnitTicks значение MidiTTQ / 8
165     Выходит из ближайшего цикла или switch — break;
166   Ветка EMusicTimeSpanLengthUnits::SixteenthNotes
167     Записывает в GridUnitTicks значение MidiTTQ / 4
168     Выходит из ближайшего цикла или switch — break;
169   Ветка EMusicTimeSpanLengthUnits::EighthNotes
170     Записывает в GridUnitTicks значение MidiTTQ / 2
171     Выходит из ближайшего цикла или switch — break;
172   Ветка EMusicTimeSpanLengthUnits::QuarterNotes
173     Записывает в GridUnitTicks значение MidiTTQ
174     Выходит из ближайшего цикла или switch — break;
175   Ветка EMusicTimeSpanLengthUnits::HalfNotes
176     Записывает в GridUnitTicks значение MidiTTQ * 2
177     Выходит из ближайшего цикла или switch — break;
178   Ветка EMusicTimeSpanLengthUnits::WholeNotes
179     Записывает в GridUnitTicks значение MidiTTQ * 4
180     Выходит из ближайшего цикла или switch — break;
181   Ветка EMusicTimeSpanLengthUnits::DottedSixteenthNotes
182     Записывает в GridUnitTicks значение MidiTTQ * 3 / 8
183     Выходит из ближайшего цикла или switch — break;
184   Ветка EMusicTimeSpanLengthUnits::DottedEighthNotes
185     Записывает в GridUnitTicks значение MidiTTQ * 3 / 4
186     Выходит из ближайшего цикла или switch — break;
187   Ветка EMusicTimeSpanLengthUnits::DottedQuarterNotes
188     Записывает в GridUnitTicks значение MidiTTQ * 3 / 2
189     Выходит из ближайшего цикла или switch — break;
190   Ветка EMusicTimeSpanLengthUnits::DottedHalfNotes
191     Записывает в GridUnitTicks значение MidiTTQ * 3
192     Выходит из ближайшего цикла или switch — break;
193   Ветка EMusicTimeSpanLengthUnits::DottedWholeNotes
194     Записывает в GridUnitTicks значение MidiTTQ * 6
195     Выходит из ближайшего цикла или switch — break;
196   Ветка EMusicTimeSpanLengthUnits::SixteenthNoteTriplets
197     Записывает в GridUnitTicks значение MidiTTQ / 6
198     Выходит из ближайшего цикла или switch — break;
199   Ветка EMusicTimeSpanLengthUnits::EighthNoteTriplets
200     Записывает в GridUnitTicks значение MidiTTQ / 3
201     Выходит из ближайшего цикла или switch — break;
202   Ветка EMusicTimeSpanLengthUnits::QuarterNoteTriplets
203     Записывает в GridUnitTicks значение MidiTTQ * 2 / 3
204     Выходит из ближайшего цикла или switch — break;
205   Ветка EMusicTimeSpanLengthUnits::HalfNoteTriplets
206     Записывает в GridUnitTicks значение MidiTTQ * 4 / 3
207     Выходит из ближайшего цикла или switch — break;
208   Ветка default
209     Вызывает checkNoEntry()
210     Выходит из ближайшего цикла или switch — break;
212 Объявляет — int32 CellSizeTicks = GridUnitTicks * Length;
213 Объявляет — float InCell = (float) Tick / CellSizeTicks;
214 Объявляет — float Progress = FMath::Fractional(InCell);
215 Возвращает Progress < 0.0f ? 1.0f + Progress : Progress
```

<a id="sym-661030"></a>

## MusicalTimeSpan::CalculateMusicalSpanLengthTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpan.cpp, строка 220 · function

```
int32 MusicalTimeSpan::CalculateMusicalSpanLengthTicks(EMusicTimeSpanLengthUnits Unit,const ISongMapEvaluator & Maps,int32 AtTick)
```

AST · строки 220–291

```
222 Объявляет — int32 MidiTTQ = Maps.GetTicksPerQuarterNote();
223 Объявляет — int32 GridUnitTicks = 1;
224 Выбор ветви — switch (Unit)
226   Ветка EMusicTimeSpanLengthUnits::Bars
228     Объявляет — const FTimeSignature* TimeSig = Maps.GetTimeSignatureAtTick(AtTick);
229     Вызывает check(TimeSig)
230     Объявляет — int32 TicksInBeat = MidiTTQ * 4 / TimeSig->Denominator;
231     Записывает в GridUnitTicks значение TicksInBeat * TimeSig->Numerator
233     Выходит из ближайшего цикла или switch — break;
234   Ветка EMusicTimeSpanLengthUnits::Beats
236     Объявляет — const FTimeSignature* TimeSig = Maps.GetTimeSignatureAtTick(AtTick);
237     Вызывает check(TimeSig)
238     Записывает в GridUnitTicks значение MidiTTQ * 4 / TimeSig->Denominator
240     Выходит из ближайшего цикла или switch — break;
241   Ветка EMusicTimeSpanLengthUnits::ThirtySecondNotes
242     Записывает в GridUnitTicks значение MidiTTQ / 8
243     Выходит из ближайшего цикла или switch — break;
244   Ветка EMusicTimeSpanLengthUnits::SixteenthNotes
245     Записывает в GridUnitTicks значение MidiTTQ / 4
246     Выходит из ближайшего цикла или switch — break;
247   Ветка EMusicTimeSpanLengthUnits::EighthNotes
248     Записывает в GridUnitTicks значение MidiTTQ / 2
249     Выходит из ближайшего цикла или switch — break;
250   Ветка EMusicTimeSpanLengthUnits::QuarterNotes
251     Записывает в GridUnitTicks значение MidiTTQ
252     Выходит из ближайшего цикла или switch — break;
253   Ветка EMusicTimeSpanLengthUnits::HalfNotes
254     Записывает в GridUnitTicks значение MidiTTQ * 2
255     Выходит из ближайшего цикла или switch — break;
256   Ветка EMusicTimeSpanLengthUnits::WholeNotes
257     Записывает в GridUnitTicks значение MidiTTQ * 4
258     Выходит из ближайшего цикла или switch — break;
259   Ветка EMusicTimeSpanLengthUnits::DottedSixteenthNotes
260     Записывает в GridUnitTicks значение MidiTTQ * 3 / 8
261     Выходит из ближайшего цикла или switch — break;
262   Ветка EMusicTimeSpanLengthUnits::DottedEighthNotes
263     Записывает в GridUnitTicks значение MidiTTQ * 3 / 4
264     Выходит из ближайшего цикла или switch — break;
265   Ветка EMusicTimeSpanLengthUnits::DottedQuarterNotes
266     Записывает в GridUnitTicks значение MidiTTQ * 3 / 2
267     Выходит из ближайшего цикла или switch — break;
268   Ветка EMusicTimeSpanLengthUnits::DottedHalfNotes
269     Записывает в GridUnitTicks значение MidiTTQ * 3
270     Выходит из ближайшего цикла или switch — break;
271   Ветка EMusicTimeSpanLengthUnits::DottedWholeNotes
272     Записывает в GridUnitTicks значение MidiTTQ * 6
273     Выходит из ближайшего цикла или switch — break;
274   Ветка EMusicTimeSpanLengthUnits::SixteenthNoteTriplets
275     Записывает в GridUnitTicks значение MidiTTQ / 6
276     Выходит из ближайшего цикла или switch — break;
277   Ветка EMusicTimeSpanLengthUnits::EighthNoteTriplets
278     Записывает в GridUnitTicks значение MidiTTQ / 3
279     Выходит из ближайшего цикла или switch — break;
280   Ветка EMusicTimeSpanLengthUnits::QuarterNoteTriplets
281     Записывает в GridUnitTicks значение MidiTTQ * 2 / 3
282     Выходит из ближайшего цикла или switch — break;
283   Ветка EMusicTimeSpanLengthUnits::HalfNoteTriplets
284     Записывает в GridUnitTicks значение MidiTTQ * 4 / 3
285     Выходит из ближайшего цикла или switch — break;
286   Ветка default
287     Вызывает checkNoEntry()
288     Выходит из ближайшего цикла или switch — break;
290 Возвращает GridUnitTicks
```

<a id="sym-661031"></a>

## Midi::ParseMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpecifier.cpp, строка 11 · function

```
FMusicTimestamp Midi::ParseMusicTimestamp(const FString & Str,EMusicTimeStringFormat Format)
```

AST · строки 11–88

```
13 Объявляет — FString MutableStr = Str;
14 Вызывает MutableStr.ReplaceCharInline(':','.')
15 Объявляет — int32 NumDelimiters = 0;
16 Цикл — for (int32 i = 0; i < MutableStr.Len(); ++i)
18   Если (MutableStr[i] == '.')
20     Операция — NumDelimiters++
23 Объявляет — TArray<FString> Parts;
24 Вызывает MutableStr.ParseIntoArray(Parts, TEXT("."))
26 Вызывает ensureAlwaysMsgf(NumDelimiters <= 2, TEXT("Enexpected number of delimiters in music time string %s."), *Str)
27 Перебор — for (const FString& P : Parts)
29   Вызывает ensureAlwaysMsgf(P.IsNumeric(), TEXT("Enexpected character in music time string %s (%s)."), *Str, *P)
32 Объявляет — FMusicTimestamp Result;
34 Если (Parts.Num() == 0)
36   Если (Format == EMusicTimeStringFormat::Duration)
37     Возвращает {0, 0.0f}
38   Возвращает {1, 1.0f}
41 Объявляет — int32 PartIndex = 0;
42 Если (Parts.Num() > 2)
44   Записывает в Result.Bar значение FCString::Atoi(*Parts[PartIndex++])
45   Если (Result.Bar < 0 && Format == EMusicTimeStringFormat::Duration)
47     Вызывает UE_LOGF(LogMIDI, Warning, "Unexpected bar value specified in midi duration string \"%ls\". Bar in duration string should be >= 0!",*Str)
48     Записывает в Result.Bar значение 0
51 Иначе
51   Если (Format == EMusicTimeStringFormat::Duration)
53     Записывает в Result.Bar значение 0
55   Иначе
57     Записывает в Result.Bar значение 1
60 Если (Parts.Num() > 1 || (Parts.Num() == 1 && NumDelimiters == 0))
62   Записывает в Result.Beat значение (float)FCString::Atoi(*Parts[PartIndex++])
63   Если (Result.Beat < 1.0f && Format == EMusicTimeStringFormat::Position)
65     Вызывает UE_LOGF(LogMIDI, Warning, "Unexpected beat value specified in midi position string %ls. Beat in position string should be >= 1!", *Str)
66     Записывает в Result.Beat значение 1
68   Иначе
68     Если (Result.Beat < 0 && Format == EMusicTimeStringFormat::Duration)
70       Вызывает UE_LOGF(LogMIDI, Warning, "Unexpected beat value specified in midi duration string %ls. Beat in duration string should be >= 0!", *Str)
71       Записывает в Result.Beat значение 0
75 Если (PartIndex < Parts.Num())
77   Объявляет — float div = FMath::Pow(10.0f, (float)Parts[PartIndex].Len());
78   Объявляет — float num = (float)FCString::Atoi(*Parts[PartIndex]);
79   Если (num < 0)
81     Вызывает UE_LOGF(LogMIDI, Warning, "Unexpected negative value found in fractional beat portion of midi time specifier string %ls. Using 0 for fractional portion!", *Str)
82     Записывает в num значение 0.0f
84   Обновляет Result.Beat операцией += с num / div
87 Возвращает Result
```

<a id="sym-661032"></a>

## Midi::FormatBarBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpecifier.cpp, строка 90 · function

```
FString Midi::FormatBarBeat(const FMusicTimestamp & Timestamp,EMusicTimeStringFormat Format)
```

AST · строки 90–96

```
92 Объявляет — TStringBuilder<32> Builder;
93 Операция — Builder << Timestamp.Bar << ":"
94 Вызывает Builder.Appendf(TEXT("%.3f"), Timestamp.Beat)
95 Возвращает Builder.ToString()
```

<a id="sym-661033"></a>

## Midi::BarBeatStringtoMidiTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpecifier.cpp, строка 98 · function

```
int32 Midi::BarBeatStringtoMidiTick(const FString & Str,const FBarMap * BarMap,EMusicTimeStringFormat Format)
```

AST · строки 98–102

```
100 Объявляет — FMusicTimestamp Timestamp = ParseMusicTimestamp(Str, Format);
101 Возвращает BarMap->MusicTimestampToTick(Timestamp)
```

<a id="sym-661034"></a>

## Midi::MidiTickFormat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/MusicTimeSpecifier.cpp, строка 104 · function

```
FString Midi::MidiTickFormat(int32 InTick,const FBarMap * Map,EMusicTimeStringFormat Format)
```

AST · строки 104–115

```
106 Если (InTick >= 0 && Map)
108   Объявляет — FMusicTimestamp Timestamp = Map->TickToMusicTimestamp(InTick);
109   Возвращает FormatBarBeat(Timestamp, Format)
112 Объявляет — TStringBuilder<32> Builder;
113 Операция — Builder << TEXT("tick ") << InTick
114 Возвращает Builder.ToString()
```

<a id="sym-661035"></a>

## FSectionMap::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 9 · function

```
bool FSectionMap::operator ==(const FSectionMap & Other) const
```

AST · строки 9–24

```
11 Если (TicksPerQuarterNote != Other.TicksPerQuarterNote || Points.Num() != Other.Points.Num())
13   Возвращает false
16 Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num(); ++PointIndex)
18   Если (Points[PointIndex] != Other.Points[PointIndex])
20     Возвращает false
23 Возвращает true
```

<a id="sym-661036"></a>

## FSectionMap::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 26 · function

```
void FSectionMap::Finalize(int32 LastTick)
```

Передаёт управление FMusicMapUtl::Finalize с аргументами Points, LastTick. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FMusicMapUtl::Finalize(Points, LastTick)
```

<a id="sym-661037"></a>

## FSectionMap::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 31 · function

```
void FSectionMap::Empty()
```

Передаёт управление Points.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Points.Empty()
```

<a id="sym-661038"></a>

## FSectionMap::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 36 · function

```
void FSectionMap::Copy(const FSectionMap & Other,int32 StartTick,int32 EndTick)
```

AST · строки 36–40

```
38 Записывает в TicksPerQuarterNote значение Other.TicksPerQuarterNote
39 Вызывает FMusicMapUtl::Copy(Other.Points, Points, StartTick, EndTick)
```

<a id="sym-661039"></a>

## FSectionMap::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 42 · function

```
bool FSectionMap::IsEmpty() const
```

Возвращает результат Points.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Points.IsEmpty()
```

<a id="sym-661040"></a>

## FSectionMap::AddSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 47 · function

```
bool FSectionMap::AddSection(const FString & Name,int32 InStartTick,int32 InLengthTicks,bool SortNow)
```

AST · строки 47–51

```
49 Вызывает FMusicMapUtl::AddPoint<FSongSection, FString>(Name, Points, InStartTick, SortNow, InLengthTicks)
50 Возвращает true
```

<a id="sym-661041"></a>

## FSectionMap::TickToSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 53 · function

```
int32 FSectionMap::TickToSectionIndex(int32 Tick) const
```

Возвращает результат FMusicMapUtl::GetPointIndexForTick с аргументами Points, Tick. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FMusicMapUtl::GetPointIndexForTick(Points, Tick)
```

<a id="sym-661042"></a>

## FSectionMap::TickToSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 58 · function

```
const FSongSection * FSectionMap::TickToSection(int32 Tick) const
```

AST · строки 58–66

```
60 Объявляет — int32 SectionIndex = FMusicMapUtl::GetPointIndexForTick(Points, Tick);
61 Если (SectionIndex != -1)
63   Возвращает &Points[SectionIndex]
65 Возвращает nullptr
```

<a id="sym-661043"></a>

## FSectionMap::GetSectionStartTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 68 · function

```
int32 FSectionMap::GetSectionStartTick(const FString & Name) const
```

AST · строки 68–76

```
70 Объявляет — const FSongSection* Section = FindSectionInfo(Name);
71 Если (!Section)
73   Возвращает -1
75 Возвращает Section->StartTick
```

<a id="sym-661044"></a>

## FSectionMap::GetSectionStartTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 78 · function

```
int32 FSectionMap::GetSectionStartTick(int32 SectionIndex) const
```

AST · строки 78–85

```
80 Если (SectionIndex < 0 || SectionIndex >= Points.Num())
82   Возвращает -1
84 Возвращает Points[SectionIndex].StartTick
```

<a id="sym-661045"></a>

## FSectionMap::GetSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 87 · function

```
const FSongSection * FSectionMap::GetSection(int32 SectionIndex) const
```

AST · строки 87–94

```
89 Если (SectionIndex < 0 || SectionIndex >= Points.Num())
91   Возвращает nullptr
93 Возвращает &Points[SectionIndex]
```

<a id="sym-661046"></a>

## FSectionMap::GetSectionName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 96 · function

```
FString FSectionMap::GetSectionName(int32 SectionIndex) const
```

AST · строки 96–103

```
98 Если (SectionIndex < 0 || SectionIndex >= Points.Num())
100   Возвращает FString()
102 Возвращает Points[SectionIndex].Name
```

<a id="sym-661047"></a>

## FSectionMap::GetSectionNameAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 105 · function

```
FString FSectionMap::GetSectionNameAtTick(int32 Tick) const
```

AST · строки 105–113

```
107 Объявляет — const FSongSection* Section = TickToSection(Tick);
108 Если (!Section)
110   Возвращает FString()
112 Возвращает Section->Name
```

<a id="sym-661048"></a>

## FSectionMap::GetSectionNames

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 115 · function

```
void FSectionMap::GetSectionNames(TArray<FString> & Names) const
```

AST · строки 115–121

```
117 Перебор — for (auto& Section : Points)
119   Вызывает Names.Emplace(Section.Name)
```

<a id="sym-661049"></a>

## FSectionMap::FindSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 123 · function

```
int32 FSectionMap::FindSectionIndex(const FString & Name) const
```

AST · строки 123–133

```
125 Цикл — for (int32 i = 0; i < Points.Num(); ++i)
127   Если (Points[i].Name == Name)
129     Возвращает i
132 Возвращает -1
```

<a id="sym-661050"></a>

## FSectionMap::FindSectionInfo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SectionMap.cpp, строка 135 · function

```
const FSongSection * FSectionMap::FindSectionInfo(const FString & Name) const
```

AST · строки 135–143

```
137 Объявляет — int32 i = FindSectionIndex(Name);
138 Если (i != -1)
140   Возвращает &Points[i]
142 Возвращает nullptr
```

<a id="sym-661051"></a>

## FSongMapReceiver::FSongMapReceiver

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 10 · function

```
FSongMapReceiver::FSongMapReceiver(FSongMaps * Maps)
```

AST · строки 10–15

```
11 Инициализирует — : SongMaps(Maps)
13 Вызывает check(Maps)
14 Вызывает Reset()
```

<a id="sym-661052"></a>

## FSongMapReceiver::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 17 · function

```
bool FSongMapReceiver::Reset()
```

AST · строки 17–27

```
19 Записывает в CurrentTrack значение EMidiTrack::UnknownTrack
20 Записывает в LastTick значение 0
21 Записывает в TrackIndex значение -1
22 Записывает в LastBeatTick значение -1
23 Записывает в LastBeatType значение EMidiNoteAssignments::Invalid
24 Записывает в bHaveBeatFailure значение false
25 Вызывает SongMaps->EmptyAllMaps()
26 Возвращает true
```

<a id="sym-661053"></a>

## FSongMapReceiver::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 29 · function

```
bool FSongMapReceiver::Finalize(int32 InLastFileTick)
```

AST · строки 29–36

```
31 Если (InLastFileTick > LastTick)
33   Записывает в LastTick значение InLastFileTick
35 Возвращает SongMaps->FinalizeRead(Reader)
```

<a id="sym-661054"></a>

## FSongMapReceiver::OnNewTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 38 · function

```
bool FSongMapReceiver::OnNewTrack(int32 NewTrackIndex)
```

AST · строки 38–46

```
40 Записывает в TrackIndex значение NewTrackIndex
41 Если (NewTrackIndex == 0)
43   Записывает в CurrentTrack значение EMidiTrack::FirstTrack
45 Возвращает true
```

<a id="sym-661055"></a>

## FSongMapReceiver::OnEndOfTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 48 · function

```
bool FSongMapReceiver::OnEndOfTrack(int32 InLastTick)
```

AST · строки 48–57

```
50 Если (InLastTick > LastTick)
52   Записывает в LastTick значение InLastTick
54 Записывает в TrackIndex значение -1
55 Записывает в CurrentTrack значение EMidiTrack::UnknownTrack
56 Возвращает true
```

<a id="sym-661056"></a>

## FSongMapReceiver::OnMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 59 · function

```
bool FSongMapReceiver::OnMidiMessage(int32 Tick,uint8 Status,uint8 Data1,uint8 Data2)
```

AST · строки 59–108

```
61 Если (CurrentTrack != EMidiTrack::BeatTrack)
63   Возвращает true
66 Объявляет — using namespace Harmonix::Midi::Constants;
68 Если (GetType(Status) != GNoteOn)
70   Возвращает true
73 Если ((EMidiNoteAssignments)Data1 != EMidiNoteAssignments::NormalBeatPitch && (EMidiNoteAssignments)Data1 != EMidiNoteAssignments::StrongBeatPitch)
75   Возвращает true
80 Если ((LastBeatTick != -1) && !bHaveBeatFailure)
83   Если ((Tick - LastBeatTick) < GTicksPerQuarterNoteInt / 4)
85     Вызывает _LOG_SONGMAP_ERROR("Beat track cannot be faster than 16th notes; beats are less than %d ticks apart at %s", GTicksPerQuarterNoteInt / 4, *FmtTick(Tick))
86     Записывает в bHaveBeatFailure значение true
90   Если ((LastBeatType == EMidiNoteAssignments::StrongBeatPitch) && ((EMidiNoteAssignments)Data1 == EMidiNoteAssignments::StrongBeatPitch))
93     Вызывает _LOG_SONGMAP_ERROR("Two strong beats occur back to back at %s and %s", *FmtTick(LastBeatTick), *FmtTick(Tick))
94     Записывает в bHaveBeatFailure значение true
99 Объявляет — EMusicalBeatType BeatType = ((EMidiNoteAssignments)Data1 == EMidiNoteAssignments::StrongBeatPitch) ? EMusicalBeatType::Strong : EMusicalBeatType::Normal;
100 Если (BeatType == EMusicalBeatType::Strong && FMath::IsNearlyZero(FMath::Frac(SongMaps->GetBarMap().TickToFractionalBarIncludingCountIn(Tick)), UE_KINDA_SMALL_NUMBER))
102   Записывает в BeatType значение EMusicalBeatType::Downbeat
104 Вызывает SongMaps->BeatMap.AddBeat(BeatType, Tick, false)
105 Записывает в LastBeatTick значение Tick
106 Записывает в LastBeatType значение (EMidiNoteAssignments)Data1
107 Возвращает true
```

<a id="sym-661057"></a>

## FSongMapReceiver::OnText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 110 · function

```
bool FSongMapReceiver::OnText(int32 Tick,const FString & Str,uint8 Type)
```

AST · строки 110–130

```
113 Если (Type == Harmonix::Midi::Constants::GMeta_TrackName)
115   Вызывает OnTrackName(Str)
117 Иначе
117   Если (Type == Harmonix::Midi::Constants::GMeta_Text)
119     Выбор ветви — switch (CurrentTrack)
121       Ветка EMidiTrack::SectionTrack
122         Вызывает ReadSectionTrackText(Tick, Str)
123         Выходит из ближайшего цикла или switch — break;
124       Ветка EMidiTrack::ChordTrack
125         Вызывает ReadChordTrackText(Tick, Str)
126         Выходит из ближайшего цикла или switch — break;
129 Возвращает true
```

<a id="sym-661058"></a>

## FSongMapReceiver::OnTempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 132 · function

```
bool FSongMapReceiver::OnTempo(int32 Tick,int32 Tempo)
```

AST · строки 132–150

```
134 Объявляет — using namespace Harmonix::Midi::Constants;
137 Объявляет — float Bpm = MidiTempoToBPM(Tempo);
138 Если (Bpm < GMinMidiFileTempo || Bpm > GMaxMidiFileTempo)
140   Вызывает _LOG_SONGMAP_ERROR("Unsupported MIDI tempo encountered (%f). Tempo must be between %f and %f.", Bpm, GMinMidiFileTempo, GMaxMidiFileTempo)
141   Возвращает false
144 Если (!SongMaps->TempoMap.AddTempoInfoPoint(Tempo, Tick))
146   Вызывает _LOG_SONGMAP_WARNING("Tempo marker at %s (%.f bpm) conflicts with other tempo markers", *FmtTick(Tick), (60000000.0f / Tempo))
147   Возвращает false
149 Возвращает true
```

<a id="sym-661059"></a>

## FSongMapReceiver::OnTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 152 · function

```
bool FSongMapReceiver::OnTimeSignature(int32 Tick,int32 Numerator,int32 Denominator,bool FailOnError)
```

AST · строки 152–163

```
154 Вызывает check(Tick == 0 || SongMaps->BarMap.GetNumTimeSignaturePoints() > 0)
155 Объявляет — int32 BarIndex = SongMaps->BarMap.TickToBarIncludingCountIn(Tick);
157 Если (!SongMaps->BarMap.AddTimeSignatureAtBarIncludingCountIn(BarIndex, Numerator, Denominator, true, FailOnError))
159   Вызывает _LOG_SONGMAP_WARNING("Time signature %d/%d at %s overlaps or conflicts with nearby time signatures", Numerator, Denominator, *FmtTick(Tick))
160   Возвращает false
162 Возвращает true
```

<a id="sym-661060"></a>

## FSongMapReceiver::ReadSectionTrackText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 165 · function

```
void FSongMapReceiver::ReadSectionTrackText(int32 Tick,const FString & Str)
```

Передаёт управление SongMaps->SectionMap.AddSection с аргументами *Str, Tick, 1, false. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает SongMaps->SectionMap.AddSection(*Str, Tick, 1, false)
```

<a id="sym-661061"></a>

## FSongMapReceiver::ReadChordTrackText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 170 · function

```
void FSongMapReceiver::ReadChordTrackText(int32 Tick,const FString & Str)
```

Передаёт управление SongMaps->ChordMap.AddChord с аргументами *Str, Tick, false. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает SongMaps->ChordMap.AddChord(*Str, Tick, false)
```

<a id="sym-661062"></a>

## FSongMapReceiver::OnTrackName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 175 · function

```
void FSongMapReceiver::OnTrackName(const FString & TrackName)
```

AST · строки 175–199

```
177 Объявляет — TArray<FString>& TrackNames = SongMaps->TrackNames;
178 Если (TrackIndex >= TrackNames.Num())
180   Вызывает TrackNames.SetNum(TrackIndex + 1)
182 Записывает в TrackNames[TrackIndex] значение TrackName
184 Если (TrackName == "BEAT" || TrackName == "PULSE")
186   Вызывает OnStartBeatTrack()
187   Завершает вызов без значения
189 Иначе
189   Если (TrackName == "SECTION" || TrackName == "SECTIONS")
191     Вызывает OnStartSectionTrack()
192     Завершает вызов без значения
194   Иначе
194     Если (TrackName == "CHORD" || TrackName == "CHORDS")
196       Вызывает OnStartChordTrack()
197       Завершает вызов без значения
```

<a id="sym-661063"></a>

## FSongMapReceiver::OnStartSectionTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 201 · function

```
void FSongMapReceiver::OnStartSectionTrack()
```

AST · строки 201–207

```
203 Записывает в CurrentTrack значение EMidiTrack::SectionTrack
204 Вызывает ensureAlwaysMsgf(SongMaps->SectionMapIsEmpty(), TEXT("Multiple section tracks in MIDI file %s?"), *GetReader()->GetFilename())
205 Вызывает SongMaps->EmptySectionMap()
206 Завершает вызов без значения
```

<a id="sym-661064"></a>

## FSongMapReceiver::OnStartChordTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 209 · function

```
void FSongMapReceiver::OnStartChordTrack()
```

AST · строки 209–216

```
211 Записывает в CurrentTrack значение EMidiTrack::ChordTrack
212 Вызывает ensureAlwaysMsgf(SongMaps->ChordMapIsEmpty(), TEXT("Multiple chord tracks in MIDI file (%s)?"), *GetReader()->GetFilename())
213 Вызывает SongMaps->EmptyChordMap()
214 Вызывает SongMaps->ChordMap.SetTrack(TrackIndex)
215 Завершает вызов без значения
```

<a id="sym-661065"></a>

## FSongMapReceiver::OnStartBeatTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 218 · function

```
void FSongMapReceiver::OnStartBeatTrack()
```

AST · строки 218–224

```
220 Записывает в CurrentTrack значение EMidiTrack::BeatTrack
221 Вызывает ensureAlwaysMsgf(SongMaps->BeatMapIsEmpty(), TEXT("Multiple beat map tracks in MIDI file (%s)?"), *GetReader()->GetFilename())
222 Вызывает SongMaps->EmptyBeatMap()
223 Завершает вызов без значения
```

<a id="sym-661066"></a>

## FSongMapReceiver::FmtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.cpp, строка 226 · function

```
FString FSongMapReceiver::FmtTick(int32 Tick) const
```

Возвращает результат MidiTickFormat с аргументами Tick, &SongMaps->BarMap, Midi::EMusicTimeStringFormat::Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает MidiTickFormat(Tick, &SongMaps->BarMap, Midi::EMusicTimeStringFormat::Position)
```

<a id="sym-661067"></a>

## FSongMapReceiver::FSongMapReceiver

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 10 · prototype

```
FSongMapReceiver::FSongMapReceiver(FSongMaps * Maps)
```

[Разбор связанной реализации](symbols-0662.md#sym-661051)

<a id="sym-661068"></a>

## FSongMapReceiver::~FSongMapReceiver

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 11 · prototype

```
FSongMapReceiver::~FSongMapReceiver()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661069"></a>

## FSongMapReceiver::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 13 · prototype

```
bool FSongMapReceiver::Reset()
```

[Разбор связанной реализации](symbols-0662.md#sym-661052)

<a id="sym-661070"></a>

## FSongMapReceiver::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 14 · prototype

```
bool FSongMapReceiver::Finalize(int32 InLastFileTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661053)

<a id="sym-661071"></a>

## FSongMapReceiver::OnNewTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 17 · prototype

```
bool FSongMapReceiver::OnNewTrack(int32 NewTrackIndex)
```

[Разбор связанной реализации](symbols-0662.md#sym-661054)

Комментарий исходника

```
Track begin/end:
```

<a id="sym-661072"></a>

## FSongMapReceiver::OnEndOfTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 18 · prototype

```
bool FSongMapReceiver::OnEndOfTrack(int32 InLastTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661055)

<a id="sym-661073"></a>

## FSongMapReceiver::OnAllTracksRead

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 19 · function

```
bool FSongMapReceiver::OnAllTracksRead()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-661074"></a>

## FSongMapReceiver::OnMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 22 · prototype

```
bool FSongMapReceiver::OnMidiMessage(int32 Tick,uint8 Status,uint8 Data1,uint8 Data2)
```

[Разбор связанной реализации](symbols-0662.md#sym-661056)

Комментарий исходника

```
Standard 1- or 2-byte MIDI message:
```

<a id="sym-661075"></a>

## FSongMapReceiver::OnText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 23 · prototype

```
bool FSongMapReceiver::OnText(int32 Tick,const FString & Str,uint8 Type)
```

[Разбор связанной реализации](symbols-0662.md#sym-661057)

<a id="sym-661076"></a>

## FSongMapReceiver::OnTempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 24 · prototype

```
bool FSongMapReceiver::OnTempo(int32 Tick,int32 Tempo)
```

[Разбор связанной реализации](symbols-0662.md#sym-661058)

<a id="sym-661077"></a>

## FSongMapReceiver::OnTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 25 · prototype

```
bool FSongMapReceiver::OnTimeSignature(int32 Tick,int32 Numerator,int32 Denominator,bool FailOnError=true)
```

[Разбор связанной реализации](symbols-0662.md#sym-661059)

<a id="sym-661078"></a>

## FSongMapReceiver::GetLastTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 27 · function

```
int32 FSongMapReceiver::GetLastTick()
```

AST · строки 27–27

```
27 Возвращает LastTick
```

<a id="sym-661079"></a>

## FSongMapReceiver::ReadSectionTrackText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 30 · prototype

```
void FSongMapReceiver::ReadSectionTrackText(int32 Tick,const FString & Str)
```

[Разбор связанной реализации](symbols-0662.md#sym-661060)

<a id="sym-661080"></a>

## FSongMapReceiver::ReadChordTrackText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 31 · prototype

```
void FSongMapReceiver::ReadChordTrackText(int32 Tick,const FString & Str)
```

[Разбор связанной реализации](symbols-0662.md#sym-661061)

<a id="sym-661081"></a>

## FSongMapReceiver::OnTrackName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 32 · prototype

```
void FSongMapReceiver::OnTrackName(const FString & TrackName)
```

[Разбор связанной реализации](symbols-0662.md#sym-661062)

<a id="sym-661082"></a>

## FSongMapReceiver::OnStartSectionTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 33 · prototype

```
void FSongMapReceiver::OnStartSectionTrack()
```

[Разбор связанной реализации](symbols-0662.md#sym-661063)

<a id="sym-661083"></a>

## FSongMapReceiver::OnStartChordTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 34 · prototype

```
void FSongMapReceiver::OnStartChordTrack()
```

[Разбор связанной реализации](symbols-0662.md#sym-661064)

<a id="sym-661084"></a>

## FSongMapReceiver::OnStartBeatTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 35 · prototype

```
void FSongMapReceiver::OnStartBeatTrack()
```

[Разбор связанной реализации](symbols-0662.md#sym-661065)

<a id="sym-661085"></a>

## FSongMapReceiver::FmtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMapReceiver.h, строка 37 · prototype

```
FString FSongMapReceiver::FmtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661066)

<a id="sym-661086"></a>

## FSongMaps::FSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 10 · function

```
FSongMaps::FSongMaps()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-661087"></a>

## FSongMaps::FSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 14 · function

```
FSongMaps::FSongMaps(float Bpm,int32 TimeSigNumerator,int32 TimeSigDenominator)
```

AST · строки 14–18

```
16 Вызывает TempoMap.AddTempoInfoPoint(Harmonix::Midi::Constants::BPMToMidiTempo(Bpm), 0)
17 Вызывает BarMap.AddTimeSignatureAtBarIncludingCountIn(0, TimeSigNumerator == 0 ? 4 : TimeSigNumerator, TimeSigDenominator == 0 ? 4 : TimeSigDenominator)
```

<a id="sym-661088"></a>

## FSongMaps::FSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 20 · function

```
FSongMaps::FSongMaps(const ISongMapEvaluator & Other)
```

AST · строки 20–29

```
22 Записывает в TicksPerQuarterNote значение Other.GetTicksPerQuarterNote()
23 Записывает в TempoMap значение Other.GetTempoMap()
24 Записывает в BarMap значение Other.GetBarMap()
25 Записывает в BeatMap значение Other.GetBeatMap()
26 Записывает в SectionMap значение Other.GetSectionMap()
27 Записывает в ChordMap значение Other.GetChordMap()
28 Записывает в LengthData значение Other.GetSongLengthData()
```

<a id="sym-661089"></a>

## FSongMaps::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 31 · function

```
bool FSongMaps::operator ==(const FSongMaps & Other) const
```

AST · строки 31–51

```
33 Если (TrackNames.Num() != Other.TrackNames.Num())
35   Возвращает false
37 Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNames.Num(); ++TrackIndex)
39   Если (TrackNames[TrackIndex] != Other.TrackNames[TrackIndex])
41     Возвращает false
44 Возвращает TicksPerQuarterNote == Other.TicksPerQuarterNote && TempoMap == Other.TempoMap && BarMap == Other.BarMap && BeatMap == Other.BeatMap && SectionMap == Other.SectionMap && ChordMap == Other.ChordMap && LengthData == Other.LengthData
```

<a id="sym-661090"></a>

## FSongMaps::Init

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 53 · function

```
void FSongMaps::Init(int32 InTicksPerQuarterNote)
```

AST · строки 53–66

```
55 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
56 Вызывает TempoMap.SetTicksPerQuarterNote(InTicksPerQuarterNote)
57 Вызывает TempoMap.Empty()
58 Вызывает BarMap.SetTicksPerQuarterNote(InTicksPerQuarterNote)
59 Вызывает BarMap.Empty()
60 Вызывает BeatMap.SetTicksPerQuarterNote(InTicksPerQuarterNote)
61 Вызывает BeatMap.Empty()
62 Вызывает SectionMap.SetTicksPerQuarterNote(InTicksPerQuarterNote)
63 Вызывает SectionMap.Empty()
64 Вызывает ChordMap.SetTicksPerQuarterNote(InTicksPerQuarterNote)
65 Вызывает ChordMap.Empty()
```

<a id="sym-661091"></a>

## FSongMaps::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 68 · function

```
void FSongMaps::Copy(const ISongMapEvaluator & Other,int32 StartTick,int32 EndTick)
```

AST · строки 68–99

```
70 Вызывает EmptyAllMaps()
72 Записывает в TicksPerQuarterNote значение Other.GetTicksPerQuarterNote()
74 Вызывает TempoMap.Copy(Other.GetTempoMap(), StartTick, EndTick)
75 Вызывает BarMap.Copy(Other.GetBarMap(), StartTick, EndTick)
76 Вызывает BeatMap.Copy(Other.GetBeatMap(), StartTick, EndTick)
77 Вызывает SectionMap.Copy(Other.GetSectionMap(), StartTick, EndTick)
78 Вызывает ChordMap.Copy(Other.GetChordMap(), StartTick, EndTick)
80 Объявляет — int32 LastTick = EndTick == -1 ? Other.GetSongLengthData().LastTick : EndTick;
81 Вызывает TempoMap.Finalize(LastTick)
82 Вызывает BarMap.Finalize(LastTick)
83 Вызывает BeatMap.Finalize(LastTick)
84 Вызывает SectionMap.Finalize(LastTick)
85 Вызывает ChordMap.Finalize(LastTick)
87 Если (EndTick != std::numeric_limits<int32>::max())
89   Вызывает memset(&LengthData, 0, sizeof(LengthData))
90   Объявляет — EMidiClockSubdivisionQuantization Division = EMidiClockSubdivisionQuantization::None;
91   Записывает в LengthData.LastTick значение QuantizeTickToAnyNearestSubdivision(EndTick, EMidiFileQuantizeDirection::Nearest, Division) - 1
92   Записывает в LengthData.LengthTicks значение LengthData.LastTick + 1
93   Записывает в LengthData.LengthFractionalBars значение BarMap.TickToFractionalBarIncludingCountIn(LengthData.LengthTicks)
95 Иначе
97   Записывает в LengthData значение Other.GetSongLengthData()
```

<a id="sym-661092"></a>

## FSongMaps::LoadFromStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 101 · function

```
bool FSongMaps::LoadFromStdMidiFile(const FString & FilePath)
```

AST · строки 101–106

```
103 Объявляет — FSongMapReceiver MapReceiver(this);
104 Объявляет — FStdMidiFileReader Reader(FilePath, &MapReceiver);
105 Возвращает ReadWithReader(Reader)
```

<a id="sym-661093"></a>

## FSongMaps::LoadFromStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 108 · function

```
bool FSongMaps::LoadFromStdMidiFile(void * Buffer,int32 BufferSize,const FString & Filename)
```

AST · строки 108–113

```
110 Объявляет — FSongMapReceiver MapReceiver(this);
111 Объявляет — FStdMidiFileReader Reader(Buffer, BufferSize, Filename, &MapReceiver);
112 Возвращает ReadWithReader(Reader)
```

<a id="sym-661094"></a>

## FSongMaps::LoadFromStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 115 · function

```
bool FSongMaps::LoadFromStdMidiFile(TSharedPtr<FArchive> Archive,const FString & Filename)
```

AST · строки 115–120

```
117 Объявляет — FSongMapReceiver MapReceiver(this);
118 Объявляет — FStdMidiFileReader Reader(Archive, Filename, &MapReceiver);
119 Возвращает ReadWithReader(Reader)
```

<a id="sym-661095"></a>

## FSongMaps::FillInFrameBasedMusicMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 122 · function

```
void FSongMaps::FillInFrameBasedMusicMap(UFrameBasedMusicMap * Map) const
```

AST · строки 122–149

```
124 Вызывает Map->Clear()
126 Объявляет — auto TempoMapIterator = TempoMap.GetTempoPoints().begin();
127 Объявляет — auto BarMapIterator = BarMap.GetTimeSignaturePoints().begin();
129 Вызывает check(TempoMapIterator != TempoMap.GetTempoPoints().end())
130 Вызывает check(BarMapIterator != BarMap.GetTimeSignaturePoints().end())
132 Объявляет — int32 NextTempoPointTick = (*TempoMapIterator).StartTick;
133 Объявляет — int32 NextBarPointTick = (*BarMapIterator).StartTick;
135 Цикл с условием — while (NextTempoPointTick != std::numeric_limits<int32>::max() || NextBarPointTick != std::numeric_limits<int32>::max())
138   Если (NextBarPointTick <= NextTempoPointTick)
140     Вызывает Map->AddTimeSignature(NextBarPointTick, (*BarMapIterator).BarIndex, (*BarMapIterator).TimeSignature.Numerator, (*BarMapIterator).TimeSignature.Denominator)
141     Операция — ++BarMapIterator
142     Записывает в NextBarPointTick значение (BarMapIterator != BarMap.GetTimeSignaturePoints().end()) ? (*BarMapIterator).StartTick : std::numeric_limits<int32>::max()
143     Переходит к следующей итерации — continue;
145   Вызывает Map->AddTempo(NextTempoPointTick, TempoMap.TickToMs(NextTempoPointTick), (*TempoMapIterator).GetBPM())
146   Операция — ++TempoMapIterator
147   Записывает в NextTempoPointTick значение (TempoMapIterator != TempoMap.GetTempoPoints().end()) ? (*TempoMapIterator).StartTick : std::numeric_limits<int32>::max()
```

<a id="sym-661096"></a>

## FSongMaps::FinalizeRead

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 151 · function

```
bool FSongMaps::FinalizeRead(IMidiReader * Reader)
```

AST · строки 151–172

```
153 Объявляет — int32 LastTick = Reader->GetLastTick();
155 Если (Reader->IsFailed())
157   Вызывает EmptyAllMaps()
158   Возвращает false
161 Вызывает TempoMap.Finalize(LastTick)
162 Вызывает BarMap.Finalize(LastTick)
163 Вызывает BeatMap.Finalize(LastTick)
164 Вызывает SectionMap.Finalize(LastTick)
165 Вызывает ChordMap.Finalize(LastTick)
167 Вызывает memset(&LengthData, 0, sizeof(LengthData))
168 Записывает в LengthData.LastTick значение LastTick
169 Записывает в LengthData.LengthTicks значение LengthData.LastTick + 1
170 Записывает в LengthData.LengthFractionalBars значение BarMap.TickToFractionalBarIncludingCountIn(LengthData.LengthTicks)
171 Возвращает true
```

<a id="sym-661097"></a>

## FSongMaps::ReadWithReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 174 · function

```
bool FSongMaps::ReadWithReader(FStdMidiFileReader & Reader)
```

AST · строки 174–178

```
176 Вызывает Reader.ReadAllTracks()
177 Возвращает FinalizeRead(&Reader)
```

<a id="sym-661098"></a>

## FSongMaps::EmptyAllMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 180 · function

```
void FSongMaps::EmptyAllMaps()
```

AST · строки 180–191

```
182 Вызывает TempoMap.Empty()
183 Вызывает BarMap.Empty()
184 Вызывает BeatMap.Empty()
185 Вызывает SectionMap.Empty()
186 Вызывает ChordMap.Empty()
187 Вызывает TrackNames.Empty()
188 Записывает в LengthData.LastTick значение 0
189 Записывает в LengthData.LengthFractionalBars значение 0.0f
190 Записывает в LengthData.LengthTicks значение 0
```

<a id="sym-661099"></a>

## FSongMaps::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 193 · function

```
bool FSongMaps::IsEmpty() const
```

AST · строки 193–204

```
195 Возвращает TempoMap.IsEmpty() && BarMap.IsEmpty() && BeatMap.IsEmpty() && SectionMap.IsEmpty() && ChordMap.IsEmpty() && TrackNames.IsEmpty() && LengthData.LastTick == 0 && LengthData.LengthFractionalBars == 0 && LengthData.LengthTicks == 0
```

<a id="sym-661100"></a>

## FSongMaps::SetStartBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 206 · function

```
void FSongMaps::SetStartBar(int32 StartBar)
```

Передаёт управление BarMap.SetStartBar с аргументами StartBar. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает BarMap.SetStartBar(StartBar)
```

<a id="sym-661101"></a>

## FSongMaps::SetSongLengthTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 211 · function

```
void FSongMaps::SetSongLengthTicks(int32 NewLengthTicks)
```

AST · строки 211–221

```
213 Если (NewLengthTicks < 1)
215   Вызывает UE_LOGF(LogMIDI, Warning, "SetSongLengthTicks: Asked to set length less than 1. That is not possible. Setting to length 1!")
216   Записывает в NewLengthTicks значение 1
218 Записывает в LengthData.LengthTicks значение NewLengthTicks
219 Записывает в LengthData.LastTick значение NewLengthTicks - 1
220 Записывает в LengthData.LengthFractionalBars значение BarMap.TickToFractionalBarIncludingCountIn(LengthData.LengthTicks)
```

<a id="sym-661102"></a>

## FSongMaps::FinalizeBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 223 · function

```
void FSongMaps::FinalizeBarMap(int32 InLastTick)
```

Передаёт управление BarMap.Finalize с аргументами InLastTick. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает BarMap.Finalize(InLastTick)
```

<a id="sym-661103"></a>

## FSongMaps::AddTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 228 · function

```
bool FSongMaps::AddTempoInfoPoint(int32 MicrosecondsPerQuarterNote,int32 Tick,bool SortNow)
```

Возвращает результат TempoMap.AddTempoInfoPoint с аргументами MicrosecondsPerQuarterNote, Tick, SortNow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает TempoMap.AddTempoInfoPoint(MicrosecondsPerQuarterNote, Tick, SortNow)
```

<a id="sym-661104"></a>

## FSongMaps::AddTimeSignatureAtBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 233 · function

```
bool FSongMaps::AddTimeSignatureAtBarIncludingCountIn(int32 BarIndex,int32 InNumerator,int32 InDenominator,bool SortNow,bool FailOnError)
```

Возвращает результат BarMap.AddTimeSignatureAtBarIncludingCountIn с аргументами BarIndex, InNumerator, InDenominator, SortNow, FailOnError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает BarMap.AddTimeSignatureAtBarIncludingCountIn(BarIndex, InNumerator, InDenominator, SortNow, FailOnError)
```

<a id="sym-661105"></a>

## FSongMaps::GetMutableTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 238 · function

```
FTimeSignaturePoint * FSongMaps::GetMutableTimeSignaturePoint(int32 PointIndex)
```

AST · строки 238–245

```
240 Если (!BarMap.GetTimeSignaturePoints().IsValidIndex(PointIndex))
242   Возвращает nullptr
244 Возвращает &BarMap.GetTimeSignaturePoint(PointIndex)
```

<a id="sym-661106"></a>

## FSongMaps::StringLengthToMT

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 247 · function

```
void FSongMaps::StringLengthToMT(const FString & LengthString,int32 & OutBars,int32 & OutTicks)
```

AST · строки 247–310

```
249 Если (BarMap.IsEmpty())
251   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Bar Map.")
252   Завершает вызов без значения
261 Объявляет — const TCHAR* Walk = *LengthString;
262 Записывает в OutBars значение 0
263 Объявляет — int32 Beats = 0;
264 Записывает в OutTicks значение 0
267 Объявляет — int32 Count = 0;
268 Цикл с условием — while (*Walk != ':' && *Walk != 0 && Count < 3)
270   Записывает в OutBars значение (OutBars * 10) + ((int32)(*Walk) - (int32)'0')
271   Операция — Walk++
272   Операция — Count++
274 Если (*Walk == ':')
277   Записывает в Count значение 0
278   Операция — Walk++
279   Цикл с условием — while (*Walk != ':' && *Walk != 0 && Count < 3)
281     Записывает в Beats значение (Beats * 10) + ((int32)(*Walk) - (int32)'0')
282     Операция — Walk++
283     Операция — Count++
285   Если (*Walk == ':')
288     Записывает в Count значение 0
289     Операция — Walk++
290     Цикл с условием — while (*Walk != ':' && *Walk != 0 && Count < 3)
292       Записывает в OutTicks значение (OutTicks * 10) + ((int32)(*Walk) - (int32)'0')
293       Операция — Walk++
294       Операция — Count++
298 Объявляет — const FTimeSignaturePoint* TimeSignaturePoint = &BarMap.GetTimeSignaturePoint(0);
299 Если (!TimeSignaturePoint)
301   Вызывает UE_LOGF(LogMIDI, Log, "No Time Signature found in SongMaps.")
302   Завершает вызов без значения
304 Обновляет OutBars операцией += с (Beats == 0 && OutTicks == 0) ? 0 : 1
305 Объявляет — int32 TicksPerBeat = TicksPerQuarterNote / (TimeSignaturePoint->TimeSignature.Denominator / 4);
306 Объявляет — int32 TicksPerBar = TicksPerBeat * TimeSignaturePoint->TimeSignature.Numerator;
307 Записывает в OutTicks значение (TicksPerBar * OutBars) + (TicksPerBeat * Beats) + OutTicks
```

<a id="sym-661107"></a>

## FSongMaps::GetTrackName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 312 · function

```
FString FSongMaps::GetTrackName(int32 Index) const
```

AST · строки 312–318

```
314 Если (Index < 0 || Index >= TrackNames.Num())
315   Возвращает FString()
317 Возвращает TrackNames[Index]
```

<a id="sym-661108"></a>

## ISongMapEvaluator::GetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 320 · function

```
int32 ISongMapEvaluator::GetTicksPerQuarterNote() const
```

AST · строки 320–323

```
322 Возвращает GetTempoMap().GetTicksPerQuarterNote()
```

<a id="sym-661109"></a>

## ISongMapEvaluator::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 325 · function

```
float ISongMapEvaluator::TickToMs(float Tick) const
```

AST · строки 325–334

```
327 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
328 Если (TempoMap.IsEmpty())
330   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
331   Возвращает 0.0f
333 Возвращает TempoMap.TickToMs(Tick)
```

<a id="sym-661110"></a>

## ISongMapEvaluator::MsToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 336 · function

```
float ISongMapEvaluator::MsToTick(float Ms) const
```

AST · строки 336–345

```
338 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
339 Если (TempoMap.IsEmpty())
341   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
342   Возвращает 0
344 Возвращает TempoMap.MsToTick(Ms)
```

<a id="sym-661111"></a>

## ISongMapEvaluator::GetCountInSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 347 · function

```
float ISongMapEvaluator::GetCountInSeconds() const
```

AST · строки 347–353

```
349 Объявляет — const FBarMap& BarMap = GetBarMap();
350 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
351 Объявляет — float BarOneBeatOneTick = BarMap.MusicTimestampToTick({ 1, 1.0f });
352 Возвращает TempoMap.TickToMs(BarOneBeatOneTick) / 1000.f
```

<a id="sym-661112"></a>

## ISongMapEvaluator::GetSongLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 355 · function

```
float ISongMapEvaluator::GetSongLengthMs() const
```

AST · строки 355–358

```
357 Возвращает TickToMs(float(GetSongLengthData().LengthTicks))
```

<a id="sym-661113"></a>

## ISongMapEvaluator::GetSongLengthBeats

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 360 · function

```
int32 ISongMapEvaluator::GetSongLengthBeats() const
```

AST · строки 360–369

```
362 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
363 Если (!BeatMap.IsEmpty())
365   Возвращает BeatMap.GetNumMapPoints()
368 Возвращает FMath::Floor(GetFractionalBeatAtTick(GetSongLengthData().LastTick) - GetFractionalBeatAtTick(0))
```

<a id="sym-661114"></a>

## ISongMapEvaluator::GetSongLengthFractionalBars

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 371 · function

```
float ISongMapEvaluator::GetSongLengthFractionalBars() const
```

AST · строки 371–375

```
373 Объявляет — const FSongLengthData& LengthData = GetSongLengthData();
374 Возвращает LengthData.LengthFractionalBars
```

<a id="sym-661115"></a>

## ISongMapEvaluator::LengthIsAPerfectSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 377 · function

```
bool ISongMapEvaluator::LengthIsAPerfectSubdivision() const
```

AST · строки 377–391

```
379 Объявляет — const FBarMap& BarMap = GetBarMap();
380 Объявляет — const FSongLengthData& LengthData = GetSongLengthData();
381 Объявляет — const int32 TicksPerQuarterNote = BarMap.GetTicksPerQuarterNote();
382 Объявляет — int32 BarIndex = 0;
383 Объявляет — int32 BeatInBar = 0;
384 Объявляет — int32 TickIndexInBeat = 0;
385 Вызывает BarMap.TickToBarBeatTickIncludingCountIn(LengthData.LengthTicks, BarIndex, BeatInBar, TickIndexInBeat)
388 Объявляет — int32 TicksPer64thTriplet = TicksPerQuarterNote / 24;
389 Объявляет — int32 TicksPer64th = TicksPerQuarterNote / 16;
390 Возвращает (TickIndexInBeat % TicksPer64thTriplet) == 0 || (TickIndexInBeat % TicksPer64th) == 0
```

<a id="sym-661116"></a>

## ISongMapEvaluator::QuantizeTickToAnyNearestSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 393 · function

```
int32 ISongMapEvaluator::QuantizeTickToAnyNearestSubdivision(int32 InTick,EMidiFileQuantizeDirection Direction,EMidiClockSubdivisionQuantization & Division) const
```

AST · строки 393–484

```
395 Объявляет — const FBarMap& BarMap = GetBarMap();
396 Объявляет — const int32 TicksPerQuarterNote = BarMap.GetTicksPerQuarterNote();
397 Объявляет — int32 BarIndex = 0;
398 Объявляет — int32 BeatInBar = 0;
399 Объявляет — int32 TickIndexInBeat = 0;
400 Объявляет — int32 TicksPerBar = 0;
401 Объявляет — int32 TicksPerBeat = 0;
402 Вызывает BarMap.TickToBarBeatTickIncludingCountIn(InTick, BarIndex, BeatInBar, TickIndexInBeat, &TicksPerBar, &TicksPerBeat)
403 Объявляет — int32 BeatIndex = BeatInBar - 1;
405 Если (BeatIndex == 0 && TickIndexInBeat == 0)
407   Записывает в Division значение EMidiClockSubdivisionQuantization::Bar
408   Возвращает InTick
410 Если (TickIndexInBeat == 0)
412   Записывает в Division значение EMidiClockSubdivisionQuantization::Beat
413   Возвращает InTick
417 Объявляет — int32 ZeroPoint = 0;
418 Объявляет — FTimeSignature TimeSignature(4, 4);
419 Объявляет — int32 BarMapPointIndex = BarMap.GetPointIndexForTick(InTick);
420 Если (BarMapPointIndex >= 0)
422   Объявляет — const FTimeSignaturePoint& TimeSignaturePoint = BarMap.GetTimeSignaturePoint(BarMapPointIndex);
423   Записывает в TimeSignature значение TimeSignaturePoint.TimeSignature
424   Записывает в ZeroPoint значение TimeSignaturePoint.StartTick
428 Объявляет — int32 TickAtTimeSignature = InTick - ZeroPoint;
429 Объявляет — EMidiClockSubdivisionQuantization BestDivision = EMidiClockSubdivisionQuantization::None;
430 Объявляет — int32 BestDistanceFromDivision = std::numeric_limits<int32>::max();
432 Объявляет — auto TryDivision = [this, &TickAtTimeSignature, &BestDivision, &BestDistanceFromDivision, &TimeSignature, &Division, &Direction, &TicksPerQuarterNote](EMidiClockSubdivisionQuantization TryDivision) { int32 TicksPerDivision = Harmonix::Midi::Constants::SubdivisionToMidiTicks(TryDivision, TimeSignature, TicksPerQuarterNote); int32 DistanceFromDivision = TickAtTimeSignature % TicksPerDivision; switch (Direction) { case EMidiFileQuantizeDirection::Up: DistanceFromDivision -= TicksPerDivision; break; case EMidiFileQuantizeDirection::Down: // nothing to do here break; default: case EMidiFileQuantizeDirection::Nearest: if (DistanceFromDivision > (TicksPerDivision / 2)) DistanceFromDivision -= TicksPerDivision; break; } if (DistanceFromDivision == 0) { Division = TryDivision; return true; } else if (FMath::Abs(BestDistanceFromDivision) > FMath::Abs(DistanceFromDivision)) { BestDivision = TryDivision; BestDistanceFromDivision = DistanceFromDivision; } return false; };
463 Если (TryDivision(EMidiClockSubdivisionQuantization::Bar))
464   Возвращает InTick
465 Если (TryDivision(EMidiClockSubdivisionQuantization::Beat))
466   Возвращает InTick
467 Если (TryDivision(EMidiClockSubdivisionQuantization::QuarterNote))
468   Возвращает InTick
469 Если (TryDivision(EMidiClockSubdivisionQuantization::QuarterNoteTriplet))
470   Возвращает InTick
471 Если (TryDivision(EMidiClockSubdivisionQuantization::EighthNote))
472   Возвращает InTick
473 Если (TryDivision(EMidiClockSubdivisionQuantization::EighthNoteTriplet))
474   Возвращает InTick
475 Если (TryDivision(EMidiClockSubdivisionQuantization::SixteenthNote))
476   Возвращает InTick
477 Если (TryDivision(EMidiClockSubdivisionQuantization::SixteenthNoteTriplet))
478   Возвращает InTick
479 Если (TryDivision(EMidiClockSubdivisionQuantization::ThirtySecondNote))
480   Возвращает InTick
482 Записывает в Division значение BestDivision
483 Возвращает ZeroPoint + (TickAtTimeSignature - BestDistanceFromDivision)
```

<a id="sym-661117"></a>

## ISongMapEvaluator::QuantizeTickToAnyNearestSubdivision::__anon0c4efe710102

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 433 · function

```
ISongMapEvaluator::QuantizeTickToAnyNearestSubdivision::__anon0c4efe710102(EMidiClockSubdivisionQuantization TryDivision)
```

Лямбда AST · строки 433–461

```
432 Захват лямбды — [this, &TickAtTimeSignature, &BestDivision, &BestDistanceFromDivision, &TimeSignature, &Division, &Direction, &TicksPerQuarterNote]
434 Объявляет — int32 TicksPerDivision = Harmonix::Midi::Constants::SubdivisionToMidiTicks(TryDivision, TimeSignature, TicksPerQuarterNote);
435 Объявляет — int32 DistanceFromDivision = TickAtTimeSignature % TicksPerDivision;
436 Выбор ветви — switch (Direction)
438   Ветка EMidiFileQuantizeDirection::Up
439     Обновляет DistanceFromDivision операцией -= с TicksPerDivision
440     Выходит из ближайшего цикла или switch — break;
441   Ветка EMidiFileQuantizeDirection::Down
443     Выходит из ближайшего цикла или switch — break;
444   Ветка default
445   Ветка EMidiFileQuantizeDirection::Nearest
446     Если (DistanceFromDivision > (TicksPerDivision / 2))
447       Обновляет DistanceFromDivision операцией -= с TicksPerDivision
448     Выходит из ближайшего цикла или switch — break;
450 Если (DistanceFromDivision == 0)
452   Записывает в Division значение TryDivision
453   Возвращает true
455 Иначе
455   Если (FMath::Abs(BestDistanceFromDivision) > FMath::Abs(DistanceFromDivision))
457     Записывает в BestDivision значение TryDivision
458     Записывает в BestDistanceFromDivision значение DistanceFromDivision
460 Возвращает false
```

<a id="sym-661118"></a>

## ISongMapEvaluator::QuantizeTickToNearestSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 486 · function

```
int32 ISongMapEvaluator::QuantizeTickToNearestSubdivision(int32 InTick,EMidiFileQuantizeDirection Direction,EMidiClockSubdivisionQuantization Division) const
```

AST · строки 486–498

```
488 Объявляет — int32 LowerTick = 0;
489 Объявляет — int32 UpperTick = 0;
490 Вызывает GetTicksForNearestSubdivision(InTick, Division, LowerTick, UpperTick)
491 Если (Direction == EMidiFileQuantizeDirection::Down)
492   Возвращает LowerTick
493 Если (Direction == EMidiFileQuantizeDirection::Up)
494   Возвращает UpperTick
495 Если ((InTick - LowerTick) < (UpperTick - InTick))
496   Возвращает LowerTick
497 Возвращает UpperTick
```

<a id="sym-661119"></a>

## ISongMapEvaluator::GetTicksForNearestSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 500 · function

```
void ISongMapEvaluator::GetTicksForNearestSubdivision(int32 InTick,EMidiClockSubdivisionQuantization Division,int32 & LowerTick,int32 & UpperTick) const
```

AST · строки 500–557

```
502 Объявляет — const FBarMap& BarMap = GetBarMap();
503 Объявляет — const int32 TicksPerQuarterNote = BarMap.GetTicksPerQuarterNote();
505 Объявляет — int32 TicksInSubdivision = 0;
506 Объявляет — int32 TickError = 0;
507 Если (BarMap.IsEmpty())
509   Объявляет — FTimeSignature TimeSignature(4, 4);
510   Записывает в TicksInSubdivision значение Harmonix::Midi::Constants::SubdivisionToMidiTicks(Division, TimeSignature, TicksPerQuarterNote)
511   Записывает в TickError значение InTick % TicksInSubdivision
512   Записывает в LowerTick значение InTick - TickError
513   Записывает в UpperTick значение LowerTick + TicksInSubdivision
514   Завершает вызов без значения
517 Объявляет — int32 BarIndex = 0;
518 Объявляет — int32 BeatInBar = 0;
519 Объявляет — int32 TickIndexInBeat = 0;
520 Объявляет — int32 BeatsPerBar = 0;
521 Объявляет — int32 TicksPerBeat = 0;
522 Вызывает BarMap.TickToBarBeatTickIncludingCountIn(InTick, BarIndex, BeatInBar, TickIndexInBeat, &BeatsPerBar, &TicksPerBeat)
523 Объявляет — int32 TicksInBar = BeatsPerBar * TicksPerBeat;
525 Если (Division == EMidiClockSubdivisionQuantization::Bar)
527   Записывает в LowerTick значение BarMap.BarBeatTickIncludingCountInToTick(BarIndex, 1, 0)
528   Записывает в UpperTick значение LowerTick + TicksInBar
529   Завершает вызов без значения
532 Если (Division == EMidiClockSubdivisionQuantization::Beat)
534   Записывает в LowerTick значение BarMap.BarBeatTickIncludingCountInToTick(BarIndex, BeatInBar, 0)
535   Записывает в UpperTick значение LowerTick + TicksPerBeat
536   Завершает вызов без значения
540 Объявляет — int32 ZeroPoint = 0;
541 Объявляет — FTimeSignature TimeSignature(4, 4);
542 Объявляет — int32 BarMapPointIndex = BarMap.GetPointIndexForTick(InTick);
543 Если (BarMapPointIndex >= 0)
545   Объявляет — const FTimeSignaturePoint& TimeSignaturePoint = BarMap.GetTimeSignaturePoint(BarMapPointIndex);
546   Записывает в TimeSignature значение TimeSignaturePoint.TimeSignature
547   Записывает в ZeroPoint значение TimeSignaturePoint.StartTick
551 Объявляет — int32 TickAtTimeSignature = InTick - ZeroPoint;
552 Записывает в TicksInSubdivision значение SubdivisionToMidiTicks(Division, InTick)
553 Записывает в TickError значение TickAtTimeSignature % TicksInSubdivision
555 Записывает в LowerTick значение InTick - TickError
556 Записывает в UpperTick значение LowerTick + TicksInSubdivision
```

<a id="sym-661120"></a>

## ISongMapEvaluator::GetMusicalTimeAtSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 559 · function

```
FMusicalTime ISongMapEvaluator::GetMusicalTimeAtSeconds(double Seconds) const
```

AST · строки 559–577

```
561 Объявляет — float InMs = static_cast<float>(Seconds * 1000.0);
562 Объявляет — int32 Tick = FMath::FloorToInt32(MsToTick(InMs));
563 Объявляет — int32 OutBarIndex;
564 Объявляет — int32 OutBeatInBar;
565 Объявляет — int32 OutTickIndex;
566 Объявляет — int32 OutBeatsPerBar;
567 Объявляет — int32 OutTicksPerBeat;
568 Вызывает TickToBarBeatTickIncludingCountIn(Tick, OutBarIndex, OutBeatInBar, OutTickIndex, &OutBeatsPerBar, &OutTicksPerBeat)
569 Операция — OutBeatInBar--
571 Объявляет — FMusicalTime Result;
572 Записывает в Result.Bar значение OutBarIndex
573 Записывает в Result.TicksPerBeat значение OutTicksPerBeat * MusicalTime::TicksPerQuarterNote / GetTicksPerQuarterNote()
574 Записывает в Result.TicksPerBar значение Result.TicksPerBeat * OutBeatsPerBar
575 Записывает в Result.TickInBar значение OutBeatInBar * Result.TicksPerBeat + (OutTickIndex * MusicalTime::TicksPerQuarterNote / GetTicksPerQuarterNote())
576 Возвращает Result
```

<a id="sym-661121"></a>

## ISongMapEvaluator::GetMusicalTimeAtFractionalBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 579 · function

```
FMusicalTime ISongMapEvaluator::GetMusicalTimeAtFractionalBar(float Bars) const
```

AST · строки 579–596

```
581 Объявляет — int32 Tick = FMath::FloorToInt32(FractionalBarIncludingCountInToTick(Bars));
582 Объявляет — int32 OutBarIndex;
583 Объявляет — int32 OutBeatInBar;
584 Объявляет — int32 OutTickIndex;
585 Объявляет — int32 OutBeatsPerBar;
586 Объявляет — int32 OutTicksPerBeat;
587 Вызывает TickToBarBeatTickIncludingCountIn(Tick, OutBarIndex, OutBeatInBar, OutTickIndex, &OutBeatsPerBar, &OutTicksPerBeat)
588 Операция — OutBeatInBar--
590 Объявляет — FMusicalTime Result;
591 Записывает в Result.Bar значение OutBarIndex
592 Записывает в Result.TicksPerBeat значение OutTicksPerBeat * MusicalTime::TicksPerQuarterNote / GetTicksPerQuarterNote()
593 Записывает в Result.TicksPerBar значение Result.TicksPerBeat * OutBeatsPerBar
594 Записывает в Result.TickInBar значение OutBeatInBar * Result.TicksPerBeat + (OutTickIndex * MusicalTime::TicksPerQuarterNote / GetTicksPerQuarterNote())
595 Возвращает Result
```

<a id="sym-661122"></a>

## ISongMapEvaluator::GetSongLengthString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 598 · function

```
FString ISongMapEvaluator::GetSongLengthString() const
```

AST · строки 598–610

```
600 Объявляет — const FBarMap& BarMap = GetBarMap();
601 Объявляет — const FSongLengthData& LengthData = GetSongLengthData();
602 Объявляет — int32 BarIndex;
603 Объявляет — int32 BeatInBar;
604 Объявляет — int32 TickIndexInBeat;
605 Объявляет — int32 BeatsPerBar;
606 Объявляет — int32 TicksPerBeat;
607 Вызывает BarMap.TickToBarBeatTickIncludingCountIn(LengthData.LengthTicks, BarIndex, BeatInBar, TickIndexInBeat, &BeatsPerBar, &TicksPerBeat)
608 Объявляет — int32 BeatIndex = BeatInBar - 1;
609 Возвращает FString::Printf(TEXT("%d | %.3f"), BarIndex, (float)BeatIndex + (float)TickIndexInBeat / (float)TicksPerBeat )
```

<a id="sym-661123"></a>

## ISongMapEvaluator::GetTempoInfoForMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 614 · function

```
const FTempoInfoPoint * ISongMapEvaluator::GetTempoInfoForMs(float Ms) const
```

AST · строки 614–624

```
616 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
617 Если (TempoMap.IsEmpty())
619   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
620   Возвращает nullptr
622 Объявляет — int32 Tick = int32(MsToTick(Ms));
623 Возвращает TempoMap.GetTempoPointAtTick(Tick)
```

<a id="sym-661124"></a>

## ISongMapEvaluator::GetTempoInfoForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 626 · function

```
const FTempoInfoPoint * ISongMapEvaluator::GetTempoInfoForTick(int32 Tick) const
```

AST · строки 626–635

```
628 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
629 Если (TempoMap.IsEmpty())
631   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
632   Возвращает nullptr
634 Возвращает TempoMap.GetTempoPointAtTick(Tick)
```

<a id="sym-661125"></a>

## ISongMapEvaluator::GetTempoPointIndexForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 637 · function

```
int32 ISongMapEvaluator::GetTempoPointIndexForTick(int32 Tick) const
```

AST · строки 637–646

```
639 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
640 Если (TempoMap.IsEmpty())
642   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
643   Возвращает -1
645 Возвращает TempoMap.GetTempoPointIndexAtTick(Tick)
```

<a id="sym-661126"></a>

## ISongMapEvaluator::GetTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 648 · function

```
const FTempoInfoPoint * ISongMapEvaluator::GetTempoInfoPoint(int32 PointIndex) const
```

AST · строки 648–656

```
650 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
651 Если (!TempoMap.GetTempoPoints().IsValidIndex(PointIndex))
653   Возвращает nullptr
655 Возвращает &TempoMap.GetTempoPoints()[PointIndex]
```

<a id="sym-661127"></a>

## ISongMapEvaluator::GetNumTempoChanges

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 658 · function

```
int32 ISongMapEvaluator::GetNumTempoChanges() const
```

AST · строки 658–661

```
660 Возвращает GetTempoMap().GetNumTempoChangePoints()
```

<a id="sym-661128"></a>

## ISongMapEvaluator::GetTempoChangePointTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 663 · function

```
int32 ISongMapEvaluator::GetTempoChangePointTick(int32 PointIndex) const
```

AST · строки 663–671

```
665 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
666 Если (!TempoMap.GetTempoPoints().IsValidIndex(PointIndex))
668   Возвращает 0
670 Возвращает TempoMap.GetTempoChangePointTick(PointIndex)
```

<a id="sym-661129"></a>

## ISongMapEvaluator::GetTempoAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 673 · function

```
float ISongMapEvaluator::GetTempoAtMs(float Ms) const
```

AST · строки 673–683

```
675 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
676 Если (TempoMap.IsEmpty())
678   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
679   Возвращает 0.0f
681 Объявляет — int32 Tick = int32(MsToTick(Ms));
682 Возвращает TempoMap.GetTempoAtTick(Tick)
```

<a id="sym-661130"></a>

## ISongMapEvaluator::GetTempoAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 685 · function

```
float ISongMapEvaluator::GetTempoAtTick(int32 Tick) const
```

AST · строки 685–694

```
687 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
688 Если (TempoMap.IsEmpty())
690   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
691   Возвращает 0.0f
693 Возвращает TempoMap.GetTempoAtTick(Tick)
```

<a id="sym-661131"></a>

## ISongMapEvaluator::TempoMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 696 · function

```
bool ISongMapEvaluator::TempoMapIsEmpty() const
```

AST · строки 696–699

```
698 Возвращает GetTempoMap().GetNumTempoChangePoints() == 0
```

<a id="sym-661132"></a>

## ISongMapEvaluator::GetBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 703 · function

```
const FBeatMapPoint * ISongMapEvaluator::GetBeatAtMs(float Ms) const
```

AST · строки 703–713

```
705 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
706 Если (BeatMap.IsEmpty())
708   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Beat Map.")
709   Возвращает nullptr
711 Объявляет — int32 Tick = int32(MsToTick(Ms));
712 Возвращает BeatMap.GetPointInfoForTick(Tick)
```

<a id="sym-661133"></a>

## ISongMapEvaluator::GetMsAtBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 715 · function

```
float ISongMapEvaluator::GetMsAtBeat(float Beat) const
```

AST · строки 715–753

```
717 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
718 Объявляет — const FBarMap& BarMap = GetBarMap();
719 Объявляет — const int32 TicksPerQuarterNote = BarMap.GetTicksPerQuarterNote();
721 Если (!BeatMap.IsEmpty() && Beat < BeatMap.GetNumMapPoints())
723   Объявляет — float Tick = BeatMap.GetFractionalTickAtBeat(Beat);
724   Возвращает TickToMs(Tick)
727 Если (BarMap.IsEmpty())
729   Возвращает 0.0f
732 Объявляет — const FTimeSignaturePoint& Point1 = BarMap.GetTimeSignaturePoint(0);
733 Если (BarMap.GetNumTimeSignaturePoints() == 1)
735   Объявляет — float Tick = Beat * TicksPerQuarterNote / (Point1.TimeSignature.Denominator / 4);
736   Возвращает TickToMs(Tick)
739 Объявляет — const FTimeSignaturePoint* FromPoint = &Point1;
740 Цикл — for (int i = 1; i < BarMap.GetNumTimeSignaturePoints(); ++i)
742   Объявляет — const FTimeSignaturePoint& Point2 = BarMap.GetTimeSignaturePoint(i);
743   Если (Beat < Point2.BeatIndex)
745     Выходит из ближайшего цикла или switch — break;
747   Записывает в FromPoint значение &Point2
750 Объявляет — float BeatsAtTimeSignature = Beat - (float)FromPoint->BeatIndex;
751 Объявляет — float Bar = (float)FromPoint->BarIndex + (BeatsAtTimeSignature / (float)FromPoint->TimeSignature.Numerator);
752 Возвращает TickToMs(BarMap.FractionalBarIncludingCountInToTick(Bar))
```

<a id="sym-661134"></a>

## ISongMapEvaluator::GetBeatAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 755 · function

```
const FBeatMapPoint * ISongMapEvaluator::GetBeatAtTick(int32 Tick) const
```

AST · строки 755–764

```
757 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
758 Если (BeatMap.IsEmpty())
760   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Beat Map.")
761   Возвращает nullptr
763 Возвращает BeatMap.GetPointInfoForTick(Tick)
```

<a id="sym-661135"></a>

## ISongMapEvaluator::GetMsPerBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 766 · function

```
float ISongMapEvaluator::GetMsPerBeatAtMs(float Ms) const
```

AST · строки 766–770

```
768 Объявляет — int32 Tick = int32(MsToTick(Ms));
769 Возвращает GetMsPerBeatAtTick(Tick)
```

<a id="sym-661136"></a>

## ISongMapEvaluator::GetMsPerBeatAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 772 · function

```
float ISongMapEvaluator::GetMsPerBeatAtTick(int32 Tick) const
```

AST · строки 772–786

```
774 Объявляет — const FBeatMapPoint* BeatInfo = GetBeatAtTick(Tick);
775 Если (!BeatInfo)
780   Объявляет — float QuarterNotesPerMinute = GetTempoAtTick(Tick);
781   Объявляет — const FTimeSignature* TimeSignature = GetTimeSignatureAtTick(Tick);
782   Объявляет — float BeatsPerMinute = QuarterNotesPerMinute / ((float)TimeSignature->Denominator / 4.0f /* quarter note / 4 == 1 */);
783   Возвращает 60000.0f / BeatsPerMinute
785 Возвращает TickToMs(float(BeatInfo->StartTick + BeatInfo->LengthTicks)) - TickToMs(float(BeatInfo->StartTick))
```

<a id="sym-661137"></a>

## ISongMapEvaluator::GetFractionalBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 788 · function

```
float ISongMapEvaluator::GetFractionalBeatAtMs(float Ms) const
```

AST · строки 788–792

```
790 Объявляет — float Tick = MsToTick(Ms);
791 Возвращает GetFractionalBeatAtTick(Tick)
```

<a id="sym-661138"></a>

## ISongMapEvaluator::GetFractionalBeatAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 794 · function

```
float ISongMapEvaluator::GetFractionalBeatAtTick(float Tick) const
```

AST · строки 794–825

```
796 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
797 Объявляет — const FBarMap& BarMap = GetBarMap();
798 Если (BeatMap.IsEmpty() && BarMap.IsEmpty())
800   Возвращает 1.0f
803 Если (BeatMap.IsEmpty())
805   Если (BarMap.GetStartBar() == 1)
807     Возвращает BarMap.TickToFractionalBeatIncludingCountIn(Tick) + 1.0f
809   Иначе
811     Возвращает BarMap.TickToFractionalBeatIncludingCountIn(Tick) - BarMap.TickToFractionalBeatIncludingCountIn(BarMap.GetTickOfBarOne()) + 1.0f
815 Объявляет — int32 BeatIndex = GetBeatIndexAtTick(int32(Tick));
816 Если (BeatIndex < 0 )
818   Возвращает 1.0f
820 Объявляет — const FBeatMapPoint* BeatInfo = &BeatMap.GetBeatPointInfo(BeatIndex);
821 Вызывает check(BeatInfo)
822 Объявляет — float TickInBeat = Tick - BeatInfo->StartTick;
823 Объявляет — float FractionalPart = TickInBeat / BeatInfo->LengthTicks;
824 Возвращает BeatIndex + FractionalPart + 1.0f
```

<a id="sym-661139"></a>

## ISongMapEvaluator::GetBeatIndexAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 827 · function

```
int32 ISongMapEvaluator::GetBeatIndexAtMs(float Ms) const
```

AST · строки 827–831

```
829 Объявляет — int32 Tick = int32(MsToTick(Ms));
830 Возвращает GetBeatIndexAtTick(Tick)
```

<a id="sym-661140"></a>

## ISongMapEvaluator::GetBeatIndexAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 833 · function

```
int32 ISongMapEvaluator::GetBeatIndexAtTick(int32 Tick) const
```

AST · строки 833–847

```
835 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
836 Если (!BeatMap.IsEmpty())
838   Возвращает BeatMap.GetPointIndexForTick(Tick)
841 Объявляет — const FBarMap& BarMap = GetBarMap();
842 Если (!BarMap.IsEmpty())
844   Возвращает FMath::Floor(BarMap.TickToFractionalBeatIncludingCountIn(Tick))
846 Возвращает INDEX_NONE
```

<a id="sym-661141"></a>

## ISongMapEvaluator::GetBeatTypeAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 849 · function

```
EMusicalBeatType ISongMapEvaluator::GetBeatTypeAtMs(float Ms) const
```

AST · строки 849–853

```
851 Объявляет — int32 Tick = int32(MsToTick(Ms));
852 Возвращает GetBeatTypeAtTick(Tick)
```

<a id="sym-661142"></a>

## ISongMapEvaluator::GetBeatTypeAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 855 · function

```
EMusicalBeatType ISongMapEvaluator::GetBeatTypeAtTick(int32 Tick) const
```

AST · строки 855–864

```
857 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
858 Если (BeatMap.IsEmpty())
860   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Beat Map.")
861   Возвращает EMusicalBeatType::Normal
863 Возвращает BeatMap.GetBeatTypeAtTick(Tick)
```

<a id="sym-661143"></a>

## ISongMapEvaluator::GetBeatPointInfoAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 866 · function

```
const FBeatMapPoint * ISongMapEvaluator::GetBeatPointInfoAtTick(int32 Tick,int32 * PointIndex) const
```

AST · строки 866–875

```
868 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
869 Если (PointIndex)
871   Записывает в *PointIndex значение BeatMap.GetPointIndexForTick(Tick)
872   Возвращает *PointIndex >= 0 ? &BeatMap.GetBeatPointInfo(*PointIndex) : nullptr
874 Возвращает BeatMap.GetPointInfoForTick(Tick)
```

<a id="sym-661144"></a>

## ISongMapEvaluator::GetBeatInPulseBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 877 · function

```
float ISongMapEvaluator::GetBeatInPulseBarAtMs(float Ms) const
```

AST · строки 877–881

```
879 Объявляет — float Tick = MsToTick(Ms);
880 Возвращает GetBeatInPulseBarAtTick(Tick)
```

<a id="sym-661145"></a>

## ISongMapEvaluator::GetBeatInPulseBarAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 883 · function

```
float ISongMapEvaluator::GetBeatInPulseBarAtTick(float Tick) const
```

AST · строки 883–892

```
885 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
886 Если (BeatMap.IsEmpty())
888   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Beat Map.")
889   Возвращает 0.0f
891 Возвращает BeatMap.GetBeatInPulseBarAtTick(Tick)
```

<a id="sym-661146"></a>

## ISongMapEvaluator::GetNumBeatsInPulseBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 894 · function

```
int32 ISongMapEvaluator::GetNumBeatsInPulseBarAtMs(float Ms) const
```

AST · строки 894–898

```
896 Объявляет — int32 Tick = int32(MsToTick(Ms));
897 Возвращает GetNumBeatsInPulseBarAtTick(Tick)
```

<a id="sym-661147"></a>

## ISongMapEvaluator::GetNumBeatsInPulseBarAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 900 · function

```
int32 ISongMapEvaluator::GetNumBeatsInPulseBarAtTick(int32 Tick) const
```

AST · строки 900–909

```
902 Объявляет — const FBeatMap& BeatMap = GetBeatMap();
903 Если (BeatMap.IsEmpty())
905   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Beat Map.")
906   Возвращает 0
908 Возвращает BeatMap.GetNumBeatsInPulseBarAt(Tick)
```

<a id="sym-661148"></a>

## ISongMapEvaluator::BeatMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 911 · function

```
bool ISongMapEvaluator::BeatMapIsEmpty() const
```

AST · строки 911–914

```
913 Возвращает GetBeatMap().GetNumMapPoints() == 0
```

<a id="sym-661149"></a>

## ISongMapEvaluator::GetStartBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 919 · function

```
int32 ISongMapEvaluator::GetStartBar() const
```

AST · строки 919–923

```
921 Объявляет — const FBarMap& BarMap = GetBarMap();
922 Возвращает BarMap.GetStartBar()
```

<a id="sym-661150"></a>

## ISongMapEvaluator::GetNumTimeSignatureChanges

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 925 · function

```
int32 ISongMapEvaluator::GetNumTimeSignatureChanges() const
```

AST · строки 925–928

```
927 Возвращает GetBarMap().GetNumTimeSignaturePoints()
```

<a id="sym-661151"></a>

## ISongMapEvaluator::GetTimeSignatureAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 930 · function

```
const FTimeSignature * ISongMapEvaluator::GetTimeSignatureAtMs(float Ms) const
```

AST · строки 930–934

```
932 Объявляет — int32 Tick = int32(MsToTick(Ms));
933 Возвращает GetTimeSignatureAtTick(Tick)
```

<a id="sym-661152"></a>

## ISongMapEvaluator::GetTimeSignatureAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 936 · function

```
const FTimeSignature * ISongMapEvaluator::GetTimeSignatureAtTick(int32 Tick) const
```

AST · строки 936–945

```
938 Объявляет — const FBarMap& BarMap = GetBarMap();
939 Если (BarMap.IsEmpty())
941   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Bar Map.")
942   Возвращает nullptr
944 Возвращает &BarMap.GetTimeSignatureAtTick(Tick)
```

<a id="sym-661153"></a>

## ISongMapEvaluator::GetTimeSignaturePointIndexForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 947 · function

```
int32 ISongMapEvaluator::GetTimeSignaturePointIndexForTick(int32 Tick) const
```

AST · строки 947–956

```
949 Объявляет — const FBarMap& BarMap = GetBarMap();
950 Если (BarMap.IsEmpty())
952   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Bar Map.")
953   Возвращает -1
955 Возвращает BarMap.GetPointIndexForTick(Tick)
```

<a id="sym-661154"></a>

## ISongMapEvaluator::GetTimeSignatureAtBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 958 · function

```
const FTimeSignature * ISongMapEvaluator::GetTimeSignatureAtBar(int32 Bar) const
```

AST · строки 958–972

```
960 Объявляет — const FBarMap& BarMap = GetBarMap();
961 Если (Bar < 1)
963   Вызывает UE_LOGF(LogMIDI, Warning, "Bar < 1 (%d) specified as a musical position! Bars are '1' based in musical positions. Using bar 1!", Bar)
966 Если (BarMap.IsEmpty())
968   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Bar Map.")
969   Возвращает nullptr
971 Возвращает &BarMap.GetTimeSignatureAtBar(Bar)
```

<a id="sym-661155"></a>

## ISongMapEvaluator::GetTimeSignaturePointAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 974 · function

```
const FTimeSignaturePoint * ISongMapEvaluator::GetTimeSignaturePointAtTick(int32 Tick) const
```

AST · строки 974–977

```
976 Возвращает GetBarMap().GetTimeSignaturePointForTick(Tick)
```

<a id="sym-661156"></a>

## ISongMapEvaluator::GetTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 979 · function

```
const FTimeSignaturePoint * ISongMapEvaluator::GetTimeSignaturePoint(int32 PointIndex) const
```

AST · строки 979–982

```
981 Возвращает &GetBarMap().GetTimeSignaturePoint(PointIndex)
```

<a id="sym-661157"></a>

## ISongMapEvaluator::GetTimeSignatureChangePointTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 984 · function

```
int32 ISongMapEvaluator::GetTimeSignatureChangePointTick(int32 PointIndex)
```

AST · строки 984–992

```
986 Объявляет — const FBarMap& BarMap = GetBarMap();
987 Если (!BarMap.GetTimeSignaturePoints().IsValidIndex(PointIndex))
989   Возвращает 0
991 Возвращает BarMap.GetTimeSignatureChangePointTick(PointIndex)
```

<a id="sym-661158"></a>

## ISongMapEvaluator::GetBarIncludingCountInAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 994 · function

```
float ISongMapEvaluator::GetBarIncludingCountInAtMs(float Ms) const
```

AST · строки 994–998

```
996 Объявляет — float Tick = MsToTick(Ms);
997 Возвращает GetBarIncludingCountInAtTick(Tick)
```

<a id="sym-661159"></a>

## ISongMapEvaluator::GetBarIncludingCountInAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1000 · function

```
float ISongMapEvaluator::GetBarIncludingCountInAtTick(float Tick) const
```

AST · строки 1000–1003

```
1002 Возвращает GetBarMap().TickToFractionalBarIncludingCountIn(Tick)
```

<a id="sym-661160"></a>

## ISongMapEvaluator::GetMsAtFractionalBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1005 · function

```
float ISongMapEvaluator::GetMsAtFractionalBarIncludingCountIn(float BarIncludingCountIn) const
```

AST · строки 1005–1009

```
1007 Объявляет — const float Tick = GetBarMap().FractionalBarIncludingCountInToTick(BarIncludingCountIn);
1008 Возвращает TickToMs(Tick)
```

<a id="sym-661161"></a>

## ISongMapEvaluator::GetMsPerBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1011 · function

```
float ISongMapEvaluator::GetMsPerBarAtMs(float Ms) const
```

AST · строки 1011–1015

```
1013 Объявляет — float Tick = MsToTick(Ms);
1014 Возвращает GetMsPerBarAtTick(Tick)
```

<a id="sym-661162"></a>

## ISongMapEvaluator::GetMsPerBarAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1017 · function

```
float ISongMapEvaluator::GetMsPerBarAtTick(float Tick) const
```

AST · строки 1017–1044

```
1019 Объявляет — const FTempoMap& TempoMap = GetTempoMap();
1020 Объявляет — const FBarMap& BarMap = GetBarMap();
1021 Если (TempoMap.IsEmpty())
1023   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Tempo Map.")
1024   Возвращает 0.0f
1026 Если (BarMap.IsEmpty())
1028   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Bar Map.")
1029   Возвращает 0.0f
1031 Объявляет — float Bpm = TempoMap.GetTempoAtTick(int32(Tick));
1032 Объявляет — const FTimeSignature* TimeSignature = GetTimeSignatureAtTick(int32(Tick));
1033 Объявляет — float QuarterNotesInBar;
1034 Если (TimeSignature)
1036   Записывает в QuarterNotesInBar значение (float)TimeSignature->Numerator / ((float)TimeSignature->Denominator / 4.0f)
1038 Иначе
1040   Записывает в QuarterNotesInBar значение 4.0f
1042 Объявляет — float MsPerQuarterNote = 1000.0f / (Bpm / 60.0f);
1043 Возвращает QuarterNotesInBar * MsPerQuarterNote
```

<a id="sym-661163"></a>

## ISongMapEvaluator::BarMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1046 · function

```
bool ISongMapEvaluator::BarMapIsEmpty() const
```

AST · строки 1046–1049

```
1048 Возвращает GetBarMap().GetNumTimeSignaturePoints() == 0
```

<a id="sym-661164"></a>

## ISongMapEvaluator::TickToMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1051 · function

```
FMusicTimestamp ISongMapEvaluator::TickToMusicTimestamp(float Tick,int32 * OutBeatsPerBar) const
```

AST · строки 1051–1054

```
1053 Возвращает GetBarMap().TickToMusicTimestamp(Tick, OutBeatsPerBar)
```

<a id="sym-661165"></a>

## ISongMapEvaluator::BarIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1056 · function

```
int32 ISongMapEvaluator::BarIncludingCountInToTick(int32 BarIndex,int32 * OutBeatsPerBar,int32 * OutTicksPerBeat) const
```

AST · строки 1056–1059

```
1058 Возвращает GetBarMap().BarIncludingCountInToTick(BarIndex, OutBeatsPerBar, OutTicksPerBeat)
```

<a id="sym-661166"></a>

## ISongMapEvaluator::BarBeatTickIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1061 · function

```
int32 ISongMapEvaluator::BarBeatTickIncludingCountInToTick(int32 BarIndex,int32 BeatInBar,int32 TickInBeat) const
```

AST · строки 1061–1064

```
1063 Возвращает GetBarMap().BarBeatTickIncludingCountInToTick(BarIndex, BeatInBar, TickInBeat)
```

<a id="sym-661167"></a>

## ISongMapEvaluator::FractionalBarIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1066 · function

```
float ISongMapEvaluator::FractionalBarIncludingCountInToTick(float FractionalBarIndex) const
```

AST · строки 1066–1069

```
1068 Возвращает GetBarMap().FractionalBarIncludingCountInToTick(FractionalBarIndex)
```

<a id="sym-661168"></a>

## ISongMapEvaluator::FractionalBeatIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1071 · function

```
float ISongMapEvaluator::FractionalBeatIncludingCountInToTick(float FractionalBeatIndex) const
```

AST · строки 1071–1074

```
1073 Возвращает GetBarMap().FractionalBeatIncludingCountInToTick(FractionalBeatIndex)
```

<a id="sym-661169"></a>

## ISongMapEvaluator::TickToBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1076 · function

```
int32 ISongMapEvaluator::TickToBarIncludingCountIn(int32 Tick) const
```

AST · строки 1076–1079

```
1078 Возвращает GetBarMap().TickToBarIncludingCountIn(Tick)
```

<a id="sym-661170"></a>

## ISongMapEvaluator::TickToFractionalBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1081 · function

```
float ISongMapEvaluator::TickToFractionalBarIncludingCountIn(float Tick) const
```

AST · строки 1081–1084

```
1083 Возвращает GetBarMap().TickToFractionalBarIncludingCountIn(Tick)
```

<a id="sym-661171"></a>

## ISongMapEvaluator::TickToBarBeatTickIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1086 · function

```
void ISongMapEvaluator::TickToBarBeatTickIncludingCountIn(int32 RawTick,int32 & OutBarIndex,int32 & OutBeatInBar,int32 & OutTickIndexInBeat,int32 * OutBeatsPerBar,int32 * OutTicksPerBeat) const
```

AST · строки 1086–1089

```
1088 Вызывает GetBarMap().TickToBarBeatTickIncludingCountIn(RawTick, OutBarIndex, OutBeatInBar, OutTickIndexInBeat, OutBeatsPerBar, OutTicksPerBeat)
```

<a id="sym-661172"></a>

## FSongMaps::SetLengthTotalBars

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1091 · function

```
void FSongMaps::SetLengthTotalBars(int32 Bars)
```

AST · строки 1091–1098

```
1093 Вызывает check(Bars >= 0)
1094 Вызывает memset(&LengthData, 0, sizeof(LengthData))
1095 Записывает в LengthData.LengthTicks значение BarMap.BarIncludingCountInToTick(Bars)
1096 Записывает в LengthData.LastTick значение LengthData.LengthTicks - 1
1097 Записывает в LengthData.LengthFractionalBars значение Bars
```

<a id="sym-661173"></a>

## FSongMaps::AddTempoChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1100 · function

```
void FSongMaps::AddTempoChange(int32 Tick,float TempoBPM)
```

AST · строки 1100–1104

```
1102 Объявляет — int32 MidiTempo = Harmonix::Midi::Constants::BPMToMidiTempo(TempoBPM);
1103 Вызывает AddTempoInfoPoint(MidiTempo, Tick)
```

<a id="sym-661174"></a>

## FSongMaps::AddTimeSigChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1106 · function

```
void FSongMaps::AddTimeSigChange(int32 Tick,int32 InTimeSigNum,int32 InTimeSigDenom)
```

AST · строки 1106–1115

```
1110 Объявляет — int32 AbsoluteBar = FMath::CeilToInt32(GetBarIncludingCountInAtTick(Tick));
1111 Записывает в Tick значение BarBeatTickIncludingCountInToTick(AbsoluteBar, 1, 0)
1112 Объявляет — int32 TimeSigNum = FMath::Clamp(InTimeSigNum, 1, 64);
1113 Объявляет — int32 TimeSigDenom = FMath::Clamp(InTimeSigDenom, 1, 64);
1114 Вызывает AddTimeSignatureAtBarIncludingCountIn(AbsoluteBar, TimeSigNum, TimeSigDenom)
```

<a id="sym-661175"></a>

## ISongMapEvaluator::CalculateMidiTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1117 · function

```
int32 ISongMapEvaluator::CalculateMidiTick(const FMusicTimestamp & Timestamp,const EMidiClockSubdivisionQuantization Quantize) const
```

AST · строки 1117–1121

```
1119 Объявляет — const FBarMap& BarMap = GetBarMap();
1120 Возвращает BarMap.CalculateMidiTick(Timestamp, Quantize)
```

<a id="sym-661176"></a>

## ISongMapEvaluator::SubdivisionToMidiTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1123 · function

```
int32 ISongMapEvaluator::SubdivisionToMidiTicks(const EMidiClockSubdivisionQuantization Division,const int32 AtTick) const
```

AST · строки 1123–1127

```
1125 Объявляет — const FBarMap& BarMap = GetBarMap();
1126 Возвращает BarMap.SubdivisionToMidiTicks(Division, AtTick)
```

<a id="sym-661177"></a>

## ISongMapEvaluator::MusicTimestampToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1129 · function

```
float ISongMapEvaluator::MusicTimestampToTick(const FMusicTimestamp & Timestamp) const
```

AST · строки 1129–1133

```
1131 Объявляет — const FBarMap& BarMap = GetBarMap();
1132 Возвращает BarMap.MusicTimestampToTick(Timestamp)
```

<a id="sym-661178"></a>

## ISongMapEvaluator::MusicTimestampBarToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1135 · function

```
int32 ISongMapEvaluator::MusicTimestampBarToTick(int32 BarNumber,int32 * OutBeatsPerBar,int32 * OutTicksPerBeat) const
```

AST · строки 1135–1139

```
1137 Объявляет — const FBarMap& BarMap = GetBarMap();
1138 Возвращает BarMap.MusicTimestampBarToTick(BarNumber, OutBeatsPerBar, OutTicksPerBeat)
```

<a id="sym-661179"></a>

## ISongMapEvaluator::GetSections

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1144 · function

```
const TArray<FSongSection> & ISongMapEvaluator::GetSections() const
```

Границы Ctags · строки 1144–1148

```
1146 Объявляет — const FSectionMap& SectionMap = GetSectionMap();
1147 Возвращает SectionMap.GetSections()
```

<a id="sym-661180"></a>

## ISongMapEvaluator::GetNumSections

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1150 · function

```
int32 ISongMapEvaluator::GetNumSections() const
```

AST · строки 1150–1154

```
1152 Объявляет — const FSectionMap& SectionMap = GetSectionMap();
1153 Возвращает SectionMap.GetNumSections()
```

<a id="sym-661181"></a>

## ISongMapEvaluator::GetSectionAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1156 · function

```
const FSongSection * ISongMapEvaluator::GetSectionAtMs(float Ms) const
```

AST · строки 1156–1160

```
1158 Объявляет — int32 Tick = int32(MsToTick(Ms));
1159 Возвращает GetSectionAtTick(Tick)
```

<a id="sym-661182"></a>

## ISongMapEvaluator::GetSectionAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1162 · function

```
const FSongSection * ISongMapEvaluator::GetSectionAtTick(int32 Tick) const
```

AST · строки 1162–1170

```
1164 Объявляет — const FSectionMap& SectionMap = GetSectionMap();
1165 Если (SectionMap.IsEmpty())
1167   Возвращает nullptr
1169 Возвращает SectionMap.TickToSection(Tick)
```

<a id="sym-661183"></a>

## ISongMapEvaluator::GetSectionIndexAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1172 · function

```
int32 ISongMapEvaluator::GetSectionIndexAtTick(int32 Tick) const
```

AST · строки 1172–1180

```
1174 Объявляет — const FSectionMap& SectionMap = GetSectionMap();
1175 Если (SectionMap.IsEmpty())
1177   Возвращает -1
1179 Возвращает SectionMap.TickToSectionIndex(Tick)
```

<a id="sym-661184"></a>

## ISongMapEvaluator::GetSectionWithName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1183 · function

```
const FSongSection * ISongMapEvaluator::GetSectionWithName(const FString & Name) const
```

AST · строки 1183–1192

```
1185 Объявляет — const FSectionMap& SectionMap = GetSectionMap();
1186 Если (SectionMap.IsEmpty())
1188   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Section Map.")
1189   Возвращает nullptr
1191 Возвращает SectionMap.FindSectionInfo(Name)
```

<a id="sym-661185"></a>

## ISongMapEvaluator::GetSectionNameAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1194 · function

```
FString ISongMapEvaluator::GetSectionNameAtMs(float Ms) const
```

AST · строки 1194–1198

```
1196 Объявляет — int32 Tick = int32(MsToTick(Ms));
1197 Возвращает GetSectionNameAtTick(Tick)
```

<a id="sym-661186"></a>

## ISongMapEvaluator::GetSectionNameAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1200 · function

```
FString ISongMapEvaluator::GetSectionNameAtTick(int32 Tick) const
```

AST · строки 1200–1209

```
1202 Объявляет — const FSectionMap& SectionMap = GetSectionMap();
1203 Если (SectionMap.IsEmpty())
1205   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Section Map.")
1206   Возвращает FString()
1208 Возвращает SectionMap.GetSectionNameAtTick(Tick)
```

<a id="sym-661187"></a>

## ISongMapEvaluator::GetSectionLengthMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1211 · function

```
float ISongMapEvaluator::GetSectionLengthMsAtMs(float Ms) const
```

AST · строки 1211–1215

```
1213 Объявляет — int32 Tick = int32(MsToTick(Ms));
1214 Возвращает GetSectionLengthMsAtTick(Tick)
```

<a id="sym-661188"></a>

## ISongMapEvaluator::GetSectionStartMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1217 · function

```
float ISongMapEvaluator::GetSectionStartMsAtMs(float Ms) const
```

AST · строки 1217–1227

```
1219 Объявляет — const int32 Tick = int32(MsToTick(Ms));
1220 Объявляет — const FSongSection* SectionAtTick = GetSectionAtTick(Tick);
1221 Если (!SectionAtTick)
1223   Возвращает 0.0f
1226 Возвращает TickToMs(float(SectionAtTick->StartTick))
```

<a id="sym-661189"></a>

## ISongMapEvaluator::GetSectionEndMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1229 · function

```
float ISongMapEvaluator::GetSectionEndMsAtMs(float Ms) const
```

AST · строки 1229–1239

```
1231 Объявляет — const int32 Tick = int32(MsToTick(Ms));
1232 Объявляет — const FSongSection* SectionAtTick = GetSectionAtTick(Tick);
1233 Если (!SectionAtTick)
1235   Возвращает 0.0f
1238 Возвращает TickToMs(float(SectionAtTick->EndTick()))
```

<a id="sym-661190"></a>

## ISongMapEvaluator::GetSectionLengthMsAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1241 · function

```
float ISongMapEvaluator::GetSectionLengthMsAtTick(int32 Tick) const
```

AST · строки 1241–1252

```
1243 Объявляет — const FSongSection* SectionAtTick = GetSectionAtTick(Tick);
1244 Если (!SectionAtTick)
1246   Возвращает 0.0f
1249 Объявляет — float StartMs = TickToMs(float(SectionAtTick->StartTick));
1250 Объявляет — float EndMs = TickToMs(float(SectionAtTick->EndTick()));
1251 Возвращает EndMs - StartMs
```

<a id="sym-661191"></a>

## ISongMapEvaluator::SectionMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1254 · function

```
bool ISongMapEvaluator::SectionMapIsEmpty() const
```

AST · строки 1254–1257

```
1256 Возвращает GetSectionMap().GetNumSections() == 0
```

<a id="sym-661192"></a>

## ISongMapEvaluator::GetChordAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1263 · function

```
const FChordMapPoint * ISongMapEvaluator::GetChordAtMs(float Ms) const
```

AST · строки 1263–1267

```
1265 Объявляет — int32 Tick = int32(MsToTick(Ms));
1266 Возвращает GetChordAtTick(Tick)
```

<a id="sym-661193"></a>

## ISongMapEvaluator::GetChordAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1269 · function

```
const FChordMapPoint * ISongMapEvaluator::GetChordAtTick(int32 Tick) const
```

AST · строки 1269–1278

```
1271 Объявляет — const FChordProgressionMap& ChordMap = GetChordMap();
1272 Если (ChordMap.IsEmpty())
1274   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Chord Map.")
1275   Возвращает nullptr
1277 Возвращает ChordMap.GetPointInfoForTick(Tick)
```

<a id="sym-661194"></a>

## ISongMapEvaluator::GetChordNameAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1280 · function

```
FName ISongMapEvaluator::GetChordNameAtMs(float Ms) const
```

AST · строки 1280–1284

```
1282 Объявляет — int32 Tick = int32(MsToTick(Ms));
1283 Возвращает GetChordNameAtTick(Tick)
```

<a id="sym-661195"></a>

## ISongMapEvaluator::GetChordNameAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1286 · function

```
FName ISongMapEvaluator::GetChordNameAtTick(int32 Tick) const
```

AST · строки 1286–1295

```
1288 Объявляет — const FChordProgressionMap& ChordMap = GetChordMap();
1289 Если (ChordMap.IsEmpty())
1291   Вызывает UE_LOGF(LogMIDI, Log, "SongMaps does not contain a Chord Map.")
1292   Возвращает FName()
1294 Возвращает ChordMap.GetChordNameAtTick(Tick)
```

<a id="sym-661196"></a>

## ISongMapEvaluator::GetChordLengthMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1297 · function

```
float ISongMapEvaluator::GetChordLengthMsAtMs(float Ms) const
```

AST · строки 1297–1301

```
1299 Объявляет — int32 Tick = int32(MsToTick(Ms));
1300 Возвращает GetChordLengthMsAtTick(Tick)
```

<a id="sym-661197"></a>

## ISongMapEvaluator::GetChordLengthMsAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1303 · function

```
float ISongMapEvaluator::GetChordLengthMsAtTick(int32 Tick) const
```

AST · строки 1303–1313

```
1305 Объявляет — const FChordMapPoint* ChordInfo = GetChordAtTick(Tick);
1306 Если (!ChordInfo)
1308   Возвращает 0.0f
1310 Объявляет — float ChordStartMs = TickToMs(float(ChordInfo->StartTick));
1311 Объявляет — float ChordEndMs = TickToMs(float(ChordInfo->EndTick()));
1312 Возвращает ChordEndMs - ChordStartMs
```

<a id="sym-661198"></a>

## ISongMapEvaluator::ChordMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1315 · function

```
bool ISongMapEvaluator::ChordMapIsEmpty() const
```

AST · строки 1315–1318

```
1317 Возвращает GetChordMap().GetNumChords() == 0
```

<a id="sym-661199"></a>

## FSongMapsWithAlternateTempoSource::GetTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1320 · function

```
const FTempoMap & FSongMapsWithAlternateTempoSource::GetTempoMap() const
```

Возвращает результат SongMapsWithTempoMap->GetTempoMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1320–1323

```
1322 Возвращает SongMapsWithTempoMap->GetTempoMap()
```

<a id="sym-661200"></a>

## FSongMapsWithAlternateTempoSource::GetBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1325 · function

```
const FBeatMap & FSongMapsWithAlternateTempoSource::GetBeatMap() const
```

Возвращает результат SongMapsWithOtherMaps->GetBeatMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1325–1328

```
1327 Возвращает SongMapsWithOtherMaps->GetBeatMap()
```

<a id="sym-661201"></a>

## FSongMapsWithAlternateTempoSource::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1330 · function

```
const FBarMap & FSongMapsWithAlternateTempoSource::GetBarMap() const
```

Возвращает результат SongMapsWithOtherMaps->GetBarMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1330–1333

```
1332 Возвращает SongMapsWithOtherMaps->GetBarMap()
```

<a id="sym-661202"></a>

## FSongMapsWithAlternateTempoSource::GetSectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1335 · function

```
const FSectionMap & FSongMapsWithAlternateTempoSource::GetSectionMap() const
```

Возвращает результат SongMapsWithOtherMaps->GetSectionMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1335–1338

```
1337 Возвращает SongMapsWithOtherMaps->GetSectionMap()
```

<a id="sym-661203"></a>

## FSongMapsWithAlternateTempoSource::GetChordMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1340 · function

```
const FChordProgressionMap & FSongMapsWithAlternateTempoSource::GetChordMap() const
```

Возвращает результат SongMapsWithOtherMaps->GetChordMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1340–1343

```
1342 Возвращает SongMapsWithOtherMaps->GetChordMap()
```

<a id="sym-661204"></a>

## FSongMapsWithAlternateTempoSource::GetSongLengthData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/SongMaps.cpp, строка 1345 · function

```
const FSongLengthData & FSongMapsWithAlternateTempoSource::GetSongLengthData() const
```

Возвращает результат SongMapsWithOtherMaps->GetSongLengthData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1345–1348

```
1347 Возвращает SongMapsWithOtherMaps->GetSongLengthData()
```

<a id="sym-661205"></a>

## FTempoMap::GetMsPerQuarterNoteAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 8 · function

```
float FTempoMap::GetMsPerQuarterNoteAtTick(int32 Tick) const
```

AST · строки 8–21

```
10 Если (Points.IsEmpty())
12   Возвращает 800.0f
15 Объявляет — int32 Index = FMusicMapUtl::GetPointIndexForTick(Points, Tick);
16 Если (Index == -1)
18   Записывает в Index значение 0
20 Возвращает Points[Index].MidiTempo / 1000.0f
```

<a id="sym-661206"></a>

## FTempoMap::GetMicrosecondsPerQuarterNoteAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 23 · function

```
int32 FTempoMap::GetMicrosecondsPerQuarterNoteAtTick(int32 Tick) const
```

AST · строки 23–36

```
25 Если (Points.IsEmpty())
27   Возвращает 800000
30 Объявляет — int32 Index = FMusicMapUtl::GetPointIndexForTick(Points, Tick);
31 Если (Index == -1)
33   Записывает в Index значение 0
35 Возвращает Points[Index].MidiTempo
```

<a id="sym-661207"></a>

## FTempoMap::GetTempoAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 38 · function

```
float FTempoMap::GetTempoAtTick(int32 Tick) const
```

AST · строки 38–41

```
40 Возвращает Harmonix::Midi::Constants::MidiTempoToBPM(GetMicrosecondsPerQuarterNoteAtTick(Tick))
```

<a id="sym-661208"></a>

## FTempoMap::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 43 · function

```
bool FTempoMap::operator ==(const FTempoMap & Other) const
```

AST · строки 43–57

```
45 Если (TicksPerQuarterNote != Other.TicksPerQuarterNote || Points.Num() != Other.Points.Num())
47   Возвращает false
49 Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num(); ++PointIndex)
51   Если (Points[PointIndex] != Other.Points[PointIndex])
53     Возвращает false
56 Возвращает true
```

<a id="sym-661209"></a>

## FTempoMap::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 59 · function

```
void FTempoMap::Empty()
```

Передаёт управление Points.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Points.Empty()
```

<a id="sym-661210"></a>

## FTempoMap::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 64 · function

```
void FTempoMap::Copy(const FTempoMap & Other,int32 StartTick,int32 EndTick)
```

AST · строки 64–68

```
66 Записывает в TicksPerQuarterNote значение Other.TicksPerQuarterNote
67 Вызывает FMusicMapUtl::Copy(Other.Points, Points, StartTick, EndTick)
```

<a id="sym-661211"></a>

## FTempoMap::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 70 · function

```
bool FTempoMap::IsEmpty() const
```

Возвращает результат Points.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Points.IsEmpty()
```

<a id="sym-661212"></a>

## FTempoMap::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 75 · function

```
float FTempoMap::TickToMs(float Tick) const
```

AST · строки 75–96

```
77 Если (Tick == 0.f || Points.IsEmpty())
79   Возвращает 0.f
82 Объявляет — int32 Index = FMusicMapUtl::GetPointIndexForTick(Points, Tick);
83 Если (Index == -1)
85   Если (Tick < 0)
87     Записывает в Index значение 0
89   Иначе
91     Возвращает 0.0f
95 Возвращает TickToMsInternal(Tick, Points[Index])
```

<a id="sym-661213"></a>

## FTempoMap::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 98 · function

```
float FTempoMap::TickToMs(float Tick,int32 InIndex,int32 * OutIndex) const
```

AST · строки 98–143

```
100 Если (Tick < 0.0f)
102   Если (!Points.IsEmpty())
104     Если (OutIndex)
106       Записывает в *OutIndex значение 0
108     Возвращает TickToMsInternal(Tick, Points[0])
110   Если (OutIndex)
112     Записывает в *OutIndex значение -1
114   Возвращает 0.0f
118 Цикл с условием — while (InIndex + 1 < Points.Num() && Points[InIndex + 1].StartTick <= Tick)
120   Операция — ++InIndex
124 Цикл с условием — while (InIndex && Points[InIndex - 1].StartTick > Tick)
126   Операция — --InIndex
129 Если (InIndex >= 0 && InIndex < Points.Num())
131   Объявляет — const FTempoInfoPoint& Point = Points[InIndex];
132   Если (OutIndex)
134     Записывает в *OutIndex значение InIndex
136   Возвращает TickToMsInternal(Tick, Point)
138 Если (OutIndex)
140   Записывает в *OutIndex значение -1
142 Возвращает 0.0f
```

<a id="sym-661214"></a>

## FTempoMap::TickToMsInternal

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 145 · function

```
float FTempoMap::TickToMsInternal(float Tick,const FTempoInfoPoint & PrevTempoInfoPoint) const
```

AST · строки 145–154

```
147 Если (Tick == 0.0f)
149   Возвращает 0
151 Объявляет — float MsPerTick = PrevTempoInfoPoint.MidiTempo / ((float)TicksPerQuarterNote * 1000.0f);
152 Объявляет — float DeltaTick = Tick - PrevTempoInfoPoint.StartTick;
153 Возвращает PrevTempoInfoPoint.Ms + (DeltaTick * MsPerTick)
```

<a id="sym-661215"></a>

## FTempoMap::MsToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 156 · function

```
float FTempoMap::MsToTick(const float TimeMs) const
```

AST · строки 156–168

```
158 Если (TimeMs == 0.f)
160   Возвращает 0.f
162 Объявляет — int32 Index = PointIndexForTime(TimeMs);
163 Если (Index == -1)
165   Возвращает 0.f
167 Возвращает MsToTickInternal(TimeMs, Points[Index])
```

<a id="sym-661216"></a>

## FTempoMap::MsToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 170 · function

```
float FTempoMap::MsToTick(const float TimeMs,int32 InIndex,int32 * OutIndex) const
```

AST · строки 170–198

```
173 Цикл с условием — while (InIndex + 1 < Points.Num() && Points[InIndex + 1].Ms <= TimeMs)
175   Операция — ++InIndex
179 Цикл с условием — while (InIndex && Points[InIndex - 1].Ms > TimeMs)
181   Операция — --InIndex
184 Если (InIndex >= 0 && InIndex < Points.Num())
186   Объявляет — const FTempoInfoPoint& Point = Points[InIndex];
187   Если (OutIndex)
189     Записывает в *OutIndex значение InIndex
191   Возвращает MsToTickInternal(TimeMs, Point)
193 Если (OutIndex)
195   Записывает в *OutIndex значение -1
197 Возвращает 0.0f
```

<a id="sym-661217"></a>

## FTempoMap::MsToTickInternal

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 200 · function

```
float FTempoMap::MsToTickInternal(float TimeMs,const FTempoInfoPoint & PrevTempoInfoPoint) const
```

AST · строки 200–211

```
202 Если (TimeMs == 0.0f)
204   Возвращает 0.f
206 Возвращает (PrevTempoInfoPoint.StartTick + (TimeMs - PrevTempoInfoPoint.Ms) // ms * 1000.0f // us/ms / PrevTempoInfoPoint.MidiTempo // quarter note/us * (float)TicksPerQuarterNote)
```

<a id="sym-661218"></a>

## FTempoMap::AddTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 213 · function

```
bool FTempoMap::AddTempoInfoPoint(int32 Tempo,int32 Tick,bool SortNow)
```

AST · строки 213–234

```
215 Если (Points.Num() == 0)
217   Вызывает ensureMsgf(Tick == 0, TEXT("FTempoMap::AddTempoInfoPoint(): tried to add point (%d, %d) to an empty tempo map! First tempo point must be at tick 0."), Tick, Tempo)
218   Если (Tick != 0)
220     Возвращает false
223 Иначе
225   Объявляет — const FTempoInfoPoint& LastPoint = Points.Last();
226   Вызывает ensureMsgf(Tick >= LastPoint.StartTick, TEXT("FTempoMap::AddTempoInfoPoint(): tried to add point (%d, %d), but the current last point has a higher tick value (%d, %d)!"), Tick, Tempo, LastPoint.StartTick, LastPoint.MidiTempo)
227   Если (Tick < LastPoint.StartTick)
229     Возвращает false
232 Вызывает FMusicMapUtl::AddPoint<FTempoInfoPoint,float,int32>(TickToMs(Tick), Tempo, Points, Tick, SortNow)
233 Возвращает true
```

<a id="sym-661219"></a>

## FTempoMap::WipeTempoInfoPoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 236 · function

```
void FTempoMap::WipeTempoInfoPoints(const int32 Tick)
```

Передаёт управление FMusicMapUtl::RemovePointsOnAndAfterTick с аргументами Points, Tick. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает FMusicMapUtl::RemovePointsOnAndAfterTick(Points, Tick)
```

<a id="sym-661220"></a>

## FTempoMap::GetTempoPointAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 241 · function

```
const FTempoInfoPoint * FTempoMap::GetTempoPointAtTick(int32 Tick) const
```

Возвращает результат FMusicMapUtl::GetPointInfoForTick с аргументами Points, Tick. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FMusicMapUtl::GetPointInfoForTick(Points, Tick)
```

<a id="sym-661221"></a>

## FTempoMap::GetTempoPointIndexAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 246 · function

```
int32 FTempoMap::GetTempoPointIndexAtTick(int32 Tick) const
```

Возвращает результат FMusicMapUtl::GetPointIndexForTick с аргументами Points, Tick. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает FMusicMapUtl::GetPointIndexForTick(Points, Tick)
```

<a id="sym-661222"></a>

## FTempoMap::GetNumTempoChangePoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 251 · function

```
int32 FTempoMap::GetNumTempoChangePoints() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает Points.Num()
```

<a id="sym-661223"></a>

## FTempoMap::GetTempoChangePointTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 256 · function

```
int32 FTempoMap::GetTempoChangePointTick(const int32 Index) const
```

AST · строки 256–259

```
258 Возвращает Points[Index].StartTick
```

<a id="sym-661224"></a>

## FTempoMap::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 261 · function

```
void FTempoMap::Finalize(int32 LastTick)
```

AST · строки 261–268

```
263 Если (Points.IsEmpty())
265   Вызывает SupplyDefault()
267 Вызывает FMusicMapUtl::Finalize(Points, LastTick)
```

<a id="sym-661225"></a>

## FTempoMap::PointIndexForTime

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 270 · function

```
int32 FTempoMap::PointIndexForTime(const float TimeMs) const
```

AST · строки 270–279

```
272 Если (Points.IsEmpty())
274   Возвращает -1
277 Объявляет — int32 Index = Algo::UpperBound(Points, TimeMs, FTempoInfoPoint::TimeLessThan());
278 Возвращает (Index == 0) ? 0 : Index - 1
```

<a id="sym-661226"></a>

## FTempoMap::SupplyDefault

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidi/TempoMap.cpp, строка 281 · function

```
void FTempoMap::SupplyDefault()
```

AST · строки 281–288

```
284 Если (Points.IsEmpty())
286   Вызывает AddTempoInfoPoint(500000, 0)
```

<a id="sym-661227"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidiModule.cpp, строка 7 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogHarmonixMidiModule,Log,Log)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-661228"></a>

## FHarmonixMidiModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidiModule.cpp, строка 13 · function

```
void FHarmonixMidiModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-661229"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Private/HarmonixMidiModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FHarmonixMidiModule,HarmonixMidi)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-661230"></a>

## FMusicTimestamp::FMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 25 · prototype

```
FMusicTimestamp::FMusicTimestamp()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661231"></a>

## FMusicTimestamp::FMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 26 · function

```
FMusicTimestamp::FMusicTimestamp(int32 InBar,float InBeat)
```

AST · строки 26–29

```
27 Инициализирует — : Bar(InBar) , Beat(InBeat)
29 Пустое тело функции.
```

<a id="sym-661232"></a>

## FMusicTimestamp::IsValid

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 32 · function

```
bool FMusicTimestamp::IsValid() const
```

AST · строки 32–35

```
34 Возвращает Beat > 1.0f || FMath::IsNearlyEqual(Beat, 1.0f)
```

<a id="sym-661233"></a>

## FMusicTimestamp::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 37 · function

```
void FMusicTimestamp::Reset()
```

AST · строки 37–41

```
39 Записывает в Bar значение 1
40 Записывает в Beat значение 1.0f
```

<a id="sym-661234"></a>

## FMusicTimestamp::operator >=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 43 · function

```
bool FMusicTimestamp::operator >=(const FMusicTimestamp & Other) const
```

AST · строки 43–47

```
45 Возвращает Bar > Other.Bar || (Bar == Other.Bar && Beat >= Other.Beat)
```

<a id="sym-661235"></a>

## FMusicTimestamp::operator >

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 49 · function

```
bool FMusicTimestamp::operator >(const FMusicTimestamp & Other) const
```

AST · строки 49–53

```
51 Возвращает Bar > Other.Bar || (Bar == Other.Bar && Beat > Other.Beat)
```

<a id="sym-661236"></a>

## FMusicTimestamp::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 55 · function

```
bool FMusicTimestamp::operator ==(const FMusicTimestamp & Other) const
```

AST · строки 55–58

```
57 Возвращает Bar == Other.Bar && FMath::IsNearlyEqual(Beat, Other.Beat, 0.01f)
```

<a id="sym-661237"></a>

## FMusicTimestamp::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 60 · function

```
bool FMusicTimestamp::operator !=(const FMusicTimestamp & Other) const
```

AST · строки 60–63

```
62 Возвращает !operator==(Other)
```

<a id="sym-661238"></a>

## FMusicTimestamp::operator <

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 65 · function

```
bool FMusicTimestamp::operator <(const FMusicTimestamp & Other) const
```

AST · строки 65–69

```
67 Возвращает Bar < Other.Bar || (Bar == Other.Bar && Beat < Other.Beat)
```

<a id="sym-661239"></a>

## FMusicTimestamp::operator <=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 71 · function

```
bool FMusicTimestamp::operator <=(const FMusicTimestamp & Other) const
```

AST · строки 71–75

```
73 Возвращает Bar < Other.Bar || (Bar == Other.Bar && Beat <= Other.Beat)
```

<a id="sym-661240"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 77 · function

```
uint32 GetTypeHash(const FMusicTimestamp & InTimestamp)
```

AST · строки 77–80

```
79 Возвращает HashCombineFast(GetTypeHash(InTimestamp.Bar), GetTypeHash(InTimestamp.Beat))
```

<a id="sym-661241"></a>

## FTimeSignature::FTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 90 · function

```
FTimeSignature::FTimeSignature()
```

AST · строки 90–93

```
91 Инициализирует — : Numerator(4) , Denominator(4)
93 Пустое тело функции.
```

<a id="sym-661242"></a>

## FTimeSignature::FTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 94 · function

```
FTimeSignature::FTimeSignature(int32 InNumerator,int32 InDenominator)
```

AST · строки 94–97

```
95 Инициализирует — : Numerator(InNumerator) , Denominator(InDenominator)
97 Пустое тело функции.
```

<a id="sym-661243"></a>

## FTimeSignature::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 99 · function

```
bool FTimeSignature::operator ==(const FTimeSignature & Other) const
```

AST · строки 99–102

```
101 Возвращает Other.Numerator == Numerator && Other.Denominator == Denominator
```

<a id="sym-661244"></a>

## FTimeSignature::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 104 · function

```
bool FTimeSignature::operator !=(const FTimeSignature & Other) const
```

AST · строки 104–107

```
106 Возвращает Other.Numerator != Numerator || Other.Denominator != Denominator
```

<a id="sym-661245"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 114 · function

```
uint32 GetTypeHash(const FTimeSignature & InTimeSignature)
```

AST · строки 114–117

```
116 Возвращает HashCombineFast(GetTypeHash(InTimeSignature.Numerator), GetTypeHash(InTimeSignature.Denominator))
```

<a id="sym-661246"></a>

## FTimeSignaturePoint::FTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 129 · function

```
FTimeSignaturePoint::FTimeSignaturePoint()
```

AST · строки 129–133

```
130 Инициализирует — : BarIndex(0) , BeatIndex(0) , TimeSignature(4, 4)
133 Пустое тело функции.
```

<a id="sym-661247"></a>

## FTimeSignaturePoint::FTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 134 · function

```
FTimeSignaturePoint::FTimeSignaturePoint(int32 InBarIndex,int32 InBeatIndex,const FTimeSignature & InTimeSignature,int32 InStartTick,int32 InLengthTicks=1)
```

AST · строки 134–139

```
135 Инициализирует — : FMusicMapTimespanBase(InStartTick, InLengthTicks) , BarIndex(InBarIndex) , BeatIndex(InBeatIndex) , TimeSignature(InTimeSignature)
139 Пустое тело функции.
```

<a id="sym-661248"></a>

## FTimeSignaturePoint::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 141 · function

```
bool FTimeSignaturePoint::operator ==(const FTimeSignaturePoint & Other) const
```

AST · строки 141–146

```
143 Возвращает BarIndex == Other.BarIndex && BeatIndex == Other.BeatIndex && TimeSignature == Other.TimeSignature
```

<a id="sym-661249"></a>

## FTimeSignaturePoint::BarLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 157 · function

```
bool FTimeSignaturePoint::BarLessThan::operator ()(int32 InBarIndex,const FTimeSignaturePoint & Point) const
```

Результат определяет оператор < для левого операнда InBarIndex и правого операнда Point.BarIndex.

AST · строки 157–157

```
157 Возвращает InBarIndex < Point.BarIndex
```

<a id="sym-661250"></a>

## FTimeSignaturePoint::BarLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 158 · function

```
bool FTimeSignaturePoint::BarLessThan::operator ()(const FTimeSignaturePoint & Point,int32 InBarIndex) const
```

Результат определяет оператор < для левого операнда Point.BarIndex и правого операнда InBarIndex.

AST · строки 158–158

```
158 Возвращает Point.BarIndex < InBarIndex
```

<a id="sym-661251"></a>

## FTimeSignaturePoint::BarLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 159 · function

```
bool FTimeSignaturePoint::BarLessThan::operator ()(const FTimeSignaturePoint & PointA,const FTimeSignaturePoint & PointB) const
```

Результат определяет оператор < для левого операнда PointA.BarIndex и правого операнда PointB.BarIndex.

AST · строки 159–159

```
159 Возвращает PointA.BarIndex < PointB.BarIndex
```

<a id="sym-661252"></a>

## FTimeSignaturePoint::BeatLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 164 · function

```
bool FTimeSignaturePoint::BeatLessThan::operator ()(int32 InBeatIndex,const FTimeSignaturePoint & Point) const
```

Результат определяет оператор < для левого операнда InBeatIndex и правого операнда Point.BeatIndex.

AST · строки 164–164

```
164 Возвращает InBeatIndex < Point.BeatIndex
```

<a id="sym-661253"></a>

## FTimeSignaturePoint::BeatLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 165 · function

```
bool FTimeSignaturePoint::BeatLessThan::operator ()(const FTimeSignaturePoint & Point,int32 InBeatIndex) const
```

Результат определяет оператор < для левого операнда Point.BeatIndex и правого операнда InBeatIndex.

AST · строки 165–165

```
165 Возвращает Point.BeatIndex < InBeatIndex
```

<a id="sym-661254"></a>

## FTimeSignaturePoint::BeatLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 166 · function

```
bool FTimeSignaturePoint::BeatLessThan::operator ()(const FTimeSignaturePoint & PointA,const FTimeSignaturePoint & PointB) const
```

Результат определяет оператор < для левого операнда PointA.BeatIndex и правого операнда PointB.BeatIndex.

AST · строки 166–166

```
166 Возвращает PointA.BeatIndex < PointB.BeatIndex
```

<a id="sym-661255"></a>

## FBarMap::FBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 177 · function

```
FBarMap::FBarMap()
```

AST · строки 177–179

```
178 Инициализирует — : TicksPerQuarterNote(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
179 Пустое тело функции.
```

<a id="sym-661256"></a>

## FBarMap::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 180 · prototype

```
UE_API bool FBarMap::operator ==(const FBarMap & Other) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660747)

<a id="sym-661257"></a>

## FBarMap::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 182 · prototype

```
UE_API void FBarMap::Empty()
```

[Разбор связанной реализации](symbols-0661.md#sym-660748)

<a id="sym-661258"></a>

## FBarMap::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 183 · prototype

```
UE_API void FBarMap::Copy(const FBarMap & Other,int32 StartTick=0,int32 EndTick=std::numeric_limits<int32>::max ())
```

[Разбор связанной реализации](symbols-0661.md#sym-660749)

<a id="sym-661259"></a>

## FBarMap::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 184 · prototype

```
UE_API bool FBarMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660750)

<a id="sym-661260"></a>

## FBarMap::CalculateMidiTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 186 · prototype

```
UE_API int32 FBarMap::CalculateMidiTick(const FMusicTimestamp & Timestamp,const EMidiClockSubdivisionQuantization Quantize) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660751)

<a id="sym-661261"></a>

## FBarMap::SubdivisionToMidiTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 188 · prototype

```
UE_API int32 FBarMap::SubdivisionToMidiTicks(const EMidiClockSubdivisionQuantization Division,const int32 AtTick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660752)

<a id="sym-661262"></a>

## FBarMap::SetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 191 · function

```
void FBarMap::SetTicksPerQuarterNote(int32 InTicksPerQuarterNote)
```

Выполняет присваивание TicksPerQuarterNote из InTicksPerQuarterNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
```

<a id="sym-661263"></a>

## FBarMap::GetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 196 · function

```
int32 FBarMap::GetTicksPerQuarterNote() const
```

AST · строки 196–196

```
196 Возвращает TicksPerQuarterNote
```

<a id="sym-661264"></a>

## FBarMap::SupplyDefault

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 198 · function

```
void FBarMap::SupplyDefault()
```

Передаёт управление AddTimeSignatureAtBarIncludingCountIn с аргументами 0, 4, 4. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает AddTimeSignatureAtBarIncludingCountIn(0, 4, 4)
```

<a id="sym-661265"></a>

## FBarMap::MusicTimestampToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 207 · prototype

```
UE_API float FBarMap::MusicTimestampToTick(const FMusicTimestamp & Timestamp) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660753)

Комментарий исходника

```
Takes an FMusicTimestamp and computes the absolute (raw) total tick from the beginning of the 
midi data. Based on the time signature(s), StartBar, and TicksPerQuarterNote set when the
map was created.
@param Timestamp
@return The 0-based absolute tick in the midi data.
```

<a id="sym-661266"></a>

## FBarMap::TickToMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 218 · prototype

```
UE_API FMusicTimestamp FBarMap::TickToMusicTimestamp(float Tick,int32 * OutBeatsPerBar=nullptr) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660759)

Комментарий исходника

```
Takes an absolute tick and calculates a music timestamp. Uses the collection of time signatures,
the setting of TicksPerQuarterNote, and the setting of StartBar to do its calculations. It will
also optionally return the number of beats in the found bar, which is the numerator of the 
current time signature.
@param Tick 0-based 'raw total ticks'
@param OutBeatPerBar Is not nullptr it will be filled in with the number of total beats in the described bar.
@return The FMusicTimestamp where Bar 1 Beat 1 is the "beginning of the song" after count-in and pickup bars.
```

<a id="sym-661267"></a>

## FBarMap::TickFromBarOneToMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 230 · prototype

```
UE_API FMusicTimestamp FBarMap::TickFromBarOneToMusicTimestamp(float Tick,int32 * OutBeatsPerBar=nullptr) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660760)

Комментарий исходника

```
Takes an tick relative to "bar 1 beat 1" and calculates a music timestamp. Uses the collection of 
time signatures, the setting of TicksPerQuarterNote, and the setting of StartBar to do its calculations.
It will also optionally return the number of beats in the found bar, which is the numerator of the 
current time signature.
@param Tick 0-based tick offset from Bar 1. So Tick 0 will always be Bar 1 Beat 1 regarless of the length of 
       the count-in or pickup bars.
@param OutBeatPerBar Is not nullptr it will be filled in with the number of total beats in the described bar.
@return The FMusicTimestamp where Bar 1 Beat 1 is the "beginning of the song" after count-in and pickup bars.
```

<a id="sym-661268"></a>

## FBarMap::MusicTimestampBarToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 241 · prototype

```
UE_API int32 FBarMap::MusicTimestampBarToTick(int32 BarNumber,int32 * OutBeatsPerBar=nullptr,int32 * OutTicksPerBeat=nullptr) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660754)

Комментарий исходника

```
Takes a "music timestamp" bar and computes the absolute (raw) total tick from the beginning of the
midi data. Optionally returns the number of beats in that bar and the number of ticks per beat.
@param BarNumber As would be returned in a MusicTimestamp, where Bar 1 is the "beginning of the music" 
           after count-in and pickups.
@param optional OutBeatsPerBar Number of beats in this bar (numerator of the time signature)
@param optional OutTicksPerBeat Number of ticks per beat (based on the time signature denominator and the system's TTPQ)
@return The 0-based absolute tick in the midi data.
```

<a id="sym-661269"></a>

## FBarMap::BarIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 252 · prototype

```
UE_API int32 FBarMap::BarIncludingCountInToTick(int32 BarIndex,int32 * OutBeatsPerBar=nullptr,int32 * OutTicksPerBeat=nullptr) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660755)

Комментарий исходника

```
Takes a bar index and computes the absolute (raw) total tick from the beginning of the midi data. 
This is a '0' based bar from the beginning of the raw midi data with no reference to count-in or pickup 
data. Optionally returns the number of beats in that bar and the number of ticks per beat.
@param BarIndex 0 based index of the bar
@param optional OutBeatsPerBar Number of beats in this bar (numerator of the time signature)
@param optional OutTicksPerBeat Number of ticks per beat (based on the time signature denominator and the system's TTPQ)
@return The 0-based absolute tick in the midi data.
```

<a id="sym-661270"></a>

## FBarMap::MusicTimestampBarBeatTickToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 268 · prototype

```
UE_API int32 FBarMap::MusicTimestampBarBeatTickToTick(int32 BarNumber,int32 BeatInBar,int32 TickInBeat) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660756)

Комментарий исходника

```
Take a bar, beat (1 based) within that bar, and tick (0 based) within that beat and computes the
absolute (raw) total tick from the beginning of the  midi data. Based on the time signature(s), 
StartBar, and TicksPerQuarterNote. 

NOTE: Here, bar and beat are as one would find them in a FMusicTimestamp structure... bar 1 
beat 1 is the beginning of the song. Bars before '1' are count-in or pickup bars.

@param BarNumber Bar in question. Remember... songs start at bar 1 beat 1!
@param BeatInBar 1-based beat in the bar. Given a time signature of x/y, there are 'x' beats in a bar, and each beat is 'y' in length.
@param TickInBeat 0-based tick in the Beat. NOTE: The number of ticks in a beat depends on
       the length of the beat (the denominator in the time signature) and the map's ticks per quarter note.
@return The 0-based absolute tick in the midi data.
```

<a id="sym-661271"></a>

## FBarMap::BarBeatTickIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 282 · prototype

```
UE_API int32 FBarMap::BarBeatTickIncludingCountInToTick(int32 BarIndex,int32 BeatInBar,int32 TickInBeat) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660757)

Комментарий исходника

```
Take a bar, beat (1 based) within that bar, and tick (0 based) within that beat and computes the
absolute (raw) total tick from the beginning of the  midi data. Based on the time signature(s),
and TicksPerQuarterNote. Here, bar is a 'raw' bar from the beginning of the midi data. There is no 
consideration of count-in or pickup bars.

@param BarIndex Bar in question. The beginning of the midi data is bar 0!
@param BeatInBar 1-based beat in the bar. Given a time signature of x/y, there are 'x' beats in a bar, and each beat is 'y' in length.
@param TickInBeat 0-based tick in the Beat. NOTE: The number of ticks in a beat depends on
       the length of the beat (the denominator in the time signature) and the map's ticks per quarter note.
@return The 0-based absolute tick in the midi data.
```

<a id="sym-661272"></a>

## FBarMap::TickToBarBeatTickIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 297 · prototype

```
UE_API void FBarMap::TickToBarBeatTickIncludingCountIn(int32 RawTick,int32 & OutBarIndex,int32 & OutBeatInBar,int32 & OutTickIndexInBeat,int32 * OutBeatsPerBar=nullptr,int32 * OutTicksPerBeat=nullptr) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660758)

Комментарий исходника

```
Take "raw" tick (tick from the beginning of the midi data and in units of TicksPerQuarterNote)
and return a bar (0 based), beat in bar (1 based) within that bar, and tick (0 based) within that beat. 
Here, the returned position is a 'raw' position from the beginning of the midi data. There is
no consideration of count-in or pickup bars.

@param RawTick from the beginning of the midi data.
@param OutBarIndex (output)
@param OutBeatInBar (1 based!) (output)
@param OutTickIndexInBeat (output)
@param OutBeatsPerBar (output - optional)
@param OutTicksPerBeat (output - optional)
```

<a id="sym-661273"></a>

## FBarMap::TickToFractionalBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 308 · prototype

```
UE_API float FBarMap::TickToFractionalBarIncludingCountIn(float Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660762)

Комментарий исходника

```
Takes an absolute tick (from the beginning of the midi data) and calculates the fractional bar,
where bar 0.0 is the beginning of the raw midi data.

Uses the collection of time signatures and the setting of kTicksPerQuarterNoteInt

@param Tick 0-based 'raw total ticks'
@return The 0-based fractional bar index
```

<a id="sym-661274"></a>

## FBarMap::TickToFractionalBeatIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 319 · prototype

```
UE_API float FBarMap::TickToFractionalBeatIncludingCountIn(float Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660761)

Комментарий исходника

```
Takes an absolute tick (from the beginning of the midi data) and calculates the fractional beat,
where beat 0.0 is the beginning of the raw midi data.

Uses the collection of time signatures and the setting of kTicksPerQuarterNoteInt

@param Tick 0-based 'raw total ticks'
@return The 0-based fractional beat index
```

<a id="sym-661275"></a>

## FBarMap::TickToBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 330 · prototype

```
UE_API int32 FBarMap::TickToBarIncludingCountIn(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660763)

Комментарий исходника

```
Takes an absolute tick (from the beginning of the midi data) and calculates the bar index,
where bar 0 is the beginning of the raw midi data.

Uses the collection of time signatures and the setting of kTicksPerQuarterNoteInt

@param Tick 0-based 'raw total ticks'
@return The 0-based integrer bar index
```

<a id="sym-661276"></a>

## FBarMap::TickToBeatIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 341 · prototype

```
UE_API int32 FBarMap::TickToBeatIncludingCountIn(float Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660764)

Комментарий исходника

```
Takes an absolute tick (from the beginning of the midi data) and calculates the beat index,
where beat 0 is the beginning of the raw midi data.

Uses the collection of time signatures and the setting of kTicksPerQuarterNoteInt

@param Tick 0-based 'raw total ticks'
@return The 0-based integral beat index
```

<a id="sym-661277"></a>

## FBarMap::FractionalBarIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 353 · prototype

```
UE_API float FBarMap::FractionalBarIncludingCountInToTick(float FractionalBarIndex) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660765)

Комментарий исходника

```
Takes a fractional bar and returns the absolute tick. Note: Bar 0.0 is the beginning
of raw midi data. Uses the collection of time signatures and the setting of kTicksPerQuarterNoteInt
to do its calculations.

Note: If the returned tick is negative it is BEFORE any authored midi content.

@param FractionalBarIndex 0-based fractional bar
@return The 0-based raw tick
```

<a id="sym-661278"></a>

## FBarMap::FractionalBeatIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 365 · prototype

```
UE_API float FBarMap::FractionalBeatIncludingCountInToTick(float FractionalBeatIndex) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660766)

Комментарий исходника

```
Takes a fractional beat and returns the absolute tick. Note: Beat 0.0 is the beginning
of raw midi data. Uses the collection of time signatures and the setting of kTicksPerQuarterNoteInt
to do its calculations.

Note: If the returned tick is negative it is BEFORE any authored midi content.

@param FractionalBeatIndex 0-based fractional bar
@return The 0-based raw tick
```

<a id="sym-661279"></a>

## FBarMap::AddTimeSignatureAtMusicTimestampBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 376 · prototype

```
UE_API bool FBarMap::AddTimeSignatureAtMusicTimestampBar(int32 BarNumber,int32 Numerator,int32 Denominator,bool SortNow=true,bool FailOnError=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660767)

Комментарий исходника

```
Adds a time signature at the specified position, in this case a bar number as one would find
in an FMusicTimestamp. In other words, a BarNumber before '1' would be in the count-in or pickup.
@param BarNumber Bar 1 is the "beginning of the song". Bars before '1' are count-in or pickup bars.
@param Numerator TIme Signature Numerator
@param Denominator Time Signature Denominator
@param SortNow Whether to sort the time signature points immediately or wait. 
@param FailOnError If an error is detected halt execution.
```

<a id="sym-661280"></a>

## FBarMap::AddTimeSignatureAtBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 387 · prototype

```
UE_API bool FBarMap::AddTimeSignatureAtBarIncludingCountIn(int32 BarIndex,int32 InNumerator,int32 InDenominator,bool SortNow=true,bool FailOnError=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660768)

Комментарий исходника

```
Adds a time signature at the specified position, in this case a bar index indicating the bar index
from the beginning of the raw midi data.
@param BarIndex '0' based index of the bar where the time signature belongs.
@param Numerator TIme Signature Numerator
@param Denominator Time Signature Denominator
@param SortNow Whether to sort the time signature points immediately or wait.
@param FailOnError If an error is detected halt execution.
```

<a id="sym-661281"></a>

## FBarMap::WipeTimeSignaturePoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 390 · prototype

```
UE_API void FBarMap::WipeTimeSignaturePoints(int32 Tick)
```

[Разбор связанной реализации](symbols-0661.md#sym-660769)

Комментарий исходника

```
Remove every point from the given tick onward
```

<a id="sym-661282"></a>

## FBarMap::GetNumTimeSignaturePoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 392 · prototype

```
UE_API int32 FBarMap::GetNumTimeSignaturePoints() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660770)

<a id="sym-661283"></a>

## FBarMap::GetPointIndexForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 394 · prototype

```
UE_API int32 FBarMap::GetPointIndexForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660771)

<a id="sym-661284"></a>

## FBarMap::GetTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 396 · prototype

```
UE_API const FTimeSignaturePoint & FBarMap::GetTimeSignaturePoint(int32 Index) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660772)

<a id="sym-661285"></a>

## FBarMap::GetTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 397 · prototype

```
UE_API FTimeSignaturePoint & FBarMap::GetTimeSignaturePoint(int32 Index)
```

[Разбор связанной реализации](symbols-0661.md#sym-660773)

<a id="sym-661286"></a>

## FBarMap::GetTimeSignatureAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 399 · prototype

```
UE_API const FTimeSignature & FBarMap::GetTimeSignatureAtTick(int32 InTick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660774)

<a id="sym-661287"></a>

## FBarMap::GetTimeSignaturePointForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 401 · prototype

```
UE_API const FTimeSignaturePoint * FBarMap::GetTimeSignaturePointForTick(int32 InTick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660775)

<a id="sym-661288"></a>

## FBarMap::GetTimeSignatureAtBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 403 · prototype

```
UE_API const FTimeSignature & FBarMap::GetTimeSignatureAtBar(int32 InBar) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660776)

<a id="sym-661289"></a>

## FBarMap::GetTicksInBeatAfterPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 405 · function

```
int32 FBarMap::GetTicksInBeatAfterPoint(int32 Index) const
```

AST · строки 405–412

```
407 Если (!Points.IsValidIndex(Index) || Points[Index].TimeSignature.Denominator == 0)
409   Возвращает TicksPerQuarterNote
411 Возвращает (TicksPerQuarterNote * 4) / Points[Index].TimeSignature.Denominator
```

<a id="sym-661290"></a>

## FBarMap::GetTicksInBarAfterPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 414 · function

```
int32 FBarMap::GetTicksInBarAfterPoint(int32 Index) const
```

AST · строки 414–421

```
416 Если (!Points.IsValidIndex(Index))
418   Возвращает 4 * TicksPerQuarterNote
420 Возвращает Points[Index].TimeSignature.Numerator * GetTicksInBeatAfterPoint(Index)
```

<a id="sym-661291"></a>

## FBarMap::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 423 · prototype

```
UE_API void FBarMap::Finalize(int32 InLastTick)
```

[Разбор связанной реализации](symbols-0661.md#sym-660777)

<a id="sym-661292"></a>

## FBarMap::GetTickOfBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 425 · function

```
int32 FBarMap::GetTickOfBarOne() const
```

Возвращает результат MusicTimestampBarBeatTickToTick с аргументами 1, 1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает MusicTimestampBarBeatTickToTick(1, 1, 0)
```

<a id="sym-661293"></a>

## FBarMap::SetStartBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 427 · function

```
void FBarMap::SetStartBar(int32 InStartBar)
```

Выполняет присваивание StartBar из InStartBar. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 427–427

```
427 Записывает в StartBar значение InStartBar
```

<a id="sym-661294"></a>

## FBarMap::GetStartBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 428 · function

```
int32 FBarMap::GetStartBar() const
```

AST · строки 428–428

```
428 Возвращает StartBar
```

<a id="sym-661295"></a>

## FBarMap::GetTimeSignaturePoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 431 · function

```
const TArray<FTimeSignaturePoint> & FBarMap::GetTimeSignaturePoints() const
```

Границы Ctags · строки 431–431

```
431 Возвращает Points
```

<a id="sym-661296"></a>

## FBarMap::GetTimeSignatureChangePointTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BarMap.h, строка 433 · prototype

```
UE_API int32 FBarMap::GetTimeSignatureChangePointTick(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660778)

<a id="sym-661297"></a>

## MusicalBeatTypeToString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 19 · prototype

```
FString MusicalBeatTypeToString(EMusicalBeatType BeatType)
```

[Разбор связанной реализации](symbols-0661.md#sym-660797)

<a id="sym-661298"></a>

## FBeatMapPoint::FBeatMapPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 37 · function

```
FBeatMapPoint::FBeatMapPoint()
```

AST · строки 37–40

```
38 Инициализирует — : PulseBar(-1) , Type(EMusicalBeatType::Normal)
40 Пустое тело функции.
```

<a id="sym-661299"></a>

## FBeatMapPoint::FBeatMapPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 42 · function

```
FBeatMapPoint::FBeatMapPoint(EMusicalBeatType InType,int32 InStartTick,int32 InLengthTicks=1)
```

AST · строки 42–46

```
43 Инициализирует — : FMusicMapTimespanBase(InStartTick, InLengthTicks) , PulseBar(0) , Type(InType)
46 Пустое тело функции.
```

<a id="sym-661300"></a>

## FBeatMapPoint::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 48 · function

```
bool FBeatMapPoint::operator ==(const FBeatMapPoint & Other) const
```

AST · строки 48–51

```
50 Возвращает PulseBar == Other.PulseBar && Type == Other.Type
```

<a id="sym-661301"></a>

## FPulseBar::FPulseBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 69 · function

```
FPulseBar::FPulseBar()
```

AST · строки 69–74

```
70 Инициализирует — : StartTick(0) , LengthTicks(0) , FirstIncludedBeatIndex(0) , LastIncludedBeatIndex(0)
74 Пустое тело функции.
```

<a id="sym-661302"></a>

## FPulseBar::FPulseBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 75 · function

```
FPulseBar::FPulseBar(int32 InStartTick,int32 InLengthTicks,int32 InFirstIncludedBeatIndex,int32 InLastIncludedBeatIndex)
```

AST · строки 75–80

```
76 Инициализирует — : StartTick(InStartTick) , LengthTicks(InLengthTicks) , FirstIncludedBeatIndex(InFirstIncludedBeatIndex) , LastIncludedBeatIndex(InLastIncludedBeatIndex)
80 Пустое тело функции.
```

<a id="sym-661303"></a>

## FPulseBar::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 82 · function

```
bool FPulseBar::operator ==(const FPulseBar & Other) const
```

AST · строки 82–85

```
84 Возвращает StartTick == Other.StartTick && LengthTicks == Other.LengthTicks && FirstIncludedBeatIndex == Other.FirstIncludedBeatIndex && LastIncludedBeatIndex == Other.LastIncludedBeatIndex
```

<a id="sym-661304"></a>

## FBeatMap::FBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 106 · function

```
FBeatMap::FBeatMap()
```

AST · строки 106–108

```
107 Инициализирует — : TicksPerQuarterNote(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
108 Пустое тело функции.
```

<a id="sym-661305"></a>

## FBeatMap::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 109 · prototype

```
UE_API bool FBeatMap::operator ==(const FBeatMap & Other) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660779)

<a id="sym-661306"></a>

## FBeatMap::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 111 · prototype

```
UE_API void FBeatMap::Empty()
```

[Разбор связанной реализации](symbols-0661.md#sym-660780)

<a id="sym-661307"></a>

## FBeatMap::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 112 · prototype

```
UE_API void FBeatMap::Copy(const FBeatMap & Other,int32 StartTick=0,int32 EndTick=std::numeric_limits<int32>::max ())
```

[Разбор связанной реализации](symbols-0661.md#sym-660781)

<a id="sym-661308"></a>

## FBeatMap::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 113 · prototype

```
UE_API bool FBeatMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660782)

<a id="sym-661309"></a>

## FBeatMap::GetNumMapPoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 114 · prototype

```
UE_API int32 FBeatMap::GetNumMapPoints() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660783)

<a id="sym-661310"></a>

## FBeatMap::SetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 117 · function

```
void FBeatMap::SetTicksPerQuarterNote(int32 InTicksPerQuarterNote)
```

Выполняет присваивание TicksPerQuarterNote из InTicksPerQuarterNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
```

<a id="sym-661311"></a>

## FBeatMap::AddBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 122 · prototype

```
UE_API void FBeatMap::AddBeat(EMusicalBeatType Type,int32 Tick,bool SortNow=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660784)

<a id="sym-661312"></a>

## FBeatMap::GetPointInfoForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 124 · prototype

```
UE_API const FBeatMapPoint * FBeatMap::GetPointInfoForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660785)

<a id="sym-661313"></a>

## FBeatMap::GetPointIndexForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 126 · prototype

```
UE_API int32 FBeatMap::GetPointIndexForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660786)

<a id="sym-661314"></a>

## FBeatMap::GetFractionalBeatAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 128 · prototype

```
UE_API float FBeatMap::GetFractionalBeatAtTick(float Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660787)

<a id="sym-661315"></a>

## FBeatMap::GetFractionalTickAtBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 130 · prototype

```
UE_API float FBeatMap::GetFractionalTickAtBeat(float InBeat) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660788)

<a id="sym-661316"></a>

## FBeatMap::GetBeatTypeAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 132 · prototype

```
UE_API EMusicalBeatType FBeatMap::GetBeatTypeAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660789)

<a id="sym-661317"></a>

## FBeatMap::GetBeatInPulseBarAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 134 · prototype

```
UE_API float FBeatMap::GetBeatInPulseBarAtTick(float Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660790)

<a id="sym-661318"></a>

## FBeatMap::GetNumBeatsInPulseBarAt

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 136 · prototype

```
UE_API int32 FBeatMap::GetNumBeatsInPulseBarAt(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660791)

<a id="sym-661319"></a>

## FBeatMap::IsDownbeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 139 · prototype

```
UE_API bool FBeatMap::IsDownbeat(float Beat) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660792)

Комментарий исходника

```
Is the specified "from count in" beat the first beat in its bar?
```

<a id="sym-661320"></a>

## FBeatMap::FindDownbeatIndexAfterBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 142 · prototype

```
UE_API int32 FBeatMap::FindDownbeatIndexAfterBeat(float Beat) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660793)

Комментарий исходника

```
Retrieve the first downbeat AFTER the specified "from count in" beat
```

<a id="sym-661321"></a>

## FBeatMap::FindDownbeatIndexAtOrAfterBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 145 · prototype

```
UE_API int32 FBeatMap::FindDownbeatIndexAtOrAfterBeat(float Beat) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660794)

Комментарий исходника

```
Retrieve the first downbeat ON OR AFTER the specified "from count in"  beat
```

<a id="sym-661322"></a>

## FBeatMap::GetBeatPointInfo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 147 · prototype

```
UE_API const FBeatMapPoint & FBeatMap::GetBeatPointInfo(int32 index) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660795)

<a id="sym-661323"></a>

## FBeatMap::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/BeatMap.h, строка 149 · prototype

```
UE_API void FBeatMap::Finalize(int32 LastTick)
```

[Разбор связанной реализации](symbols-0661.md#sym-660796)

<a id="sym-661324"></a>

## FMidiNote::FMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 22 · function

```
FMidiNote::FMidiNote()
```

AST · строки 22–22

```
22 Инициализирует — : NoteNumber(60)
22 Пустое тело функции.
```

<a id="sym-661325"></a>

## FMidiNote::FMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 24 · function

```
FMidiNote::FMidiNote(uint8 inValue)
```

AST · строки 24–24

```
24 Инициализирует — : NoteNumber(inValue)
24 Пустое тело функции.
```

<a id="sym-661326"></a>

## FMidiNote::FMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 25 · function

```
FMidiNote::FMidiNote(int inValue)
```

AST · строки 25–25

```
25 Инициализирует — : NoteNumber(inValue < 0 ? 0 : inValue)
25 Пустое тело функции.
```

<a id="sym-661327"></a>

## FMidiNote::FMidiNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 26 · function

```
FMidiNote::FMidiNote(int8 inValue)
```

AST · строки 26–26

```
26 Инициализирует — : NoteNumber(inValue < 0 ? 0 : inValue)
26 Пустое тело функции.
```

<a id="sym-661328"></a>

## FMidiNote::operator uint8

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 28 · function

```
FMidiNote::operator uint8()
```

Границы Ctags · строки 28–28

```
28 Возвращает NoteNumber
```

<a id="sym-661329"></a>

## FMidiNote::operator int8

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 29 · function

```
FMidiNote::operator int8()
```

Границы Ctags · строки 29–29

```
29 Возвращает NoteNumber
```

<a id="sym-661330"></a>

## FMidiNote::operator int

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 30 · function

```
FMidiNote::operator int()
```

Границы Ctags · строки 30–30

```
30 Возвращает NoteNumber
```

<a id="sym-661331"></a>

## FMidiNote::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 32 · function

```
bool FMidiNote::operator ==(const FMidiNote & rhs) const
```

Результат определяет оператор == для левого операнда NoteNumber и правого операнда rhs.NoteNumber.

AST · строки 32–32

```
32 Возвращает NoteNumber == rhs.NoteNumber
```

<a id="sym-661332"></a>

## FMidiNote::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 33 · function

```
bool FMidiNote::operator !=(const FMidiNote & rhs) const
```

Результат определяет оператор != для левого операнда NoteNumber и правого операнда rhs.NoteNumber.

AST · строки 33–33

```
33 Возвращает NoteNumber != rhs.NoteNumber
```

<a id="sym-661333"></a>

## FMidiNote::operator <

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 34 · function

```
bool FMidiNote::operator <(const FMidiNote & rhs) const
```

Результат определяет оператор < для левого операнда NoteNumber и правого операнда rhs.NoteNumber.

AST · строки 34–34

```
34 Возвращает NoteNumber < rhs.NoteNumber
```

<a id="sym-661334"></a>

## FMidiNote::operator >

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 35 · function

```
bool FMidiNote::operator >(const FMidiNote & rhs) const
```

Результат определяет оператор > для левого операнда NoteNumber и правого операнда rhs.NoteNumber.

AST · строки 35–35

```
35 Возвращает NoteNumber > rhs.NoteNumber
```

<a id="sym-661335"></a>

## FMidiNote::operator <=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 36 · function

```
bool FMidiNote::operator <=(const FMidiNote & rhs) const
```

Результат определяет оператор <= для левого операнда NoteNumber и правого операнда rhs.NoteNumber.

AST · строки 36–36

```
36 Возвращает NoteNumber <= rhs.NoteNumber
```

<a id="sym-661336"></a>

## FMidiNote::operator >=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 37 · function

```
bool FMidiNote::operator >=(const FMidiNote & rhs) const
```

Результат определяет оператор >= для левого операнда NoteNumber и правого операнда rhs.NoteNumber.

AST · строки 37–37

```
37 Возвращает NoteNumber >= rhs.NoteNumber
```

<a id="sym-661337"></a>

## FMidiNote::GetDisplayText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 44 · prototype

```
UE_API FText FMidiNote::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660833)

<a id="sym-661338"></a>

## FMidiNote::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 46 · prototype

```
UE_API FName FMidiNote::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660834)

<a id="sym-661339"></a>

## FMidiNote::ToString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 49 · prototype

```
UE_API FString FMidiNote::ToString() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660835)

Комментарий исходника

```
note names formated enharmonic stile sharp with octave number (eg. C#4)
```

<a id="sym-661340"></a>

## FMidiNote::FromString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 52 · prototype

```
UE_API FMidiNote FMidiNote::FromString(const FString & NoteName)
```

[Разбор связанной реализации](symbols-0661.md#sym-660836)

Комментарий исходника

```
takes a note name (eg C#4) and makes a FMidiNote struct from it
```

<a id="sym-661341"></a>

## FMidiNote::NoteNumberFromString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 54 · prototype

```
UE_API uint8 FMidiNote::NoteNumberFromString(const FString & NoteName)
```

[Разбор связанной реализации](symbols-0661.md#sym-660837)

<a id="sym-661342"></a>

## FMidiNote::ToEditorString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 58 · prototype

```
UE_API FString FMidiNote::ToEditorString() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660838)

<a id="sym-661343"></a>

## FMidiNote::FromEditorString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 60 · prototype

```
UE_API FMidiNote FMidiNote::FromEditorString(const FString & EditorName)
```

[Разбор связанной реализации](symbols-0661.md#sym-660839)

<a id="sym-661344"></a>

## FMidiNote::NoteNumberFromEditorString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/Blueprint/MidiNote.h, строка 62 · prototype

```
UE_API uint8 FMidiNote::NoteNumberFromEditorString(const FString & EditorName)
```

[Разбор связанной реализации](symbols-0661.md#sym-660840)

<a id="sym-661345"></a>

## FChordMapPoint::FChordMapPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 22 · function

```
FChordMapPoint::FChordMapPoint()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-661346"></a>

## FChordMapPoint::FChordMapPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 25 · function

```
FChordMapPoint::FChordMapPoint(FName ChordName,int32 InStartTick,int32 InLengthTicks=1)
```

AST · строки 25–28

```
26 Инициализирует — : FMusicMapTimespanBase(InStartTick, InLengthTicks) , Name(ChordName)
28 Пустое тело функции.
```

<a id="sym-661347"></a>

## FChordMapPoint::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 30 · function

```
bool FChordMapPoint::operator ==(const FChordMapPoint & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 30–33

```
32 Возвращает Name == Other.Name
```

<a id="sym-661348"></a>

## FChordProgressionMap::FChordProgressionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 52 · function

```
FChordProgressionMap::FChordProgressionMap()
```

AST · строки 52–54

```
53 Инициализирует — : TicksPerQuarterNote(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
54 Пустое тело функции.
```

<a id="sym-661349"></a>

## FChordProgressionMap::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 55 · prototype

```
UE_API bool FChordProgressionMap::operator ==(const FChordProgressionMap & Other) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660841)

<a id="sym-661350"></a>

## FChordProgressionMap::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 57 · prototype

```
UE_API void FChordProgressionMap::Finalize(int32 LastTick)
```

[Разбор связанной реализации](symbols-0661.md#sym-660842)

<a id="sym-661351"></a>

## FChordProgressionMap::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 59 · prototype

```
UE_API void FChordProgressionMap::Copy(const FChordProgressionMap & Other,int32 StartTick=0,int32 EndTick=std::numeric_limits<int32>::max ())
```

[Разбор связанной реализации](symbols-0661.md#sym-660843)

<a id="sym-661352"></a>

## FChordProgressionMap::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 60 · prototype

```
UE_API bool FChordProgressionMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660844)

<a id="sym-661353"></a>

## FChordProgressionMap::SetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 63 · function

```
void FChordProgressionMap::SetTicksPerQuarterNote(int32 InTicksPerQuarterNote)
```

Выполняет присваивание TicksPerQuarterNote из InTicksPerQuarterNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
```

<a id="sym-661354"></a>

## FChordProgressionMap::AddChord

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 73 · prototype

```
UE_API void FChordProgressionMap::AddChord(FName Name,int32 StartTick,bool SortNow=false)
```

[Разбор связанной реализации](symbols-0661.md#sym-660845)

Комментарий исходника

```
Adds a chord at the specified position. Note: It DOES NOT
take a duration or end tick! It is assumed to endure until 
the next existing chord or for the remainder of the song.
```

<a id="sym-661355"></a>

## FChordProgressionMap::GetPointInfoForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 75 · prototype

```
UE_API const FChordMapPoint * FChordProgressionMap::GetPointInfoForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660846)

<a id="sym-661356"></a>

## FChordProgressionMap::GetChordNameAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 80 · prototype

```
UE_API FName FChordProgressionMap::GetChordNameAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660849)

Комментарий исходника

```
Returns the chord that applies to the specified Tick
```

<a id="sym-661357"></a>

## FChordProgressionMap::GetNumChords

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 82 · function

```
int32 FChordProgressionMap::GetNumChords() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Points.Num()
```

<a id="sym-661358"></a>

## FChordProgressionMap::GetChordList

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 83 · function

```
const TArray<FChordMapPoint> & FChordProgressionMap::GetChordList() const
```

Границы Ctags · строки 83–83

```
83 Возвращает Points
```

<a id="sym-661359"></a>

## FChordProgressionMap::GetChordListCopy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 84 · prototype

```
UE_API const void FChordProgressionMap::GetChordListCopy(TArray<FChordMapPoint> & ChordList) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660847)

<a id="sym-661360"></a>

## FChordProgressionMap::GetTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 92 · function

```
int32 FChordProgressionMap::GetTrack() const
```

AST · строки 92–92

```
92 Возвращает ChordTrackIndex
```

<a id="sym-661361"></a>

## FChordProgressionMap::SetTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 99 · function

```
void FChordProgressionMap::SetTrack(int32 t)
```

Выполняет присваивание ChordTrackIndex из t. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в ChordTrackIndex значение t
```

<a id="sym-661362"></a>

## FChordProgressionMap::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/ChordMap.h, строка 101 · prototype

```
UE_API void FChordProgressionMap::Empty()
```

[Разбор связанной реализации](symbols-0661.md#sym-660848)

<a id="sym-661363"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMIDI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-661364"></a>

## Harmonix::Midi::Constants::GetMetaEventTypeName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 69 · prototype

```
FString Harmonix::Midi::Constants::GetMetaEventTypeName(uint8 Type)
```

[Разбор связанной реализации](symbols-0661.md#sym-660861)

<a id="sym-661365"></a>

## Harmonix::Midi::Constants::GetTextTypeName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 76 · prototype

```
FString Harmonix::Midi::Constants::GetTextTypeName(uint8 TextType)
```

[Разбор связанной реализации](symbols-0661.md#sym-660853)

<a id="sym-661366"></a>

## Harmonix::Midi::Constants::IsStatus

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 96 · function

```
bool Harmonix::Midi::Constants::IsStatus(uint8 Byte)
```

AST · строки 96–96

```
96 Возвращает (Byte & GStatusBitMask) > 0
```

<a id="sym-661367"></a>

## Harmonix::Midi::Constants::GetType

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 97 · function

```
uint8 Harmonix::Midi::Constants::GetType(uint8 Status)
```

AST · строки 97–97

```
97 Вызывает check(IsStatus(Status))
97 Возвращает Status & GMessageTypeMask
```

<a id="sym-661368"></a>

## Harmonix::Midi::Constants::IsNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 99 · function

```
bool Harmonix::Midi::Constants::IsNoteOff(uint8 Status)
```

AST · строки 99–99

```
99 Возвращает GetType(Status) == GNoteOff
```

<a id="sym-661369"></a>

## Harmonix::Midi::Constants::IsNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 100 · function

```
bool Harmonix::Midi::Constants::IsNoteOn(uint8 Status)
```

AST · строки 100–100

```
100 Возвращает GetType(Status) == GNoteOn
```

<a id="sym-661370"></a>

## Harmonix::Midi::Constants::IsPolyPres

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 101 · function

```
bool Harmonix::Midi::Constants::IsPolyPres(uint8 Status)
```

AST · строки 101–101

```
101 Возвращает GetType(Status) == GPolyPres
```

<a id="sym-661371"></a>

## Harmonix::Midi::Constants::IsControl

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 102 · function

```
bool Harmonix::Midi::Constants::IsControl(uint8 Status)
```

AST · строки 102–102

```
102 Возвращает GetType(Status) == GControl
```

<a id="sym-661372"></a>

## Harmonix::Midi::Constants::IsProgram

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 103 · function

```
bool Harmonix::Midi::Constants::IsProgram(uint8 Status)
```

AST · строки 103–103

```
103 Возвращает GetType(Status) == GProgram
```

<a id="sym-661373"></a>

## Harmonix::Midi::Constants::IsChanPres

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 104 · function

```
bool Harmonix::Midi::Constants::IsChanPres(uint8 Status)
```

AST · строки 104–104

```
104 Возвращает GetType(Status) == GChanPres
```

<a id="sym-661374"></a>

## Harmonix::Midi::Constants::IsPitch

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 105 · function

```
bool Harmonix::Midi::Constants::IsPitch(uint8 Status)
```

AST · строки 105–105

```
105 Возвращает GetType(Status) == GPitch
```

<a id="sym-661375"></a>

## Harmonix::Midi::Constants::IsSystem

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 106 · function

```
bool Harmonix::Midi::Constants::IsSystem(uint8 Status)
```

AST · строки 106–106

```
106 Возвращает GetType(Status) == GSystem
```

<a id="sym-661376"></a>

## Harmonix::Midi::Constants::GetChannel

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 108 · function

```
uint8 Harmonix::Midi::Constants::GetChannel(uint8 Status)
```

AST · строки 108–108

```
108 Вызывает check(IsStatus(Status))
108 Вызывает check(!IsSystem(Status))
108 Возвращает Status & GChannelMask
```

<a id="sym-661377"></a>

## Harmonix::Midi::Constants::MidiTempoToBPM

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 111 · function

```
float Harmonix::Midi::Constants::MidiTempoToBPM(int32 UsPerQuarterNote)
```

AST · строки 111–111

```
111 Возвращает UsPerQuarterNote== 0 ? 0 : 60000000.0f/(float)UsPerQuarterNote
```

<a id="sym-661378"></a>

## Harmonix::Midi::Constants::BPMToMidiTempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 112 · function

```
int32 Harmonix::Midi::Constants::BPMToMidiTempo(float Bpm)
```

AST · строки 112–112

```
112 Возвращает Bpm == 0.0 ? 0 : (int32)(60000000.0f / (float)Bpm)
```

<a id="sym-661379"></a>

## Harmonix::Midi::Constants::SubdivisionToMidiTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 113 · prototype

```
int32 Harmonix::Midi::Constants::SubdivisionToMidiTicks(const EMidiClockSubdivisionQuantization Division,const FTimeSignature & TimeSignature,const int32 TicksPerQuarterNote)
```

[Разбор связанной реализации](symbols-0661.md#sym-660851)

<a id="sym-661380"></a>

## Harmonix::Midi::Constants::SubdivisionToBeats

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 114 · prototype

```
float Harmonix::Midi::Constants::SubdivisionToBeats(EMidiClockSubdivisionQuantization Subdivision,const FTimeSignature & TimeSignature)
```

[Разбор связанной реализации](symbols-0661.md#sym-660852)

<a id="sym-661381"></a>

## Harmonix::Midi::Constants::RoundToStandardBeatPrecision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 116 · prototype

```
float Harmonix::Midi::Constants::RoundToStandardBeatPrecision(float InBeat,int TimeSignatureDenominator)
```

[Разбор связанной реализации](symbols-0661.md#sym-660854)

<a id="sym-661382"></a>

## Harmonix::Midi::Constants::GetControllerName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 198 · prototype

```
FString Harmonix::Midi::Constants::GetControllerName(EControllerID ControllerId)
```

[Разбор связанной реализации](symbols-0661.md#sym-660855)

<a id="sym-661383"></a>

## Harmonix::Midi::Constants::GetControllerNames

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 199 · prototype

```
void Harmonix::Midi::Constants::GetControllerNames(TArray<FString> & Names)
```

[Разбор связанной реализации](symbols-0661.md#sym-660856)

<a id="sym-661384"></a>

## Harmonix::Midi::Constants::MakeStdMsgString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 201 · prototype

```
FString Harmonix::Midi::Constants::MakeStdMsgString(uint8 Status,uint8 Data1,uint8 Data2)
```

[Разбор связанной реализации](symbols-0661.md#sym-660860)

<a id="sym-661385"></a>

## Harmonix::Midi::Constants::GetNoteNumberFromNoteName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 211 · prototype

```
int8 Harmonix::Midi::Constants::GetNoteNumberFromNoteName(const char * InName)
```

[Разбор связанной реализации](symbols-0661.md#sym-660857)

<a id="sym-661386"></a>

## Harmonix::Midi::Constants::GetNoteNameFromNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 212 · prototype

```
const char * Harmonix::Midi::Constants::GetNoteNameFromNoteNumber(uint8 MidiNoteNumber,ENoteNameEnharmonicStyle Style=ENoteNameEnharmonicStyle::SharpAndFlat)
```

[Разбор связанной реализации](symbols-0661.md#sym-660858)

<a id="sym-661387"></a>

## Harmonix::Midi::Constants::GetNoteOctaveFromNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiConstants.h, строка 213 · prototype

```
int8 Harmonix::Midi::Constants::GetNoteOctaveFromNoteNumber(uint8 MidiNoteNumber)
```

[Разбор связанной реализации](symbols-0661.md#sym-660859)

<a id="sym-661388"></a>

## FMidiCursor::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 14 · prototype

```
UE_API void FMidiCursor::Prepare(UMidiFile * InMidiFile,int32 TrackIndex=kAllTracks,bool bResetState=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660862)

<a id="sym-661389"></a>

## FMidiCursor::Prepare

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 15 · prototype

```
UE_API void FMidiCursor::Prepare(TSharedPtr<FMidiFileData> InMidiFile,int32 TrackIndex=kAllTracks,bool bResetState=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660863)

<a id="sym-661390"></a>

## FMidiCursor::GetNextTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 17 · function

```
int32 FMidiCursor::GetNextTick() const
```

AST · строки 17–17

```
17 Возвращает NextTick
```

<a id="sym-661391"></a>

## FMidiCursor::FReceiver::OnMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 23 · function

```
void FMidiCursor::FReceiver::OnMidiMessage(int32 TrackIndex,int32 Tick,uint8 Status,uint8 Data1,uint8 Data2,bool bIsPreroll)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-661392"></a>

## FMidiCursor::FReceiver::OnPreRollNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 24 · function

```
void FMidiCursor::FReceiver::OnPreRollNoteOn(int32 TrackIndex,int32 EventTick,int32 Tick,float PreRollMs,uint8 Status,uint8 Data1,uint8 Data2)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-661393"></a>

## FMidiCursor::FReceiver::OnText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 25 · function

```
void FMidiCursor::FReceiver::OnText(int32 TrackIndex,int32 Tick,int32 TextIndex,const FString & Str,uint8 Type,bool bIsPreroll)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-661394"></a>

## FMidiCursor::FReceiver::OnTempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 26 · function

```
void FMidiCursor::FReceiver::OnTempo(int32 TrackIndex,int32 Tick,int32 Tempo,bool bIsPreroll)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-661395"></a>

## FMidiCursor::FReceiver::OnTimeSig

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 27 · function

```
void FMidiCursor::FReceiver::OnTimeSig(int32 TrackIndex,int32 Tick,int32 Numerator,int32 Denominator,bool bIsPreroll)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-661396"></a>

## FMidiCursor::FReceiver::HandleMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 28 · prototype

```
UE_API bool FMidiCursor::FReceiver::HandleMessage(int32 TrackIndex,const FMidiTrack & Track,const FMidiEvent & Event,bool bIsPreroll)
```

[Разбор связанной реализации](symbols-0661.md#sym-660871)

<a id="sym-661397"></a>

## FMidiCursor::SeekToNextTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 31 · prototype

```
UE_API void FMidiCursor::SeekToNextTick(int32 NewNextTick,int32 PrerollBars=0,FReceiver * PrerollReceiver=nullptr)
```

[Разбор связанной реализации](symbols-0661.md#sym-660864)

<a id="sym-661398"></a>

## FMidiCursor::SeekToMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 32 · prototype

```
UE_API int32 FMidiCursor::SeekToMs(float NewPositionMs,int32 PrerollBars=0,FReceiver * PrerollReceiver=nullptr)
```

[Разбор связанной реализации](symbols-0661.md#sym-660865)

<a id="sym-661399"></a>

## FMidiCursor::Process

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 34 · prototype

```
UE_API void FMidiCursor::Process(int32 FirstTickToProcess,int32 LastTickToProcess,FReceiver & Receiver)
```

[Разбор связанной реализации](symbols-0661.md#sym-660866)

<a id="sym-661400"></a>

## FMidiCursor::Preroll

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 42 · prototype

```
UE_API void FMidiCursor::Preroll(int32 FirstTickToProcess,int32 LastTickToProcess,FReceiver & Receiver)
```

[Разбор связанной реализации](symbols-0661.md#sym-660867)

Комментарий исходника

```
Preroll is like process except it filters meaningless messages that happen in the provided
span of ticks. For example:
- If the span includes both a note-on AND a note-off for the same note on the same track
those events are 'eaten' and not provided to the receiver.
- Only the last time signature and tempo in the span will be sent.
- etc.
```

<a id="sym-661401"></a>

## FMidiCursor::PassedEnd

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 44 · prototype

```
UE_API bool FMidiCursor::PassedEnd() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660869)

<a id="sym-661402"></a>

## FMidiCursor::UpdateNextTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiCursor.h, строка 47 · prototype

```
UE_API void FMidiCursor::UpdateNextTick(int32 NewNextTick)
```

[Разбор связанной реализации](symbols-0661.md#sym-660870)

<a id="sym-661403"></a>

## FMidiEvent::FMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 23 · function

```
FMidiEvent::FMidiEvent()
```

AST · строки 23–25

```
24 Инициализирует — : Tick(0)
25 Пустое тело функции.
```

<a id="sym-661404"></a>

## FMidiEvent::FMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 27 · prototype

```
UE_API FMidiEvent::FMidiEvent(int32 Tick,const FMidiMsg & InMessage)
```

[Разбор связанной реализации](symbols-0661.md#sym-660874)

<a id="sym-661405"></a>

## FMidiEvent::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 29 · function

```
bool FMidiEvent::operator ==(const FMidiEvent & Other) const
```

AST · строки 29–32

```
31 Возвращает Tick == Other.Tick && Message == Other.Message
```

<a id="sym-661406"></a>

## FMidiEvent::WriteStdMidi

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 35 · prototype

```
UE_API void FMidiEvent::WriteStdMidi(FMidiWriter & Writer,const FMidiTrack & Track) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660872)

Комментарий исходника

```
Save the event out in standard midi file format
```

<a id="sym-661407"></a>

## FMidiEvent::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 37 · prototype

```
UE_API bool FMidiEvent::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0661.md#sym-660873)

<a id="sym-661408"></a>

## FMidiEvent::GetTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 39 · function

```
int32 FMidiEvent::GetTick() const
```

AST · строки 39–39

```
39 Возвращает Tick
```

<a id="sym-661409"></a>

## FMidiEvent::IsText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 40 · function

```
bool FMidiEvent::IsText() const
```

Возвращает результат Message.IsText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает Message.IsText()
```

<a id="sym-661410"></a>

## FMidiEvent::GetMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 41 · function

```
const FMidiMsg & FMidiEvent::GetMsg() const
```

Границы Ctags · строки 41–41

```
41 Возвращает Message
```

<a id="sym-661411"></a>

## FMidiEvent::GetMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 42 · function

```
FMidiMsg & FMidiEvent::GetMsg()
```

Границы Ctags · строки 42–42

```
42 Возвращает Message
```

<a id="sym-661412"></a>

## FMidiEvent::SetMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 43 · function

```
void FMidiEvent::SetMsg(const FMidiMsg & InMessage)
```

Выполняет присваивание Message из InMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в Message значение InMessage
```

<a id="sym-661413"></a>

## FMidiEvent::operator <

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 45 · function

```
bool FMidiEvent::operator <(const FMidiEvent & rhs) const
```

Результат определяет оператор < для левого операнда Tick и правого операнда rhs.Tick.

AST · строки 45–45

```
45 Возвращает Tick < rhs.Tick
```

<a id="sym-661414"></a>

## FMidiEvent::LessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 49 · function

```
bool FMidiEvent::LessThan::operator ()(const FMidiEvent & Event,float InTick) const
```

AST · строки 49–49

```
49 Возвращает Event.GetTick() < InTick
```

<a id="sym-661415"></a>

## FMidiEvent::LessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 50 · function

```
bool FMidiEvent::LessThan::operator ()(float InTick,const FMidiEvent & Event) const
```

AST · строки 50–50

```
50 Возвращает InTick < Event.GetTick()
```

<a id="sym-661416"></a>

## FMidiEvent::LessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 51 · function

```
bool FMidiEvent::LessThan::operator ()(const FMidiEvent & EventA,const FMidiEvent & EventB) const
```

AST · строки 51–51

```
51 Возвращает EventA.GetTick() < EventB.GetTick()
```

<a id="sym-661417"></a>

## FMidiEvent::FMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiEvent.h, строка 54 · function

```
FMidiEvent::FMidiEvent(EForceInit FI)
```

AST · строки 54–58

```
55 Инициализирует — : Tick(0) , Message(FI)
57 Пустое тело функции.
```

<a id="sym-661418"></a>

## FMidiFileData::FMidiFileData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 29 · function

```
FMidiFileData::FMidiFileData()
```

AST · строки 29–31

```
30 Инициализирует — : TicksPerQuarterNote(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
31 Пустое тело функции.
```

<a id="sym-661419"></a>

## FMidiFileData::~FMidiFileData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 33 · prototype

```
FMidiFileData::~FMidiFileData()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661420"></a>

## FMidiFileData::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 35 · prototype

```
UE_API bool FMidiFileData::operator ==(const FMidiFileData & Other) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660927)

<a id="sym-661421"></a>

## FMidiFileData::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 37 · function

```
void FMidiFileData::Empty()
```

AST · строки 37–44

```
39 Вызывает MidiFileName.Empty()
40 Записывает в TicksPerQuarterNote значение Harmonix::Midi::Constants::GTicksPerQuarterNoteInt
41 Вызывает SongMaps.EmptyAllMaps()
42 Вызывает Tracks.Empty()
43 Вызывает Tracks.Emplace("Conductor")
```

<a id="sym-661422"></a>

## FMidiFileData::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 46 · function

```
bool FMidiFileData::IsEmpty() const
```

AST · строки 46–52

```
48 Возвращает MidiFileName.IsEmpty() && TicksPerQuarterNote == Harmonix::Midi::Constants::GTicksPerQuarterNoteInt && SongMaps.IsEmpty() && (Tracks.IsEmpty() || (Tracks.Num() == 1 && Tracks[0].GetNumEvents() == 1 && Tracks[0].GetName()->Compare("Conductor", ESearchCase::IgnoreCase) == 0))
```

<a id="sym-661423"></a>

## FMidiFileData::GetLastEventTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 63 · prototype

```
UE_API int32 FMidiFileData::GetLastEventTick() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660928)

<a id="sym-661424"></a>

## FMidiFileData::FindTrackIndexByName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 65 · prototype

```
UE_API int32 FMidiFileData::FindTrackIndexByName(const FString & TrackName)
```

[Разбор связанной реализации](symbols-0661.md#sym-660929)

<a id="sym-661425"></a>

## FMidiFileData::PostSerialize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 67 · prototype

```
UE_API void FMidiFileData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0661.md#sym-660930)

<a id="sym-661426"></a>

## FMidiFileData::ConformToLength

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 69 · prototype

```
UE_API bool FMidiFileData::ConformToLength(int32 NewLengthTicks)
```

[Разбор связанной реализации](symbols-0661.md#sym-660931)

<a id="sym-661427"></a>

## FMidiFileData::ConformToLengthGivenLastEventTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 70 · prototype

```
UE_API bool FMidiFileData::ConformToLengthGivenLastEventTick(int32 NewLastEventTick)
```

[Разбор связанной реализации](symbols-0661.md#sym-660932)

<a id="sym-661428"></a>

## FMidiFileData::AddTempoChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 77 · prototype

```
UE_API void FMidiFileData::AddTempoChange(int32 TrackIdx,int32 Tick,float TempoBPM)
```

[Разбор связанной реализации](symbols-0661.md#sym-660933)

Комментарий исходника

```
Adds a tempo change to the midi data at the given tick for the given track idx

asserts valid TrackIdx
```

<a id="sym-661429"></a>

## FMidiFileData::AddTimeSigChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 87 · prototype

```
UE_API void FMidiFileData::AddTimeSigChange(int32 TrackIdx,int32 Tick,int32 TimeSigNum,int32 TimeSigDenom)
```

[Разбор связанной реализации](symbols-0661.md#sym-660934)

Комментарий исходника

```
Adds a Time Signature change to the next bar boundary from the input tick for the given track

Time signature changes can only happen at the beginning of a bar
So input Tick will be rounded UP to the next bar boundary.

asserts valid TrackIdx
```

<a id="sym-661430"></a>

## FMidiFileData::ScanTracksForSongLengthChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 89 · prototype

```
UE_API void FMidiFileData::ScanTracksForSongLengthChange()
```

[Разбор связанной реализации](symbols-0661.md#sym-660935)

<a id="sym-661431"></a>

## FMidiFileData::LengthIsAPerfectSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 91 · prototype

```
UE_API bool FMidiFileData::LengthIsAPerfectSubdivision() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660936)

<a id="sym-661432"></a>

## FMidiFileData::GetSongLengthData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 94 · function

```
const FSongLengthData & FMidiFileData::GetSongLengthData() const
```

Возвращает результат SongMaps.GetSongLengthData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает SongMaps.GetSongLengthData()
```

<a id="sym-661433"></a>

## FMidiFileData::GetTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 95 · function

```
const FTempoMap & FMidiFileData::GetTempoMap() const
```

Возвращает результат SongMaps.GetTempoMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–95

```
95 Возвращает SongMaps.GetTempoMap()
```

<a id="sym-661434"></a>

## FMidiFileData::GetBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 96 · function

```
const FBeatMap & FMidiFileData::GetBeatMap() const
```

Возвращает результат SongMaps.GetBeatMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–96

```
96 Возвращает SongMaps.GetBeatMap()
```

<a id="sym-661435"></a>

## FMidiFileData::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 97 · function

```
const FBarMap & FMidiFileData::GetBarMap() const
```

Возвращает результат SongMaps.GetBarMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает SongMaps.GetBarMap()
```

<a id="sym-661436"></a>

## FMidiFileData::GetSectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 98 · function

```
const FSectionMap & FMidiFileData::GetSectionMap() const
```

Возвращает результат SongMaps.GetSectionMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает SongMaps.GetSectionMap()
```

<a id="sym-661437"></a>

## FMidiFileData::GetChordMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 99 · function

```
const FChordProgressionMap & FMidiFileData::GetChordMap() const
```

Возвращает результат SongMaps.GetChordMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–99

```
99 Возвращает SongMaps.GetChordMap()
```

<a id="sym-661438"></a>

## UMidiFile::UMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 132 · prototype

```
UE_API UMidiFile::UMidiFile()
```

[Разбор связанной реализации](symbols-0661.md#sym-660885)

<a id="sym-661439"></a>

## UMidiFile::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 137 · prototype

```
UE_API bool UMidiFile::operator ==(const UMidiFile & Other) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660886)

Комментарий исходника

```
A comparison operator. This allows for differences in members related to how
a midi file was generated/imported, but compares the underlying "renderable"
midi data.
```

<a id="sym-661440"></a>

## UMidiFile::GetAssetRegistryTags

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 139 · prototype

```
UE_API void UMidiFile::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660887)

<a id="sym-661441"></a>

## UMidiFile::PostInitProperties

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 140 · prototype

```
UE_API void UMidiFile::PostInitProperties()
```

[Разбор связанной реализации](symbols-0661.md#sym-660892)

<a id="sym-661442"></a>

## UMidiFile::LoadStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 143 · prototype

```
UE_API ELoadResult UMidiFile::LoadStdMidiFile(const FString & FilePath,int32 DesiredTicksPerQuarterNote=Harmonix::Midi::Constants::GTicksPerQuarterNoteInt,Harmonix::Midi::Constants::EMidiTextEventEncoding InTextEncoding=Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8,bool EnsureNotFailed=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660893)

Комментарий исходника

```
A method for importing a standard midi file, with the option of providing a pointer to an FSongMaps instance that will be populated during the load.
```

<a id="sym-661443"></a>

## UMidiFile::LoadStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 149 · prototype

```
UE_API ELoadResult UMidiFile::LoadStdMidiFile(void * Buffer,int32 BufferSize,const FString & FileName,int32 DesiredTicksPerQuarterNote=Harmonix::Midi::Constants::GTicksPerQuarterNoteInt,Harmonix::Midi::Constants::EMidiTextEventEncoding InTextEncoding=Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8,bool EnsureNotFailed=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660894)

Комментарий исходника

```
A method for importing a standard midi file, with the option of providing a pointer to an FSongMaps instance that will be populated during the load.
```

<a id="sym-661444"></a>

## UMidiFile::LoadStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 157 · prototype

```
UE_API ELoadResult UMidiFile::LoadStdMidiFile(TSharedPtr<FArchive> Archive,const FString & Filename,int32 DesiredTicksPerQuarterNote=Harmonix::Midi::Constants::GTicksPerQuarterNoteInt,Harmonix::Midi::Constants::EMidiTextEventEncoding InTextEncoding=Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8,bool EnsureNotFailed=true)
```

[Разбор связанной реализации](symbols-0661.md#sym-660895)

Комментарий исходника

```
A method for importing a standard midi file, with the option of providing a pointer to an FSongMaps instance that will be populated during the load.
```

<a id="sym-661445"></a>

## UMidiFile::SaveStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 165 · prototype

```
UE_API void UMidiFile::SaveStdMidiFile(const FString & FilePath) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660896)

Комментарий исходника

```
A method for exporting the midi track data to a standard midi file.
```

<a id="sym-661446"></a>

## UMidiFile::SaveStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 167 · prototype

```
UE_API void UMidiFile::SaveStdMidiFile(TSharedPtr<FArchive> Archive,const FString & Filename=FString ()) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660897)

Комментарий исходника

```
A method for exporting the midi track data to a standard midi file.
```

<a id="sym-661447"></a>

## UMidiFile::CreateFrameBasedMusicMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 170 · prototype

```
UE_API void UMidiFile::CreateFrameBasedMusicMap(UFrameBasedMusicMap * Map) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660899)

Комментарий исходника

```
** BEGIN IMusicMapSource
```

<a id="sym-661448"></a>

## UMidiFile::GatherMarkers

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 171 · prototype

```
UE_API FMarkerProviderResults UMidiFile::GatherMarkers(const UFrameBasedMusicMap * Map) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660900)

<a id="sym-661449"></a>

## UMidiFile::AddTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 174 · prototype

```
UE_API FMidiTrack * UMidiFile::AddTrack(const FString & Name)
```

[Разбор связанной реализации](symbols-0661.md#sym-660901)

<a id="sym-661450"></a>

## UMidiFile::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 176 · prototype

```
UE_API void UMidiFile::Empty()
```

[Разбор связанной реализации](symbols-0661.md#sym-660902)

<a id="sym-661451"></a>

## UMidiFile::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 177 · prototype

```
UE_API bool UMidiFile::IsEmpty() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660903)

<a id="sym-661452"></a>

## UMidiFile::SortAllTracks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 179 · prototype

```
UE_API void UMidiFile::SortAllTracks()
```

[Разбор связанной реализации](symbols-0661.md#sym-660905)

<a id="sym-661453"></a>

## UMidiFile::GetNumTracks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 181 · function

```
int32 UMidiFile::GetNumTracks() const
```

Возвращает результат TheMidiData.Tracks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает TheMidiData.Tracks.Num()
```

<a id="sym-661454"></a>

## UMidiFile::GetTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 182 · function

```
const FMidiTrack * UMidiFile::GetTrack(int32 Index) const
```

AST · строки 182–182

```
182 Возвращает &TheMidiData.Tracks[Index]
```

<a id="sym-661455"></a>

## UMidiFile::GetTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 183 · function

```
FMidiTrack * UMidiFile::GetTrack(int32 Index)
```

AST · строки 183–183

```
183 Возвращает &TheMidiData.Tracks[Index]
```

<a id="sym-661456"></a>

## UMidiFile::FindTrackByName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 184 · prototype

```
UE_API const FMidiTrack * UMidiFile::FindTrackByName(const FString & TrackName) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660906)

<a id="sym-661457"></a>

## UMidiFile::FindTrackIndexByName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 185 · prototype

```
UE_API int32 UMidiFile::FindTrackIndexByName(const FString & TrackName) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660907)

<a id="sym-661458"></a>

## UMidiFile::FindTextEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 188 · prototype

```
UE_API int32 UMidiFile::FindTextEvent(const FString & EventText,const FString * TrackName=nullptr)
```

[Разбор связанной реализации](symbols-0661.md#sym-660908)

Комментарий исходника

```
Find the text event and return the tick or -1 if not found.
```

<a id="sym-661459"></a>

## UMidiFile::FindTextEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 190 · prototype

```
UE_API int32 UMidiFile::FindTextEvent(const FString & EventText,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0661.md#sym-660909)

Комментарий исходника

```
Find the text event and return the tick or -1 if not found.
```

<a id="sym-661460"></a>

## UMidiFile::FindAllTextEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 193 · prototype

```
UE_API TArray<int32> UMidiFile::FindAllTextEvents(const FString & EventText,const FString * TrackName=nullptr)
```

[Разбор связанной реализации](symbols-0661.md#sym-660910)

Комментарий исходника

```
Find all the ticks at which the text event occurs
```

<a id="sym-661461"></a>

## UMidiFile::FindAllTextEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 194 · prototype

```
UE_API void UMidiFile::FindAllTextEvents(const FString & EventText,int32 TrackIndex,TArray<int32> OutIndexes)
```

[Разбор связанной реализации](symbols-0661.md#sym-660911)

<a id="sym-661462"></a>

## UMidiFile::GetTracks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 196 · function

```
FMidiTrackList & UMidiFile::GetTracks()
```

Границы Ctags · строки 196–196

```
196 Возвращает TheMidiData.Tracks
```

<a id="sym-661463"></a>

## UMidiFile::GetTracks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 197 · function

```
const FMidiTrackList & UMidiFile::GetTracks() const
```

Границы Ctags · строки 197–197

```
197 Возвращает TheMidiData.Tracks
```

<a id="sym-661464"></a>

## UMidiFile::BuildConductorTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 199 · prototype

```
UE_API void UMidiFile::BuildConductorTrack()
```

[Разбор связанной реализации](symbols-0661.md#sym-660904)

<a id="sym-661465"></a>

## UMidiFile::ScanTracksForSongLengthChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 205 · prototype

```
UE_API void UMidiFile::ScanTracksForSongLengthChange()
```

[Разбор связанной реализации](symbols-0661.md#sym-660912)

Комментарий исходника

```
This function must be called if any changes are made to any of the tracks of this midi file. It will 
do various internal tasks necessary to assure the midi data is consistent and "playable".
```

<a id="sym-661466"></a>

## UMidiFile::GetLastEventTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 207 · function

```
int32 UMidiFile::GetLastEventTick() const
```

Возвращает результат TheMidiData.GetLastEventTick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает TheMidiData.GetLastEventTick()
```

<a id="sym-661467"></a>

## UMidiFile::GetImportedSrcFilePath

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 214 · prototype

```
UE_API FString UMidiFile::GetImportedSrcFilePath() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660888)

<a id="sym-661468"></a>

## UMidiFile::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 221 · prototype

```
UE_API void UMidiFile::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0661.md#sym-660918)

Комментарий исходника

```
StartBar UPROPERTY callback
```

<a id="sym-661469"></a>

## UMidiFile::IsDataValid

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 226 · prototype

```
UE_API EDataValidationResult UMidiFile::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660919)

<a id="sym-661470"></a>

## UMidiFile::GetStartBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 230 · function

```
int32 UMidiFile::GetStartBar()
```

Возвращает результат TheMidiData.SongMaps.GetStartBar без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает TheMidiData.SongMaps.GetStartBar()
```

<a id="sym-661471"></a>

## UMidiFile::LengthIsAPerfectSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 239 · prototype

```
UE_API bool UMidiFile::LengthIsAPerfectSubdivision() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660913)

Комментарий исходника

```
This does a quick and dirty to check to see if the length of the midi is
on a musical subdivision. It is used primarily during asset importing, and
if it returns true the importer will do further checking to see how far off
it is, and suggest either conforming the length via QuantizeLengthToNearestPerfectSubdivision
(for "off-by-one" type small errors) or QuantizeLengthToSubdivision (when the
error is large and the user should choose a specific subdivision and direction
for conforming the file.
```

<a id="sym-661472"></a>

## UMidiFile::QuantizeLengthToNearestPerfectSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 241 · prototype

```
UE_API void UMidiFile::QuantizeLengthToNearestPerfectSubdivision(const EMidiFileQuantizeDirection Direction)
```

[Разбор связанной реализации](symbols-0661.md#sym-660914)

<a id="sym-661473"></a>

## UMidiFile::QuantizeLengthToSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 243 · prototype

```
UE_API void UMidiFile::QuantizeLengthToSubdivision(const EMidiFileQuantizeDirection Direction,const EMidiClockSubdivisionQuantization Subdivision)
```

[Разбор связанной реализации](symbols-0661.md#sym-660915)

<a id="sym-661474"></a>

## UMidiFile::ConformToLength

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 245 · prototype

```
UE_API bool UMidiFile::ConformToLength(int32 NewLengthTicks)
```

[Разбор связанной реализации](symbols-0661.md#sym-660916)

<a id="sym-661475"></a>

## UMidiFile::ConformToLengthGivenLastEventTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 247 · prototype

```
UE_API bool UMidiFile::ConformToLengthGivenLastEventTick(int32 NewLastEventTick)
```

[Разбор связанной реализации](symbols-0661.md#sym-660917)

<a id="sym-661476"></a>

## UMidiFile::GetSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 249 · function

```
const FSongMaps * UMidiFile::GetSongMaps() const
```

Применяет унарный оператор & к TheMidiData.SongMaps и возвращает результат.

AST · строки 249–249

```
249 Возвращает &TheMidiData.SongMaps
```

<a id="sym-661477"></a>

## UMidiFile::GetSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 250 · function

```
FSongMaps * UMidiFile::GetSongMaps()
```

Применяет унарный оператор & к TheMidiData.SongMaps и возвращает результат.

AST · строки 250–250

```
250 Возвращает &TheMidiData.SongMaps
```

<a id="sym-661478"></a>

## UMidiFile::GetOrCreateRenderableCopy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 252 · prototype

```
UE_API TSharedPtr<FMidiFileData> UMidiFile::GetOrCreateRenderableCopy()
```

[Разбор связанной реализации](symbols-0661.md#sym-660889)

<a id="sym-661479"></a>

## UMidiFile::CreateProxyData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 255 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UMidiFile::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0661.md#sym-660890)

Комментарий исходника

```
IAudioProxyDataFactory
```

<a id="sym-661480"></a>

## UMidiFile::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 258 · prototype

```
UE_API void UMidiFile::BeginDestroy()
```

[Разбор связанной реализации](symbols-0661.md#sym-660891)

Комментарий исходника

```
UObject
```

<a id="sym-661481"></a>

## FMidiFileProxy::IMPL_AUDIOPROXY_CLASS

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 270 · prototype

```
FMidiFileProxy::IMPL_AUDIOPROXY_CLASS(FMidiFileProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-661482"></a>

## FMidiFileProxy::FMidiFileProxy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 272 · function

```
FMidiFileProxy::FMidiFileProxy(TSharedPtr<FMidiFileData> & Data)
```

AST · строки 272–274

```
273 Инициализирует — : MidiFileDataPtr(Data)
274 Пустое тело функции.
```

<a id="sym-661483"></a>

## FMidiFileProxy::GetMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiFile.h, строка 276 · function

```
TSharedPtr<FMidiFileData> FMidiFileProxy::GetMidiFile()
```

AST · строки 276–279

```
278 Возвращает MidiFileDataPtr
```

<a id="sym-661484"></a>

## FMidiMsg::CreateNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 35 · prototype

```
UE_API FMidiMsg FMidiMsg::CreateNoteOn(int32 Channel,int32 Note,int32 Velocity)
```

[Разбор связанной реализации](symbols-0661.md#sym-660937)

<a id="sym-661485"></a>

## FMidiMsg::CreateNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 36 · prototype

```
UE_API FMidiMsg FMidiMsg::CreateNoteOff(int32 Channel,int32 Note)
```

[Разбор связанной реализации](symbols-0661.md#sym-660938)

<a id="sym-661486"></a>

## FMidiMsg::CreateControlChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 37 · prototype

```
UE_API FMidiMsg FMidiMsg::CreateControlChange(uint8 Channel,uint8 ControlNumber,uint8 Value)
```

[Разбор связанной реализации](symbols-0661.md#sym-660939)

<a id="sym-661487"></a>

## FMidiMsg::CreateText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 38 · prototype

```
UE_API FMidiMsg FMidiMsg::CreateText(uint16 InTextIndex,uint8 InTextType)
```

[Разбор связанной реализации](symbols-0661.md#sym-660940)

<a id="sym-661488"></a>

## FMidiMsg::GetPitchBendFromData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 39 · prototype

```
UE_API float FMidiMsg::GetPitchBendFromData(int8 Data1,int8 Data2)
```

[Разбор связанной реализации](symbols-0661.md#sym-660941)

<a id="sym-661489"></a>

## FMidiMsg::MsgType

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 41 · function

```
EType FMidiMsg::MsgType() const
```

AST · строки 41–41

```
41 Возвращает Type
```

<a id="sym-661490"></a>

## FMidiMsg::IsStd

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 42 · function

```
bool FMidiMsg::IsStd() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Std.

AST · строки 42–42

```
42 Возвращает Type == EType::Std
```

<a id="sym-661491"></a>

## FMidiMsg::IsRuntime

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 43 · function

```
bool FMidiMsg::IsRuntime() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Runtime.

AST · строки 43–43

```
43 Возвращает Type == EType::Runtime
```

<a id="sym-661492"></a>

## FMidiMsg::IsText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 44 · function

```
bool FMidiMsg::IsText() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Text.

AST · строки 44–44

```
44 Возвращает Type == EType::Text
```

<a id="sym-661493"></a>

## FMidiMsg::IsNoteMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 45 · function

```
bool FMidiMsg::IsNoteMessage() const
```

AST · строки 45–45

```
45 Возвращает IsNoteOn() || IsNoteOff() || IsAllNotesOff() || IsAllNotesKill()
```

<a id="sym-661494"></a>

## FMidiMsg::IsNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 46 · function

```
bool FMidiMsg::IsNoteOn() const
```

AST · строки 46–46

```
46 Возвращает Type == EType::Std && Harmonix::Midi::Constants::IsNoteOn(Status)
```

<a id="sym-661495"></a>

## FMidiMsg::IsNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 47 · function

```
bool FMidiMsg::IsNoteOff() const
```

AST · строки 47–50

```
49 Возвращает Type == EType::Std && (Harmonix::Midi::Constants::IsNoteOff(Status) || (Harmonix::Midi::Constants::IsNoteOn(Status) && Data2 == 0))
```

<a id="sym-661496"></a>

## FMidiMsg::IsAllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 51 · function

```
bool FMidiMsg::IsAllNotesOff() const
```

AST · строки 51–51

```
51 Возвращает Type == EType::Runtime && Status == Harmonix::Midi::Constants::GRuntimeAllNotesOffStatus
```

<a id="sym-661497"></a>

## FMidiMsg::IsAllNotesKill

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 52 · function

```
bool FMidiMsg::IsAllNotesKill() const
```

AST · строки 52–52

```
52 Возвращает Type == EType::Runtime && Status == Harmonix::Midi::Constants::GRuntimeAllNotesKillStatus
```

<a id="sym-661498"></a>

## FMidiMsg::IsControlChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 53 · function

```
bool FMidiMsg::IsControlChange() const
```

AST · строки 53–53

```
53 Возвращает IsStd() && Harmonix::Midi::Constants::IsControl(Status)
```

<a id="sym-661499"></a>

## FMidiMsg::IsTempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 54 · function

```
bool FMidiMsg::IsTempo() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Tempo.

AST · строки 54–54

```
54 Возвращает Type == EType::Tempo
```

<a id="sym-661500"></a>

## FMidiMsg::IsTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 55 · function

```
bool FMidiMsg::IsTimeSignature() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::TimeSig.

AST · строки 55–55

```
55 Возвращает Type == EType::TimeSig
```

<a id="sym-661501"></a>

## FMidiMsg::IsLyric

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 56 · function

```
bool FMidiMsg::IsLyric() const
```

AST · строки 56–56

```
56 Возвращает Type == EType::Text && TextType == Harmonix::Midi::Constants::GMeta_Lyric
```

<a id="sym-661502"></a>

## FMidiMsg::IsSystemMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 57 · function

```
bool FMidiMsg::IsSystemMessage() const
```

AST · строки 57–57

```
57 Возвращает Type == EType::Std && Harmonix::Midi::Constants::IsSystem(Status)
```

<a id="sym-661503"></a>

## FMidiMsg::FMidiMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 60 · prototype

```
UE_API FMidiMsg::FMidiMsg(uint8 InStatus,uint8 InData1,uint8 InData2)
```

[Разбор связанной реализации](symbols-0661.md#sym-660943)

Комментарий исходника

```
Construct a standard (std) midi message
```

<a id="sym-661504"></a>

## FMidiMsg::GetStdStatus

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 61 · function

```
uint8 FMidiMsg::GetStdStatus() const
```

AST · строки 61–61

```
61 Вызывает check(Type == EType::Std)
61 Возвращает Status
```

<a id="sym-661505"></a>

## FMidiMsg::GetStdData1

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 62 · function

```
uint8 FMidiMsg::GetStdData1() const
```

AST · строки 62–62

```
62 Вызывает check(Type == EType::Std)
62 Возвращает Data1
```

<a id="sym-661506"></a>

## FMidiMsg::GetStdData2

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 63 · function

```
uint8 FMidiMsg::GetStdData2() const
```

AST · строки 63–63

```
63 Вызывает check(Type == EType::Std)
63 Возвращает Data2
```

<a id="sym-661507"></a>

## FMidiMsg::GetStdChannel

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 64 · function

```
uint8 FMidiMsg::GetStdChannel() const
```

AST · строки 64–64

```
64 Вызывает check(Type == EType::Std)
64 Возвращает Harmonix::Midi::Constants::GetChannel(Status)
```

<a id="sym-661508"></a>

## FMidiMsg::GetStdStatusType

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 65 · function

```
uint8 FMidiMsg::GetStdStatusType() const
```

AST · строки 65–65

```
65 Вызывает check(Type == EType::Std)
65 Возвращает Harmonix::Midi::Constants::GetType(Status)
```

<a id="sym-661509"></a>

## FMidiMsg::GetPitchBendFromData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 66 · prototype

```
UE_API float FMidiMsg::GetPitchBendFromData() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660942)

<a id="sym-661510"></a>

## FMidiMsg::FMidiMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 69 · prototype

```
UE_API FMidiMsg::FMidiMsg(int32 MicrosecPerQuarterNote)
```

[Разбор связанной реализации](symbols-0661.md#sym-660944)

Комментарий исходника

```
Construct a midi tempo message
```

<a id="sym-661511"></a>

## FMidiMsg::GetMicrosecPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 70 · function

```
int32 FMidiMsg::GetMicrosecPerQuarterNote() const
```

AST · строки 70–74

```
72 Вызывает check(Type == EType::Tempo)
73 Возвращает int32((uint32)MicsPerQuarterNoteH << 16 | (uint32)MicsPerQuarterNoteL)
```

<a id="sym-661512"></a>

## FMidiMsg::FMidiMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 77 · prototype

```
UE_API FMidiMsg::FMidiMsg(uint8 Numerator,uint8 Denominator)
```

[Разбор связанной реализации](symbols-0661.md#sym-660945)

Комментарий исходника

```
Construct a midi time signature message
```

<a id="sym-661513"></a>

## FMidiMsg::GetTimeSigNumerator

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 78 · function

```
uint8 FMidiMsg::GetTimeSigNumerator() const
```

AST · строки 78–78

```
78 Вызывает check(Type == EType::TimeSig)
78 Возвращает Numerator
```

<a id="sym-661514"></a>

## FMidiMsg::GetTimeSigDenominator

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 79 · function

```
uint8 FMidiMsg::GetTimeSigDenominator() const
```

AST · строки 79–79

```
79 Вызывает check(Type == EType::TimeSig)
79 Возвращает Denominator
```

<a id="sym-661515"></a>

## FMidiMsg::GetTextIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 83 · function

```
uint16 FMidiMsg::GetTextIndex() const
```

AST · строки 83–83

```
83 Вызывает check(Type == EType::Text)
83 Возвращает TextIndex
```

<a id="sym-661516"></a>

## FMidiMsg::GetTextType

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 84 · function

```
uint8 FMidiMsg::GetTextType() const
```

AST · строки 84–84

```
84 Вызывает check(Type == EType::Text)
84 Возвращает TextType
```

<a id="sym-661517"></a>

## FMidiMsg::SetNoteOnVelocity

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 86 · prototype

```
UE_API void FMidiMsg::SetNoteOnVelocity(uint8 Velocity)
```

[Разбор связанной реализации](symbols-0661.md#sym-660946)

<a id="sym-661518"></a>

## FMidiMsg::WriteStdMidi

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 88 · prototype

```
UE_API void FMidiMsg::WriteStdMidi(int32 Tick,FMidiWriter & writer,const FMidiTrack & track) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660947)

<a id="sym-661519"></a>

## FMidiMsg::ToString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 90 · prototype

```
UE_API FString FMidiMsg::ToString(const FMidiMsg & Message,const FMidiTrack * Track=nullptr)
```

[Разбор связанной реализации](symbols-0661.md#sym-660948)

<a id="sym-661520"></a>

## FMidiMsg::Serialize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 92 · prototype

```
UE_API bool FMidiMsg::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0661.md#sym-660949)

<a id="sym-661521"></a>

## FMidiMsg::FMidiMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 94 · function

```
FMidiMsg::FMidiMsg(EForceInit)
```

AST · строки 94–100

```
95 Инициализирует — : Type(EType::Std) , Status(0) , Data1(0) , Data2(0)
99 Пустое тело функции.
```

<a id="sym-661522"></a>

## FMidiMsg::CreateAllNotesOff

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 103 · function

```
FMidiMsg FMidiMsg::CreateAllNotesOff()
```

AST · строки 103–109

```
105 Объявляет — FMidiMsg NewMsg;
106 Записывает в NewMsg.Type значение EType::Runtime
107 Записывает в NewMsg.Status значение Harmonix::Midi::Constants::GRuntimeAllNotesOffStatus
108 Возвращает NewMsg
```

<a id="sym-661523"></a>

## FMidiMsg::CreateAllNotesKill

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 110 · function

```
FMidiMsg FMidiMsg::CreateAllNotesKill()
```

AST · строки 110–116

```
112 Объявляет — FMidiMsg NewMsg;
113 Записывает в NewMsg.Type значение EType::Runtime
114 Записывает в NewMsg.Status значение Harmonix::Midi::Constants::GRuntimeAllNotesKillStatus
115 Возвращает NewMsg
```

<a id="sym-661524"></a>

## FMidiMsg::FMidiMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 118 · function

```
FMidiMsg::FMidiMsg()
```

AST · строки 118–123

```
119 Инициализирует — : Type(EType::Std) , Status(0) , Data1(0) , Data2(0)
123 Пустое тело функции.
```

<a id="sym-661525"></a>

## FMidiMsg::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 125 · function

```
bool FMidiMsg::operator ==(const FMidiMsg & Other) const
```

AST · строки 125–128

```
127 Возвращает Type == Other.Type && Status == Other.Status && Data1 == Other.Data1 && Data2 == Other.Data2
```

<a id="sym-661526"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiMsg.h, строка 130 · function

```
uint32 GetTypeHash(const FMidiMsg & InMidiMsg)
```

AST · строки 130–135

```
132 Возвращает HashCombineFast( HashCombineFast(GetTypeHash(InMidiMsg.Type), GetTypeHash(InMidiMsg.Status)), HashCombineFast(GetTypeHash(InMidiMsg.Data1), GetTypeHash(InMidiMsg.Data2)))
```

<a id="sym-661527"></a>

## IMidiReader::~IMidiReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 23 · prototype

```
IMidiReader::~IMidiReader()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661528"></a>

## IMidiReader::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 25 · prototype

```
const TSharedPtr<FBarMap> IMidiReader::GetBarMap() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661529"></a>

## IMidiReader::GetCurrentTrackName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 26 · prototype

```
const FString & IMidiReader::GetCurrentTrackName() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661530"></a>

## IMidiReader::GetCurrentTrackIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 27 · prototype

```
int32 IMidiReader::GetCurrentTrackIndex() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661531"></a>

## IMidiReader::GetFilename

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 28 · prototype

```
const FString & IMidiReader::GetFilename() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661532"></a>

## IMidiReader::GetLastTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 29 · prototype

```
int32 IMidiReader::GetLastTick() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661533"></a>

## IMidiReader::SkipCurrentTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 31 · prototype

```
void IMidiReader::SkipCurrentTrack()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661534"></a>

## IMidiReader::IsFailed

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 32 · prototype

```
bool IMidiReader::IsFailed() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661535"></a>

## FStdMidiFileReader::FStdMidiFileReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 46 · prototype

```
FStdMidiFileReader::FStdMidiFileReader(TSharedPtr<FArchive> Archive,const FString & InFilename,IMidiReceiver * InReceiver,int32 TicksPerQuarterNote=Harmonix::Midi::Constants::GTicksPerQuarterNoteInt,Harmonix::Midi::Constants::EMidiTextEventEncoding InTextEncoding=Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8)
```

[Разбор связанной реализации](symbols-0661.md#sym-660962)

<a id="sym-661536"></a>

## FStdMidiFileReader::FStdMidiFileReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 52 · prototype

```
FStdMidiFileReader::FStdMidiFileReader(const FString & FilePath,IMidiReceiver * Receiver,int32 TicksPerQuarterNote=Harmonix::Midi::Constants::GTicksPerQuarterNoteInt,Harmonix::Midi::Constants::EMidiTextEventEncoding InTextEncoding=Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8)
```

[Разбор связанной реализации](symbols-0661.md#sym-660961)

<a id="sym-661537"></a>

## FStdMidiFileReader::FStdMidiFileReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 57 · prototype

```
FStdMidiFileReader::FStdMidiFileReader(void * Buffer,int32 BufferSize,const FString & FileName,IMidiReceiver * Receiver,int32 TicksPerQuarterNote=Harmonix::Midi::Constants::GTicksPerQuarterNoteInt,Harmonix::Midi::Constants::EMidiTextEventEncoding InTextEncoding=Harmonix::Midi::Constants::EMidiTextEventEncoding::UTF8)
```

[Разбор связанной реализации](symbols-0661.md#sym-660960)

<a id="sym-661538"></a>

## FStdMidiFileReader::~FStdMidiFileReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 65 · prototype

```
FStdMidiFileReader::~FStdMidiFileReader()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661539"></a>

## FStdMidiFileReader::ReadAllTracks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 67 · prototype

```
void FStdMidiFileReader::ReadAllTracks()
```

[Разбор связанной реализации](symbols-0661.md#sym-660963)

<a id="sym-661540"></a>

## FStdMidiFileReader::ReadSomeEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 68 · prototype

```
bool FStdMidiFileReader::ReadSomeEvents(int32 NumEvents)
```

[Разбор связанной реализации](symbols-0661.md#sym-660964)

<a id="sym-661541"></a>

## FStdMidiFileReader::ReadTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 69 · prototype

```
bool FStdMidiFileReader::ReadTrack()
```

[Разбор связанной реализации](symbols-0661.md#sym-660965)

<a id="sym-661542"></a>

## FStdMidiFileReader::ReadEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 70 · prototype

```
bool FStdMidiFileReader::ReadEvents(int32 Count)
```

[Разбор связанной реализации](symbols-0661.md#sym-660966)

<a id="sym-661543"></a>

## FStdMidiFileReader::SkipCurrentTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 71 · prototype

```
void FStdMidiFileReader::SkipCurrentTrack()
```

[Разбор связанной реализации](symbols-0661.md#sym-660967)

<a id="sym-661544"></a>

## FStdMidiFileReader::GetFilename

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 74 · function

```
const FString & FStdMidiFileReader::GetFilename() const
```

Границы Ctags · строки 74–74

```
74 Возвращает Filename
```

<a id="sym-661545"></a>

## FStdMidiFileReader::GetCurrentTrackIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 75 · function

```
int32 FStdMidiFileReader::GetCurrentTrackIndex() const
```

AST · строки 75–75

```
75 Возвращает CurrentTrackIndex
```

<a id="sym-661546"></a>

## FStdMidiFileReader::GetCurrentTrackName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 76 · function

```
const FString & FStdMidiFileReader::GetCurrentTrackName() const
```

Границы Ctags · строки 76–76

```
76 Возвращает CurrentTrackName
```

<a id="sym-661547"></a>

## FStdMidiFileReader::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 77 · function

```
const TSharedPtr<FBarMap> FStdMidiFileReader::GetBarMap() const
```

AST · строки 77–77

```
77 Возвращает BarMap
```

<a id="sym-661548"></a>

## FStdMidiFileReader::GetLastTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 79 · function

```
int32 FStdMidiFileReader::GetLastTick() const
```

AST · строки 79–79

```
79 Возвращает LastTick
```

<a id="sym-661549"></a>

## FStdMidiFileReader::IsFailed

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 81 · function

```
bool FStdMidiFileReader::IsFailed() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Failed.

AST · строки 81–81

```
81 Возвращает State == EState::Failed
```

<a id="sym-661550"></a>

## FStdMidiFileReader::Init

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 84 · prototype

```
void FStdMidiFileReader::Init()
```

[Разбор связанной реализации](symbols-0661.md#sym-660968)

<a id="sym-661551"></a>

## FStdMidiFileReader::ReadNextEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 85 · prototype

```
void FStdMidiFileReader::ReadNextEvent()
```

[Разбор связанной реализации](symbols-0661.md#sym-660969)

<a id="sym-661552"></a>

## FStdMidiFileReader::ReadNextEventImpl

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 86 · prototype

```
void FStdMidiFileReader::ReadNextEventImpl()
```

[Разбор связанной реализации](symbols-0661.md#sym-660970)

<a id="sym-661553"></a>

## FStdMidiFileReader::ReadFileHeader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 88 · prototype

```
void FStdMidiFileReader::ReadFileHeader()
```

[Разбор связанной реализации](symbols-0661.md#sym-660971)

<a id="sym-661554"></a>

## FStdMidiFileReader::ReadTrackHeader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 89 · prototype

```
void FStdMidiFileReader::ReadTrackHeader()
```

[Разбор связанной реализации](symbols-0661.md#sym-660972)

<a id="sym-661555"></a>

## FStdMidiFileReader::ReadEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 90 · prototype

```
void FStdMidiFileReader::ReadEvent()
```

[Разбор связанной реализации](symbols-0661.md#sym-660973)

<a id="sym-661556"></a>

## FStdMidiFileReader::ReadMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 91 · prototype

```
void FStdMidiFileReader::ReadMidiEvent(int32 Tick,uint8 Status,uint8 Data1)
```

[Разбор связанной реализации](symbols-0661.md#sym-660974)

<a id="sym-661557"></a>

## FStdMidiFileReader::ReadSystemEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 92 · prototype

```
void FStdMidiFileReader::ReadSystemEvent(int32 Tick,uint8 Status)
```

[Разбор связанной реализации](symbols-0661.md#sym-660975)

<a id="sym-661558"></a>

## FStdMidiFileReader::ReadMetaEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 93 · prototype

```
void FStdMidiFileReader::ReadMetaEvent(int32 Tick,uint8 Type)
```

[Разбор связанной реализации](symbols-0661.md#sym-660976)

<a id="sym-661559"></a>

## FStdMidiFileReader::ReadText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 94 · prototype

```
FString FStdMidiFileReader::ReadText(int32 Length)
```

[Разбор связанной реализации](symbols-0661.md#sym-660977)

<a id="sym-661560"></a>

## FStdMidiFileReader::QueueChannelMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 97 · prototype

```
void FStdMidiFileReader::QueueChannelMsg(int32 Tick,uint8 Status,uint8 Data1,uint8 Data2)
```

[Разбор связанной реализации](symbols-0661.md#sym-660978)

Комментарий исходника

```
functions for sorting the midi before sending it out to the receivers
```

<a id="sym-661561"></a>

## FStdMidiFileReader::ProcessMidiList

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 98 · prototype

```
void FStdMidiFileReader::ProcessMidiList()
```

[Разбор связанной реализации](symbols-0661.md#sym-660979)

<a id="sym-661562"></a>

## FStdMidiFileReader::FailIfReadPositionIsPastTrackEnd

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 99 · prototype

```
bool FStdMidiFileReader::FailIfReadPositionIsPastTrackEnd()
```

[Разбор связанной реализации](symbols-0661.md#sym-660980)

<a id="sym-661563"></a>

## FStdMidiFileReader::FailIfBytesNotAvailableInTrackData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 100 · prototype

```
bool FStdMidiFileReader::FailIfBytesNotAvailableInTrackData(int64 NumBytes)
```

[Разбор связанной реализации](symbols-0661.md#sym-660981)

<a id="sym-661564"></a>

## FStdMidiFileReader::RawMidiLess::MidiRank

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 154 · function

```
int32 FStdMidiFileReader::RawMidiLess::MidiRank(uint8 Status) const
```

AST · строки 154–168

```
156 Объявляет — using namespace Harmonix::Midi::Constants;
157 Выбор ветви — switch (Status & GMessageTypeMask)
159   Ветка GNoteOff
159     Возвращает 1
160   Ветка GControl
160     Возвращает 2
161   Ветка GProgram
161     Возвращает 3
162   Ветка GChanPres
162     Возвращает 4
163   Ветка GPitch
163     Возвращает 5
164   Ветка GPolyPres
164     Возвращает 6
165   Ветка GNoteOn
165     Возвращает 7
166   Ветка default
166     Возвращает 8
```

<a id="sym-661565"></a>

## FStdMidiFileReader::RawMidiLess::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReader.h, строка 169 · function

```
bool FStdMidiFileReader::RawMidiLess::operator ()(const FStdMidiFileReader::FRawMidiMsg & lhs,const FStdMidiFileReader::FRawMidiMsg & rhs) const
```

AST · строки 169–172

```
171 Возвращает MidiRank(lhs.Status) < MidiRank(rhs.Status)
```

<a id="sym-661566"></a>

## IMidiReceiver::~IMidiReceiver

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 26 · prototype

```
IMidiReceiver::~IMidiReceiver()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661567"></a>

## IMidiReceiver::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 29 · prototype

```
bool IMidiReceiver::Reset()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661568"></a>

## IMidiReceiver::SetNumTracks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 32 · function

```
bool IMidiReceiver::SetNumTracks(int32 Num)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-661569"></a>

## IMidiReceiver::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 35 · function

```
bool IMidiReceiver::Finalize(int32 InLastFileTick)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-661570"></a>

## IMidiReceiver::OnNewTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 37 · prototype

```
bool IMidiReceiver::OnNewTrack(int32 NewTrackIndex)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661571"></a>

## IMidiReceiver::OnEndOfTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 38 · prototype

```
bool IMidiReceiver::OnEndOfTrack(int32 LastTick)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661572"></a>

## IMidiReceiver::OnAllTracksRead

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 39 · prototype

```
bool IMidiReceiver::OnAllTracksRead()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661573"></a>

## IMidiReceiver::OnMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 42 · prototype

```
bool IMidiReceiver::OnMidiMessage(int32 Tick,uint8 Status,uint8 Data1,uint8 Data2)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661574"></a>

## IMidiReceiver::OnText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 48 · prototype

```
bool IMidiReceiver::OnText(int32 Tick,const FString & Str,uint8 Type)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661575"></a>

## IMidiReceiver::OnTempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 54 · function

```
bool IMidiReceiver::OnTempo(int32 Tick,int32 Tempo)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-661576"></a>

## IMidiReceiver::OnTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 59 · function

```
bool IMidiReceiver::OnTimeSignature(int32 Tick,int32 Numerator,int32 Denominator,bool FailOnError=true)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-661577"></a>

## IMidiReceiver::SetMidiReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 67 · function

```
void IMidiReceiver::SetMidiReader(IMidiReader * InReader)
```

Выполняет присваивание Reader из InReader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в Reader значение InReader
```

<a id="sym-661578"></a>

## IMidiReceiver::SkipCurrentTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 70 · prototype

```
void IMidiReceiver::SkipCurrentTrack()
```

[Разбор связанной реализации](symbols-0661.md#sym-660982)

Комментарий исходника

```
Tells the reader to Skip the rest of this track and go to the next one
```

<a id="sym-661579"></a>

## IMidiReceiver::GetReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 72 · function

```
const IMidiReader * IMidiReceiver::GetReader() const
```

AST · строки 72–72

```
72 Возвращает Reader
```

<a id="sym-661580"></a>

## FMidiReceiverList::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 91 · function

```
bool FMidiReceiverList::Reset()
```

AST · строки 91–96

```
93 Объявляет — bool Result = true;
94 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->Reset(); })
95 Возвращает Result
```

<a id="sym-661581"></a>

## FMidiReceiverList::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 98 · function

```
bool FMidiReceiverList::Finalize(int32 LastFileTick)
```

AST · строки 98–103

```
100 Объявляет — bool Result = true;
101 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->Finalize(LastFileTick); })
102 Возвращает Result
```

<a id="sym-661582"></a>

## FMidiReceiverList::OnNewTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 105 · function

```
bool FMidiReceiverList::OnNewTrack(int32 NewTrackIndex)
```

AST · строки 105–110

```
107 Объявляет — bool Result = true;
108 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->OnNewTrack(NewTrackIndex); })
109 Возвращает Result
```

<a id="sym-661583"></a>

## FMidiReceiverList::OnEndOfTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 112 · function

```
bool FMidiReceiverList::OnEndOfTrack(int32 LastTick)
```

AST · строки 112–117

```
114 Объявляет — bool Result = true;
115 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->OnEndOfTrack(LastTick); })
116 Возвращает Result
```

<a id="sym-661584"></a>

## FMidiReceiverList::OnAllTracksRead

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 119 · function

```
bool FMidiReceiverList::OnAllTracksRead()
```

AST · строки 119–124

```
121 Объявляет — bool Result = true;
122 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->OnAllTracksRead(); })
123 Возвращает Result
```

<a id="sym-661585"></a>

## FMidiReceiverList::OnMidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 126 · function

```
bool FMidiReceiverList::OnMidiMessage(int32 Tick,uint8 Status,uint8 Data1,uint8 Data2)
```

AST · строки 126–131

```
128 Объявляет — bool Result = true;
129 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->OnMidiMessage(Tick, Status, Data1, Data2); })
130 Возвращает Result
```

<a id="sym-661586"></a>

## FMidiReceiverList::OnText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 133 · function

```
bool FMidiReceiverList::OnText(int32 Tick,const FString & Str,uint8 Type)
```

AST · строки 133–138

```
135 Объявляет — bool Result = true;
136 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->OnText(Tick, Str, Type); })
137 Возвращает Result
```

<a id="sym-661587"></a>

## FMidiReceiverList::OnTempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 140 · function

```
bool FMidiReceiverList::OnTempo(int32 Tick,int32 Tempo)
```

AST · строки 140–145

```
142 Объявляет — bool Result = true;
143 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->OnTempo(Tick, Tempo); })
144 Возвращает Result
```

<a id="sym-661588"></a>

## FMidiReceiverList::OnTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 147 · function

```
bool FMidiReceiverList::OnTimeSignature(int32 Tick,int32 Numerator,int32 Denominator,bool FailOnError=true)
```

AST · строки 147–152

```
149 Объявляет — bool Result = true;
150 Вызывает _FOR_EACH_MIDI_RECEIVER({ Result = recvr->OnTimeSignature(Tick, Numerator, Denominator, FailOnError); })
151 Возвращает Result
```

<a id="sym-661589"></a>

## FMidiReceiverList::SetMidiReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 154 · function

```
void FMidiReceiverList::SetMidiReader(IMidiReader * InReader)
```

AST · строки 154–159

```
156 Вызывает IMidiReceiver::SetMidiReader(InReader)
157 Объявляет — bool Result = true;
158 Вызывает _FOR_EACH_MIDI_RECEIVER({ recvr->SetMidiReader(InReader); })
```

<a id="sym-661590"></a>

## FMidiReceiverList::Add

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 161 · function

```
void FMidiReceiverList::Add(IMidiReceiver * recvr)
```

Передаёт управление ReceiverList.Add с аргументами recvr. Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает ReceiverList.Add(recvr)
```

<a id="sym-661591"></a>

## FMidiReceiverList::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 163 · function

```
void FMidiReceiverList::Empty()
```

Передаёт управление ReceiverList.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает ReceiverList.Empty()
```

<a id="sym-661592"></a>

## FMidiReceiverList::Num

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiReceiver.h, строка 165 · function

```
int32 FMidiReceiverList::Num()
```

Возвращает результат ReceiverList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает ReceiverList.Num()
```

<a id="sym-661593"></a>

## FMidiSongPos::SetByTime

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 78 · prototype

```
UE_API void FMidiSongPos::SetByTime(float InElapsedMs,float Bpm,int32 TimeSigNum=4,int32 TimeSigDenom=4,int32 StartBar=1)
```

[Разбор связанной реализации](symbols-0661.md#sym-660991)

Комментарий исходника

```
This version is for use when song maps are unavailable. StartBar can be used if you know the content
has, or will have, etc. a pickup or count-in. So for example...
If tempo = 60 bpm, time signature = 4/4, and StartBar = -1 (two bars or count-in, bars -1 and 0), then...
InElapsedMs = 0000.0 --> Seconds = -8, ElapsedBars = 0.00, MusicPosition.Bar = -1, MusicPosition.Beat = 1
InElapsedMs = 1000.0 --> Seconds = -7, ElapsedBars = 0.25, MusicPosition.Bar = -1, MusicPosition.Beat = 2
InElapsedMs = 2000.0 --> Seconds = -6, ElapsedBars = 0.50, MusicPosition.Bar = -1, MusicPosition.Beat = 3
InElapsedMs = 3000.0 --> Seconds = -5, ElapsedBars = 0.75, MusicPosition.Bar = -1, MusicPosition.Beat = 4
InElapsedMs = 4000.0 --> Seconds = -4, ElapsedBars = 1.00, MusicPosition.Bar =  0, MusicPosition.Beat = 1
InElapsedMs = 5000.0 --> Seconds = -3, ElapsedBars = 1.25, MusicPosition.Bar =  0, MusicPosition.Beat = 2
InElapsedMs = 6000.0 --> Seconds = -2, ElapsedBars = 1.50, MusicPosition.Bar =  0, MusicPosition.Beat = 3
InElapsedMs = 7000.0 --> Seconds = -1, ElapsedBars = 1.75, MusicPosition.Bar =  0, MusicPosition.Beat = 4
InElapsedMs = 8000.0 --> Seconds =  0, ElapsedBars = 2.00, MusicPosition.Bar =  1, MusicPosition.Beat = 1
etc.
```

<a id="sym-661594"></a>

## FMidiSongPos::SetByTime

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 80 · prototype

```
UE_API void FMidiSongPos::SetByTime(float InElapsedMs,const ISongMapEvaluator & Map)
```

[Разбор связанной реализации](symbols-0661.md#sym-660992)

<a id="sym-661595"></a>

## FMidiSongPos::SetByTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 84 · prototype

```
UE_API void FMidiSongPos::SetByTick(float Tick,const ISongMapEvaluator & Map)
```

[Разбор связанной реализации](symbols-0661.md#sym-660993)

Комментарий исходника

```
Low-level version for midi players / parsers that use the low-level
"midi tick system" for advancing song position.
```

<a id="sym-661596"></a>

## FMidiSongPos::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 86 · function

```
void FMidiSongPos::Reset()
```

AST · строки 86–99

```
88 Записывает в SecondsFromBarOne значение 0.0f
89 Записывает в SecondsIncludingCountIn значение 0.0f
90 Записывает в TimeSigNumerator значение 0
91 Записывает в TimeSigDenominator значение 0
92 Записывает в Tempo значение 0.0f
93 Вызывает Timestamp.Reset()
94 Записывает в BarsIncludingCountIn значение 0.0f
95 Записывает в BeatsIncludingCountIn значение 0.0f
96 Записывает в BeatType значение EMusicalBeatType::Normal
97 Записывает в CurrentSongSection значение FSongSection()
98 Записывает в IsSet значение false
```

<a id="sym-661597"></a>

## FMidiSongPos::GetBeatsPerMinute

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 102 · prototype

```
UE_API float FMidiSongPos::GetBeatsPerMinute() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660990)

Комментарий исходника

```
Tempo converted from Quarter Notes to our Beats, only valid if TimeSigDenominator is set.
```

<a id="sym-661598"></a>

## FMidiSongPos::GetBeatsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 104 · function

```
float FMidiSongPos::GetBeatsPerSecond() const
```

AST · строки 104–104

```
104 Возвращает GetBeatsPerMinute() / 60.0f
```

<a id="sym-661599"></a>

## FMidiSongPos::IsValid

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 107 · function

```
bool FMidiSongPos::IsValid() const
```

AST · строки 107–107

```
107 Возвращает IsSet
```

<a id="sym-661600"></a>

## FMidiSongPos::operator <

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 110 · prototype

```
UE_API bool FMidiSongPos::operator <(const FMidiSongPos & rhs) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660984)

Комментарий исходника

```
operators
```

<a id="sym-661601"></a>

## FMidiSongPos::operator <=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 111 · prototype

```
UE_API bool FMidiSongPos::operator <=(const FMidiSongPos & rhs) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660985)

<a id="sym-661602"></a>

## FMidiSongPos::operator >

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 112 · prototype

```
UE_API bool FMidiSongPos::operator >(const FMidiSongPos & rhs) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660986)

<a id="sym-661603"></a>

## FMidiSongPos::operator >=

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 113 · prototype

```
UE_API bool FMidiSongPos::operator >=(const FMidiSongPos & rhs) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660987)

<a id="sym-661604"></a>

## FMidiSongPos::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 114 · prototype

```
UE_API bool FMidiSongPos::operator ==(const FMidiSongPos & rhs) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660989)

<a id="sym-661605"></a>

## FMidiSongPos::Lerp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 116 · prototype

```
UE_API FMidiSongPos FMidiSongPos::Lerp(const FMidiSongPos & A,const FMidiSongPos & B,float Alpha)
```

[Разбор связанной реализации](symbols-0661.md#sym-660988)

<a id="sym-661606"></a>

## FMidiSongPos::SetByTimeAndTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiSongPos.h, строка 118 · prototype

```
UE_API void FMidiSongPos::SetByTimeAndTick(float Ms,float Tick,const ISongMapEvaluator & Map)
```

[Разбор связанной реализации](symbols-0661.md#sym-660994)

<a id="sym-661607"></a>

## FMidiTrack::FMidiTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 25 · prototype

```
UE_API FMidiTrack::FMidiTrack()
```

[Разбор связанной реализации](symbols-0661.md#sym-660995)

<a id="sym-661608"></a>

## FMidiTrack::FMidiTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 26 · prototype

```
UE_API FMidiTrack::FMidiTrack(const FString & name)
```

[Разбор связанной реализации](symbols-0661.md#sym-660996)

<a id="sym-661609"></a>

## FMidiTrack::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 28 · prototype

```
UE_API bool FMidiTrack::operator ==(const FMidiTrack & Other) const
```

[Разбор связанной реализации](symbols-0661.md#sym-660997)

<a id="sym-661610"></a>

## FMidiTrack::GetEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 30 · prototype

```
UE_API const FMidiEventList & FMidiTrack::GetEvents() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660998)

<a id="sym-661611"></a>

## FMidiTrack::GetUnsortedEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 31 · prototype

```
UE_API const FMidiEventList & FMidiTrack::GetUnsortedEvents() const
```

[Разбор связанной реализации](symbols-0661.md#sym-660999)

<a id="sym-661612"></a>

## FMidiTrack::GetRawEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 34 · prototype

```
UE_API FMidiEventList & FMidiTrack::GetRawEvents()
```

[Разбор связанной реализации](symbols-0661.md#sym-661000)

Комментарий исходника

```
Do not call unless you know what you're doing!
```

<a id="sym-661613"></a>

## FMidiTrack::GetNumEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 36 · function

```
int32 FMidiTrack::GetNumEvents() const
```

AST · строки 36–36

```
36 Возвращает (int32)Events.Num()
```

<a id="sym-661614"></a>

## FMidiTrack::GetEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 37 · function

```
const FMidiEvent * FMidiTrack::GetEvent(int32 index) const
```

AST · строки 37–37

```
37 Возвращает &Events[index]
```

<a id="sym-661615"></a>

## FMidiTrack::SetName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 39 · prototype

```
UE_API void FMidiTrack::SetName(const FString & InName)
```

[Разбор связанной реализации](symbols-0662.md#sym-661001)

<a id="sym-661616"></a>

## FMidiTrack::GetName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 40 · prototype

```
UE_API const FString * FMidiTrack::GetName() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661002)

<a id="sym-661617"></a>

## FMidiTrack::AddEvent

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 42 · prototype

```
UE_API void FMidiTrack::AddEvent(const FMidiEvent & Event)
```

[Разбор связанной реализации](symbols-0662.md#sym-661003)

<a id="sym-661618"></a>

## FMidiTrack::ChangeTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 51 · prototype

```
UE_API void FMidiTrack::ChangeTick(FMidiEventList::TIterator Iterator,int32 NewTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661004)

Комментарий исходника

```
This will not move the event's location in the list so that iterators into
Events do note get screwed up, BUT it CAN result in the midi events not being 
sorted. So if you call this function one or more times you should call Sort()
after doing so.
@see Sort
```

<a id="sym-661619"></a>

## FMidiTrack::WriteStdMidi

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 53 · prototype

```
UE_API void FMidiTrack::WriteStdMidi(FMidiWriter & writer) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661005)

<a id="sym-661620"></a>

## FMidiTrack::Sort

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 55 · prototype

```
UE_API void FMidiTrack::Sort()
```

[Разбор связанной реализации](symbols-0662.md#sym-661006)

<a id="sym-661621"></a>

## FMidiTrack::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 57 · function

```
void FMidiTrack::Empty()
```

Передаёт управление Events.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает Events.Empty()
```

<a id="sym-661622"></a>

## FMidiTrack::ClearEventsAfter

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 58 · prototype

```
UE_API void FMidiTrack::ClearEventsAfter(int32 Tick,bool IncludeTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661007)

<a id="sym-661623"></a>

## FMidiTrack::ClearEventsBefore

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 59 · prototype

```
UE_API void FMidiTrack::ClearEventsBefore(int32 Tick,bool IncludeTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661008)

<a id="sym-661624"></a>

## FMidiTrack::GetPrimaryMidiChannel

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 61 · function

```
int32 FMidiTrack::GetPrimaryMidiChannel() const
```

AST · строки 61–61

```
61 Возвращает PrimaryMidiChannel
```

<a id="sym-661625"></a>

## FMidiTrack::CopyEvents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 63 · prototype

```
UE_API int32 FMidiTrack::CopyEvents(FMidiTrack & SourceTrack,int32 FromTick,int32 ThruTick,int32 TickOffset=0,bool Clear=true,int32 MinNote=0,int32 MaxNote=127,int32 NoteTranspose=0,bool FilterTrackName=true)
```

[Разбор связанной реализации](symbols-0662.md#sym-661009)

<a id="sym-661626"></a>

## FMidiTrack::GetTextAtIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 66 · function

```
const FString & FMidiTrack::GetTextAtIndex(int32 Index) const
```

Возвращает результат индексирования Strings значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Strings.

Границы Ctags · строки 66–69

```
68 Возвращает Strings[Index]
```

<a id="sym-661627"></a>

## FMidiTrack::AddText

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 71 · function

```
int32 FMidiTrack::AddText(const FString & Str)
```

AST · строки 71–89

```
73 Объявляет — int32 Index = INDEX_NONE;
74 Цикл — for (int32 Idx = 0; Idx < Strings.Num(); ++Idx)
76   Если (Strings[Idx].Equals(Str, ESearchCase::CaseSensitive))
78     Записывает в Index значение Idx
79     Выходит из ближайшего цикла или switch — break;
83 Если (Index != INDEX_NONE)
85   Возвращает Index
88 Возвращает Strings.Add(Str)
```

<a id="sym-661628"></a>

## FMidiTrack::GetTextRepository

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 91 · function

```
FMidiTextRepository * FMidiTrack::GetTextRepository()
```

Применяет унарный оператор & к Strings и возвращает результат.

AST · строки 91–91

```
91 Возвращает &Strings
```

<a id="sym-661629"></a>

## FMidiTrack::GetTextRepository

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 92 · function

```
const FMidiTextRepository * FMidiTrack::GetTextRepository() const
```

Применяет унарный оператор & к Strings и возвращает результат.

AST · строки 92–92

```
92 Возвращает &Strings
```

<a id="sym-661630"></a>

## FMidiTrack::GetTextForMsg

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 93 · function

```
FString FMidiTrack::GetTextForMsg(const FMidiMsg & Message) const
```

AST · строки 93–93

```
93 Вызывает check(Message.MsgType() == FMidiMsg::EType::Text)
93 Возвращает GetTextAtIndex(Message.GetTextIndex())
```

<a id="sym-661631"></a>

## FMidiTrack::GetAllocatedSize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiTrack.h, строка 95 · prototype

```
UE_API SIZE_T FMidiTrack::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661010)

<a id="sym-661632"></a>

## FMidiVoiceGeneratorBase::FMidiVoiceGeneratorBase

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 11 · prototype

```
UE_API FMidiVoiceGeneratorBase::FMidiVoiceGeneratorBase()
```

[Разбор связанной реализации](symbols-0662.md#sym-661011)

<a id="sym-661633"></a>

## FMidiVoiceGeneratorBase::GetIdBits

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 12 · function

```
uint32 FMidiVoiceGeneratorBase::GetIdBits() const
```

AST · строки 12–12

```
12 Возвращает IdBits
```

<a id="sym-661634"></a>

## FMidiVoiceId::FMidiVoiceId

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 25 · function

```
FMidiVoiceId::FMidiVoiceId()
```

AST · строки 25–27

```
26 Инициализирует — : Id(0)
27 Пустое тело функции.
```

<a id="sym-661635"></a>

## FMidiVoiceId::FMidiVoiceId

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 29 · function

```
FMidiVoiceId::FMidiVoiceId(const uint32 GeneratorId,const FMidiMsg & FromMessage)
```

AST · строки 29–35

```
31 Операция — static_assert(FMidiVoiceGeneratorBase::IdWidth <= 20);
32 Объявляет — uint8 NotePart = (FromMessage.IsNoteOn() || FromMessage.IsNoteOff()) ? FromMessage.GetStdData1() : 0;
33 Объявляет — uint8 ChPart = FromMessage.IsStd() && !FromMessage.IsSystemMessage() ? FromMessage.GetStdChannel() : 0;
34 Записывает в Id значение GeneratorId | ((uint32)(ChPart & 0xF) << 8) | (uint32)NotePart
```

<a id="sym-661636"></a>

## FMidiVoiceId::FMidiVoiceId

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 37 · function

```
FMidiVoiceId::FMidiVoiceId(const FMidiVoiceId & Other)
```

AST · строки 37–39

```
38 Инициализирует — : Id (Other.Id)
39 Пустое тело функции.
```

<a id="sym-661637"></a>

## FMidiVoiceId::FMidiVoiceId

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 41 · function

```
FMidiVoiceId::FMidiVoiceId(FMidiVoiceId && Other)
```

AST · строки 41–45

```
42 Инициализирует — : Id(Other.Id)
44 Записывает в Other.Id значение 0
```

<a id="sym-661638"></a>

## FMidiVoiceId::ReassignGenerator

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 47 · function

```
void FMidiVoiceId::ReassignGenerator(uint32 GeneratorId)
```

AST · строки 47–53

```
49 Объявляет — uint8 Ch;
50 Объявляет — uint8 Note;
51 Вызывает GetChannelAndNote(Ch, Note)
52 Записывает в Id значение (GeneratorId | ((uint32)(Ch & 0xF) << 8) | (uint32)Note)
```

<a id="sym-661639"></a>

## FMidiVoiceId::GetGeneratorChannelAndNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 55 · function

```
void FMidiVoiceId::GetGeneratorChannelAndNote(uint32 & GeneratorOut,uint8 & ChOut,uint8 & NoteOut) const
```

AST · строки 55–59

```
57 Записывает в GeneratorOut значение Id & 0xFFFFFC00
58 Вызывает GetChannelAndNote(ChOut, NoteOut)
```

<a id="sym-661640"></a>

## FMidiVoiceId::GetChannelAndNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 61 · function

```
void FMidiVoiceId::GetChannelAndNote(uint8 & ChOut,uint8 & NoteOut) const
```

AST · строки 61–65

```
63 Записывает в ChOut значение (Id >> 8) & 0xF
64 Записывает в NoteOut значение Id & 0xFF
```

<a id="sym-661641"></a>

## FMidiVoiceId::GetGeneratorId

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 67 · function

```
uint32 FMidiVoiceId::GetGeneratorId() const
```

AST · строки 67–70

```
69 Возвращает Id & 0xFFFFFC00
```

<a id="sym-661642"></a>

## FMidiVoiceId::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 72 · function

```
FMidiVoiceId & FMidiVoiceId::operator =(const FMidiVoiceId & Other)
```

Границы Ctags · строки 72–76

```
74 Записывает в Id значение Other.Id
75 Возвращает *this
```

<a id="sym-661643"></a>

## FMidiVoiceId::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 78 · function

```
FMidiVoiceId & FMidiVoiceId::operator =(uint32 RawId)
```

Границы Ctags · строки 78–82

```
80 Записывает в Id значение RawId
81 Возвращает *this
```

<a id="sym-661644"></a>

## FMidiVoiceId::operator bool

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 84 · function

```
FMidiVoiceId::operator bool() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

Границы Ctags · строки 84–87

```
86 Возвращает Id != 0
```

<a id="sym-661645"></a>

## FMidiVoiceId::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 89 · function

```
bool FMidiVoiceId::operator ==(const FMidiVoiceId & Other) const
```

Результат определяет оператор == для левого операнда Other.Id и правого операнда Id.

AST · строки 89–92

```
91 Возвращает Other.Id == Id
```

<a id="sym-661646"></a>

## FMidiVoiceId::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 94 · function

```
bool FMidiVoiceId::operator ==(uint32 RawId) const
```

Результат определяет оператор == для левого операнда RawId и правого операнда Id.

AST · строки 94–97

```
96 Возвращает RawId == Id
```

<a id="sym-661647"></a>

## FMidiVoiceId::Any

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 99 · function

```
FMidiVoiceId FMidiVoiceId::Any()
```

AST · строки 99–102

```
101 Возвращает FMidiVoiceId(std::numeric_limits<uint32>::max())
```

<a id="sym-661648"></a>

## FMidiVoiceId::None

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 104 · function

```
FMidiVoiceId FMidiVoiceId::None()
```

Возвращает результат FMidiVoiceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FMidiVoiceId()
```

<a id="sym-661649"></a>

## FMidiVoiceId::FMidiVoiceId

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 112 · function

```
FMidiVoiceId::FMidiVoiceId(uint32 RawId)
```

AST · строки 112–114

```
113 Инициализирует — : Id(RawId)
114 Пустое тело функции.
```

<a id="sym-661650"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiVoiceId.h, строка 119 · function

```
uint32 GetTypeHash(const FMidiVoiceId & VoiceId)
```

AST · строки 119–122

```
121 Возвращает VoiceId.Id
```

<a id="sym-661651"></a>

## FMidiWriter::FMidiWriter

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 24 · prototype

```
UE_API FMidiWriter::FMidiWriter(FArchive & OutputArhive,int32 TicksPerQuarterNote=Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
```

[Разбор связанной реализации](symbols-0662.md#sym-661012)

<a id="sym-661652"></a>

## FMidiWriter::~FMidiWriter

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 25 · prototype

```
UE_API FMidiWriter::~FMidiWriter()
```

[Разбор связанной реализации](symbols-0662.md#sym-661013)

<a id="sym-661653"></a>

## FMidiWriter::Close

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 28 · prototype

```
UE_API void FMidiWriter::Close()
```

[Разбор связанной реализации](symbols-0662.md#sym-661014)

Комментарий исходника

```
Flushes data to file; also called by dtor
```

<a id="sym-661654"></a>

## FMidiWriter::EndOfTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 30 · prototype

```
UE_API void FMidiWriter::EndOfTrack()
```

[Разбор связанной реализации](symbols-0662.md#sym-661015)

<a id="sym-661655"></a>

## FMidiWriter::MidiMessage

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 33 · prototype

```
UE_API void FMidiWriter::MidiMessage(int32 Tick,uint8 Status,uint8 Data1,uint8 Data2)
```

[Разбор связанной реализации](symbols-0662.md#sym-661016)

Комментарий исходника

```
Writes a standard 1- or 2-byte MIDI message
```

<a id="sym-661656"></a>

## FMidiWriter::Tempo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 38 · prototype

```
UE_API void FMidiWriter::Tempo(int32 Tick,int32 Tempo)
```

[Разбор связанной реализации](symbols-0662.md#sym-661017)

Комментарий исходника

```
Writes a Tempo Change meta-event:
Tempo is in microseconds per quarter-note
```

<a id="sym-661657"></a>

## FMidiWriter::Text

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 45 · prototype

```
UE_API void FMidiWriter::Text(int32 Tick,const TCHAR * Str,uint8 Type)
```

[Разбор связанной реализации](symbols-0662.md#sym-661018)

Комментарий исходника

```
Writes Text, Copyright, TrackName, InstName, Lyric, Marker, CuePoint meta-event:
"type" is the type of meta-event (constants defined in
MidiConstants.h)
```

<a id="sym-661658"></a>

## FMidiWriter::TimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 51 · prototype

```
UE_API void FMidiWriter::TimeSignature(int32 Tick,int32 Numerator,int32 Denominator)
```

[Разбор связанной реализации](symbols-0662.md#sym-661019)

Комментарий исходника

```
Writes a Time Signature meta-event:
time signature is numer/denom
```

<a id="sym-661659"></a>

## FMidiWriter::ProcessTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 62 · prototype

```
void FMidiWriter::ProcessTick(int32 Tick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661020)

<a id="sym-661660"></a>

## FMidiWriter::WriteFileHeader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 63 · prototype

```
void FMidiWriter::WriteFileHeader()
```

[Разбор связанной реализации](symbols-0662.md#sym-661022)

<a id="sym-661661"></a>

## FMidiWriter::WriteTrack

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 64 · prototype

```
void FMidiWriter::WriteTrack(FBufferWriter & OFile)
```

[Разбор связанной реализации](symbols-0662.md#sym-661023)

<a id="sym-661662"></a>

## FMidiWriter::Write

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 65 · prototype

```
void FMidiWriter::Write()
```

[Разбор связанной реализации](symbols-0662.md#sym-661021)

<a id="sym-661663"></a>

## FMidiWriter::FMidiWriter

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 67 · prototype

```
FMidiWriter::FMidiWriter(const FMidiWriter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-661664"></a>

## FMidiWriter::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MidiWriter.h, строка 68 · prototype

```
FMidiWriter & FMidiWriter::operator =(const FMidiWriter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-661665"></a>

## FMusicMapTimespanBase::FMusicMapTimespanBase

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 16 · function

```
FMusicMapTimespanBase::FMusicMapTimespanBase()
```

AST · строки 16–19

```
17 Инициализирует — : StartTick(0) , LengthTicks(1)
19 Пустое тело функции.
```

<a id="sym-661666"></a>

## FMusicMapTimespanBase::FMusicMapTimespanBase

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 20 · function

```
FMusicMapTimespanBase::FMusicMapTimespanBase(int32 InStartTick,int32 InLengthTicks=1)
```

AST · строки 20–23

```
21 Инициализирует — : StartTick(InStartTick) , LengthTicks(InLengthTicks)
23 Пустое тело функции.
```

<a id="sym-661667"></a>

## FMusicMapTimespanBase::EndTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 30 · function

```
int32 FMusicMapTimespanBase::EndTick() const
```

AST · строки 30–30

```
30 Возвращает StartTick + LengthTicks
```

<a id="sym-661668"></a>

## FMusicMapTimespanBase::ContainsTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 31 · function

```
bool FMusicMapTimespanBase::ContainsTick(float Tick) const
```

AST · строки 31–31

```
31 Возвращает Tick >= StartTick && Tick < StartTick + LengthTicks
```

<a id="sym-661669"></a>

## FMusicMapTimespanBase::TickInPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 32 · function

```
float FMusicMapTimespanBase::TickInPoint(float Tick) const
```

Возвращает результат FMath::Clamp с аргументами Tick - StartTick, 0, LengthTicks - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FMath::Clamp(Tick - StartTick, 0, LengthTicks - 1)
```

<a id="sym-661670"></a>

## FMusicMapTimespanBase::Progress

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 33 · function

```
float FMusicMapTimespanBase::Progress(float Tick) const
```

AST · строки 33–33

```
33 Возвращает LengthTicks < 2 ? 1.0f : TickInPoint(Tick) / (LengthTicks - 1)
```

<a id="sym-661671"></a>

## FMusicMapTimespanBase::LessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 37 · function

```
bool FMusicMapTimespanBase::LessThan::operator ()(const FMusicMapTimespanBase & Point,float Tick) const
```

Результат определяет оператор < для левого операнда Point.StartTick и правого операнда Tick.

AST · строки 37–37

```
37 Возвращает Point.StartTick < Tick
```

<a id="sym-661672"></a>

## FMusicMapTimespanBase::LessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 38 · function

```
bool FMusicMapTimespanBase::LessThan::operator ()(float Tick,const FMusicMapTimespanBase & Point) const
```

Результат определяет оператор < для левого операнда Tick и правого операнда Point.StartTick.

AST · строки 38–38

```
38 Возвращает Tick < Point.StartTick
```

<a id="sym-661673"></a>

## FMusicMapTimespanBase::LessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 39 · function

```
bool FMusicMapTimespanBase::LessThan::operator ()(const FMusicMapTimespanBase & Point1,const FMusicMapTimespanBase & Point2) const
```

Результат определяет оператор < для левого операнда Point1.StartTick и правого операнда Point2.StartTick.

AST · строки 39–39

```
39 Возвращает Point1.StartTick < Point2.StartTick
```

<a id="sym-661674"></a>

## FMusicMapUtl::GetPointIndexForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 78 · function

```
int32 FMusicMapUtl::GetPointIndexForTick(const TArray<T> & Points,int32 Tick)
```

AST · строки 78–93

```
80 Если (Points.IsEmpty() || Tick < Points[0].StartTick || (T::DefinedAsRegions && Tick >= Points.Last().EndTick()))
82   Возвращает -1
85 Объявляет — int32 Index = Algo::UpperBound(Points, Tick, FMusicMapTimespanBase::LessThan()) - 1;
86 Если (T::DefinedAsRegions && Tick >= Points[Index].EndTick())
89   Возвращает -1
92 Возвращает Index
```

<a id="sym-661675"></a>

## FMusicMapUtl::GetFractionalPointForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 96 · function

```
float FMusicMapUtl::GetFractionalPointForTick(const TArray<T> & Points,float Tick)
```

AST · строки 96–104

```
98 Объявляет — int32 Index = GetPointIndexForTick(Points, int32(Tick));
99 Если (Index == -1)
101   Возвращает 0.0f
103 Возвращает Index + Points[Index].Progress(Tick)
```

<a id="sym-661676"></a>

## FMusicMapUtl::GetPointInfoForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 107 · function

```
const T * FMusicMapUtl::GetPointInfoForTick(const TArray<T> & Points,int32 Tick)
```

AST · строки 107–111

```
109 Объявляет — int32 Index = GetPointIndexForTick(Points, Tick);
110 Возвращает Index < 0 ? nullptr : &Points[Index]
```

<a id="sym-661677"></a>

## FMusicMapUtl::GetFractionalTickForFractionalPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 114 · function

```
float FMusicMapUtl::GetFractionalTickForFractionalPoint(const TArray<T> & Points,float Point)
```

AST · строки 114–122

```
116 Объявляет — int32 Index = FMath::FloorToInt(Point);
117 Если (!Points.IsValidIndex(Index))
119   Возвращает 0.0f
121 Возвращает Points[Index].StartTick + Points[Index].LengthTicks * FMath::Frac(Point)
```

<a id="sym-661678"></a>

## FMusicMapUtl::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 125 · function

```
void FMusicMapUtl::Finalize(TArray<T> & Points,int32 LastTick=0)
```

AST · строки 125–142

```
127 Вызывает Points.StableSort(FMusicMapTimespanBase::LessThan())
128 Если (T::DefinedAsRegions)
130   Цикл — for (int32 i = 0; i < Points.Num(); ++i)
132     Если (i < Points.Num() - 1)
134       Записывает в Points[i].LengthTicks значение Points[i + 1].StartTick - Points[i].StartTick
136     Иначе
138       Записывает в Points[i].LengthTicks значение LastTick - Points[i].StartTick
```

<a id="sym-661679"></a>

## FMusicMapUtl::AddPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 145 · function

```
void FMusicMapUtl::AddPoint(T0toN...constructor_args,TArray<T> & Points,int32 StartTick,bool SortNow=true,int32 LengthTicks=1)
```

AST · строки 145–159

```
147 Объявляет — int32 ExistingIndex = GetPointIndexForTick(Points, StartTick);
148 Если (ExistingIndex != -1 && Points[ExistingIndex].StartTick == StartTick)
150   Записывает в Points[ExistingIndex] значение T(constructor_args..., StartTick, LengthTicks)
151   Завершает вызов без значения
154 Вызывает Points.Emplace(constructor_args..., StartTick, LengthTicks)
155 Если (SortNow)
157   Вызывает Points.StableSort(FMusicMapTimespanBase::LessThan())
```

<a id="sym-661680"></a>

## FMusicMapUtl::RemovePointsOnAndAfterTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 162 · function

```
void FMusicMapUtl::RemovePointsOnAndAfterTick(TArray<T> & Points,int32 Tick)
```

AST · строки 162–172

```
164 Если (Points.IsEmpty())
166   Завершает вызов без значения
168 Цикл с условием — while (Points.Num() > 0 && Tick <= Points.Last().StartTick)
170   Вызывает Points.SetNum(Points.Num() - 1)
```

<a id="sym-661681"></a>

## FMusicMapUtl::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicMapBase.h, строка 175 · function

```
void FMusicMapUtl::Copy(const TArray<T> & FromPoints,TArray<T> & ToPoints,int32 StartTick,int32 EndTick)
```

AST · строки 175–194

```
177 Если (FromPoints.IsEmpty() || EndTick < FromPoints[0].StartTick || StartTick > FromPoints.Last().StartTick)
179   Завершает вызов без значения
182 Цикл — for (int i = 0; i < FromPoints.Num(); ++i)
184   Если (EndTick != -1 && FromPoints[i].StartTick > EndTick)
186     Выходит из ближайшего цикла или switch — break;
189   Если (FromPoints[i].StartTick >= StartTick)
191     Вызывает ToPoints.Add(FromPoints[i])
```

<a id="sym-661682"></a>

## MusicalTimeSpan::CalculateMusicalSpanLengthTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 58 · prototype

```
UE_API int32 MusicalTimeSpan::CalculateMusicalSpanLengthTicks(EMusicTimeSpanLengthUnits Unit,const ISongMapEvaluator & Maps,int32 AtTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661030)

<a id="sym-661683"></a>

## FMusicalTimeSpan::FMusicalTimeSpan

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 76 · function

```
FMusicalTimeSpan::FMusicalTimeSpan()
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-661684"></a>

## FMusicalTimeSpan::FMusicalTimeSpan

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 79 · function

```
FMusicalTimeSpan::FMusicalTimeSpan(EMusicTimeSpanLengthUnits InLengthUnits,float InLength,EMusicTimeSpanOffsetUnits InOffsetUnits,float InOffset)
```

AST · строки 79–84

```
80 Инициализирует — : LengthUnits(InLengthUnits) , Length(InLength) , OffsetUnits(InOffsetUnits) , Offset(InOffset)
84 Пустое тело функции.
```

<a id="sym-661685"></a>

## FMusicalTimeSpan::CalcPositionInSpan

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 86 · prototype

```
UE_API float FMusicalTimeSpan::CalcPositionInSpan(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661024)

<a id="sym-661686"></a>

## FMusicalTimeSpan::CalcPositionInSpan

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 87 · prototype

```
UE_API float FMusicalTimeSpan::CalcPositionInSpan(float Ms,const ISongMapEvaluator & Maps) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661027)

<a id="sym-661687"></a>

## FMusicalTimeSpan::CalculateEnclosingVariableSizeSpanExtents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 90 · prototype

```
UE_API float FMusicalTimeSpan::CalculateEnclosingVariableSizeSpanExtents(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661028)

<a id="sym-661688"></a>

## FMusicalTimeSpan::CalculateEnclosingFixedSizeSpanExtents

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 91 · prototype

```
UE_API float FMusicalTimeSpan::CalculateEnclosingFixedSizeSpanExtents(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661029)

<a id="sym-661689"></a>

## FMusicalTimeSpan::CalcPositionInSpanWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 93 · prototype

```
UE_API float FMusicalTimeSpan::CalcPositionInSpanWithOffset(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661025)

<a id="sym-661690"></a>

## FMusicalTimeSpan::CalcPositionInSpanNoOffset

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpan.h, строка 94 · prototype

```
UE_API float FMusicalTimeSpan::CalcPositionInSpanNoOffset(const FMidiSongPos & Position,const ISongMapEvaluator & Maps) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661026)

<a id="sym-661691"></a>

## Midi::ParseMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpecifier.h, строка 47 · prototype

```
FMusicTimestamp Midi::ParseMusicTimestamp(const FString & Str,EMusicTimeStringFormat Format)
```

[Разбор связанной реализации](symbols-0662.md#sym-661031)

Комментарий исходника

```
Converts a music time string to a bar and a beat.

@param Str A string like "3.2.25" or "3:2.25" If 3 numbers are present:
(1) is assumed to be the bar, (2&3) is assumed to be the fractional beat. 
If only 1 or 2 are present it is assumed to specify a beat. 

@param Format Is the string a music position or a music duration? If position
1 will be subtracted from the values found in the string.

@param OutBar The found bar number. NOTE: 0-based!

@param OutBeat The found beat number. NOTE: 0-based!

@see ParseBarBeatDuration
```

<a id="sym-661692"></a>

## Midi::FormatBarBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpecifier.h, строка 56 · prototype

```
FString Midi::FormatBarBeat(const FMusicTimestamp & Timestamp,EMusicTimeStringFormat Format)
```

[Разбор связанной реализации](symbols-0662.md#sym-661032)

Комментарий исходника

```
converts a bar and beat position to a string... "Bar.Beat.BeatFraction"

@param Bar
@param Beat
@param Format If 'Position', 1 will be added to both the bar and beat values.
```

<a id="sym-661693"></a>

## Midi::BarBeatStringtoMidiTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpecifier.h, строка 77 · prototype

```
int32 Midi::BarBeatStringtoMidiTick(const FString & Str,const FBarMap * BarMap,EMusicTimeStringFormat Format)
```

[Разбор связанной реализации](symbols-0662.md#sym-661033)

Комментарий исходника

```
Converts a "midi position" string to a low-level midi tick. given
the supplied time signature and the current value of the kTicksPerQuarterNote
constant in MidiConstants.h

@param Str A string like "3.2.25" or "3:2.25" If 3 numbers are present
(1) is assumed to be the bar, (2-3) is assumed to be the fractional beat.
If only 1 or 2 are present it is assumed to specify a beat. THE NUMBERS
SPECIFYING A POSITION ARE ASSUMED TO BE 1-BASED!

@param Format Is the string a music position or a music duration? If position
1 will be subtracted from the values found in the string.

@param TimeSignatureNumerator

@param TimeSignatureDenominator

@see BarBeatDurationStringtoMidiTick
```

<a id="sym-661694"></a>

## Midi::MidiTickFormat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/MusicTimeSpecifier.h, строка 88 · prototype

```
FString Midi::MidiTickFormat(int32 InTick,const FBarMap * Map,EMusicTimeStringFormat Format)
```

[Разбор связанной реализации](symbols-0662.md#sym-661034)

Комментарий исходника

```
Given a Tick and a FBarMap it will return a formated string like 
"3.2.25". In this string the first number is the bar, the second
and third are the fractional beat (Reaper style). 

@param InTick "raw" midi tick
@param Map Bar map to use for translation.
@param Format If 'Position', 1 will be added to both the bar and beat values.
```

<a id="sym-661695"></a>

## FSongSection::FSongSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 22 · function

```
FSongSection::FSongSection()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-661696"></a>

## FSongSection::FSongSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 24 · function

```
FSongSection::FSongSection(const FString & InName,int32 InStartTick,int32 InLengthTicks=1)
```

AST · строки 24–27

```
25 Инициализирует — : FMusicMapTimespanBase(InStartTick, InLengthTicks) , Name(InName)
27 Пустое тело функции.
```

<a id="sym-661697"></a>

## FSongSection::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 29 · function

```
bool FSongSection::operator ==(const FSongSection & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 29–32

```
31 Возвращает Name == Other.Name
```

<a id="sym-661698"></a>

## FSectionMap::FSectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 47 · function

```
FSectionMap::FSectionMap()
```

AST · строки 47–49

```
48 Инициализирует — : TicksPerQuarterNote(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
49 Пустое тело функции.
```

<a id="sym-661699"></a>

## FSectionMap::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 50 · prototype

```
UE_API bool FSectionMap::operator ==(const FSectionMap & Other) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661035)

<a id="sym-661700"></a>

## FSectionMap::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 52 · prototype

```
UE_API void FSectionMap::Finalize(int32 LastTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661036)

<a id="sym-661701"></a>

## FSectionMap::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 54 · prototype

```
UE_API void FSectionMap::Empty()
```

[Разбор связанной реализации](symbols-0662.md#sym-661037)

<a id="sym-661702"></a>

## FSectionMap::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 55 · prototype

```
UE_API void FSectionMap::Copy(const FSectionMap & Other,int32 StartTick=0,int32 EndTick=std::numeric_limits<int32>::max ())
```

[Разбор связанной реализации](symbols-0662.md#sym-661038)

<a id="sym-661703"></a>

## FSectionMap::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 56 · prototype

```
UE_API bool FSectionMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661039)

<a id="sym-661704"></a>

## FSectionMap::SetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 59 · function

```
void FSectionMap::SetTicksPerQuarterNote(int32 InTicksPerQuarterNote)
```

Выполняет присваивание TicksPerQuarterNote из InTicksPerQuarterNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
```

<a id="sym-661705"></a>

## FSectionMap::AddSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 64 · prototype

```
UE_API bool FSectionMap::AddSection(const FString & Name,int32 StartTick,int32 LengthTicks,bool SortNow=true)
```

[Разбор связанной реализации](symbols-0662.md#sym-661040)

<a id="sym-661706"></a>

## FSectionMap::TickToSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 66 · prototype

```
UE_API int32 FSectionMap::TickToSectionIndex(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661041)

<a id="sym-661707"></a>

## FSectionMap::TickToSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 67 · prototype

```
UE_API const FSongSection * FSectionMap::TickToSection(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661042)

<a id="sym-661708"></a>

## FSectionMap::GetSectionStartTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 68 · prototype

```
UE_API int32 FSectionMap::GetSectionStartTick(const FString & Name) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661043)

<a id="sym-661709"></a>

## FSectionMap::GetSectionStartTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 69 · prototype

```
UE_API int32 FSectionMap::GetSectionStartTick(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661044)

<a id="sym-661710"></a>

## FSectionMap::GetSections

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 71 · function

```
const TArray<FSongSection> & FSectionMap::GetSections() const
```

Границы Ctags · строки 71–71

```
71 Возвращает Points
```

<a id="sym-661711"></a>

## FSectionMap::GetNumSections

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 72 · function

```
int32 FSectionMap::GetNumSections() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает Points.Num()
```

<a id="sym-661712"></a>

## FSectionMap::GetSection

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 73 · prototype

```
UE_API const FSongSection * FSectionMap::GetSection(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661045)

<a id="sym-661713"></a>

## FSectionMap::GetSectionName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 74 · prototype

```
UE_API FString FSectionMap::GetSectionName(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661046)

<a id="sym-661714"></a>

## FSectionMap::GetSectionNameAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 75 · prototype

```
UE_API FString FSectionMap::GetSectionNameAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661047)

<a id="sym-661715"></a>

## FSectionMap::GetSectionNames

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 76 · prototype

```
UE_API void FSectionMap::GetSectionNames(TArray<FString> & Names) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661048)

<a id="sym-661716"></a>

## FSectionMap::FindSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 77 · prototype

```
UE_API int32 FSectionMap::FindSectionIndex(const FString & Name) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661049)

<a id="sym-661717"></a>

## FSectionMap::FindSectionInfo

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SectionMap.h, строка 78 · prototype

```
UE_API const FSongSection * FSectionMap::FindSectionInfo(const FString & Name) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661050)

<a id="sym-661718"></a>

## FSongLengthData::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 72 · function

```
bool FSongLengthData::operator ==(const FSongLengthData & Other) const
```

AST · строки 72–77

```
74 Возвращает LengthTicks == Other.LengthTicks && LengthFractionalBars == Other.LengthFractionalBars && LastTick == Other.LastTick
```

<a id="sym-661719"></a>

## ISongMapEvaluator::GetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 83 · prototype

```
UE_API int32 ISongMapEvaluator::GetTicksPerQuarterNote() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661108)

<a id="sym-661720"></a>

## ISongMapEvaluator::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 84 · prototype

```
UE_API float ISongMapEvaluator::TickToMs(float Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661109)

<a id="sym-661721"></a>

## ISongMapEvaluator::MsToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 85 · prototype

```
UE_API float ISongMapEvaluator::MsToTick(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661110)

<a id="sym-661722"></a>

## ISongMapEvaluator::GetCountInSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 86 · prototype

```
UE_API float ISongMapEvaluator::GetCountInSeconds() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661111)

<a id="sym-661723"></a>

## ISongMapEvaluator::GetTempoInfoForMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 89 · prototype

```
UE_API const FTempoInfoPoint * ISongMapEvaluator::GetTempoInfoForMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661123)

Комментарий исходника

```
tempo
```

<a id="sym-661724"></a>

## ISongMapEvaluator::GetTempoInfoForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 90 · prototype

```
UE_API const FTempoInfoPoint * ISongMapEvaluator::GetTempoInfoForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661124)

<a id="sym-661725"></a>

## ISongMapEvaluator::GetTempoPointIndexForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 91 · prototype

```
UE_API int32 ISongMapEvaluator::GetTempoPointIndexForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661125)

<a id="sym-661726"></a>

## ISongMapEvaluator::GetTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 92 · prototype

```
UE_API const FTempoInfoPoint * ISongMapEvaluator::GetTempoInfoPoint(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661126)

<a id="sym-661727"></a>

## ISongMapEvaluator::GetNumTempoChanges

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 93 · prototype

```
UE_API int32 ISongMapEvaluator::GetNumTempoChanges() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661127)

<a id="sym-661728"></a>

## ISongMapEvaluator::GetTempoChangePointTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 94 · prototype

```
UE_API int32 ISongMapEvaluator::GetTempoChangePointTick(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661128)

<a id="sym-661729"></a>

## ISongMapEvaluator::GetTempoAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 95 · prototype

```
UE_API float ISongMapEvaluator::GetTempoAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661129)

<a id="sym-661730"></a>

## ISongMapEvaluator::GetTempoAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 96 · prototype

```
UE_API float ISongMapEvaluator::GetTempoAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661130)

<a id="sym-661731"></a>

## ISongMapEvaluator::TempoMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 97 · prototype

```
UE_API bool ISongMapEvaluator::TempoMapIsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661131)

<a id="sym-661732"></a>

## ISongMapEvaluator::GetBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 100 · prototype

```
UE_API const FBeatMapPoint * ISongMapEvaluator::GetBeatAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661132)

Комментарий исходника

```
beats
```

<a id="sym-661733"></a>

## ISongMapEvaluator::GetMsAtBeat

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 101 · prototype

```
UE_API float ISongMapEvaluator::GetMsAtBeat(float Beat) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661133)

<a id="sym-661734"></a>

## ISongMapEvaluator::GetBeatAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 102 · prototype

```
UE_API const FBeatMapPoint * ISongMapEvaluator::GetBeatAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661134)

<a id="sym-661735"></a>

## ISongMapEvaluator::GetMsPerBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 103 · prototype

```
UE_API float ISongMapEvaluator::GetMsPerBeatAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661135)

<a id="sym-661736"></a>

## ISongMapEvaluator::GetMsPerBeatAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 104 · prototype

```
UE_API float ISongMapEvaluator::GetMsPerBeatAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661136)

<a id="sym-661737"></a>

## ISongMapEvaluator::GetFractionalBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 105 · prototype

```
UE_API float ISongMapEvaluator::GetFractionalBeatAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661137)

<a id="sym-661738"></a>

## ISongMapEvaluator::GetFractionalBeatAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 106 · prototype

```
UE_API float ISongMapEvaluator::GetFractionalBeatAtTick(float Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661138)

<a id="sym-661739"></a>

## ISongMapEvaluator::GetBeatIndexAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 107 · prototype

```
UE_API int32 ISongMapEvaluator::GetBeatIndexAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661139)

<a id="sym-661740"></a>

## ISongMapEvaluator::GetBeatIndexAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 108 · prototype

```
UE_API int32 ISongMapEvaluator::GetBeatIndexAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661140)

<a id="sym-661741"></a>

## ISongMapEvaluator::GetBeatTypeAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 109 · prototype

```
UE_API EMusicalBeatType ISongMapEvaluator::GetBeatTypeAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661141)

<a id="sym-661742"></a>

## ISongMapEvaluator::GetBeatTypeAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 110 · prototype

```
UE_API EMusicalBeatType ISongMapEvaluator::GetBeatTypeAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661142)

<a id="sym-661743"></a>

## ISongMapEvaluator::GetBeatPointInfoAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 111 · prototype

```
UE_API const FBeatMapPoint * ISongMapEvaluator::GetBeatPointInfoAtTick(int32 Tick,int32 * PointIndex=nullptr) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661143)

<a id="sym-661744"></a>

## ISongMapEvaluator::GetBeatInPulseBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 113 · prototype

```
UE_API float ISongMapEvaluator::GetBeatInPulseBarAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661144)

<a id="sym-661745"></a>

## ISongMapEvaluator::GetBeatInPulseBarAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 114 · prototype

```
UE_API float ISongMapEvaluator::GetBeatInPulseBarAtTick(float Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661145)

<a id="sym-661746"></a>

## ISongMapEvaluator::GetNumBeatsInPulseBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 115 · prototype

```
UE_API int32 ISongMapEvaluator::GetNumBeatsInPulseBarAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661146)

<a id="sym-661747"></a>

## ISongMapEvaluator::GetNumBeatsInPulseBarAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 116 · prototype

```
UE_API int32 ISongMapEvaluator::GetNumBeatsInPulseBarAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661147)

<a id="sym-661748"></a>

## ISongMapEvaluator::BeatMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 117 · prototype

```
UE_API bool ISongMapEvaluator::BeatMapIsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661148)

<a id="sym-661749"></a>

## ISongMapEvaluator::GetStartBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 120 · prototype

```
UE_API int32 ISongMapEvaluator::GetStartBar() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661149)

Комментарий исходника

```
bars
```

<a id="sym-661750"></a>

## ISongMapEvaluator::GetNumTimeSignatureChanges

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 121 · prototype

```
UE_API int32 ISongMapEvaluator::GetNumTimeSignatureChanges() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661150)

<a id="sym-661751"></a>

## ISongMapEvaluator::GetTimeSignatureAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 122 · prototype

```
UE_API const FTimeSignature * ISongMapEvaluator::GetTimeSignatureAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661151)

<a id="sym-661752"></a>

## ISongMapEvaluator::GetTimeSignatureAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 123 · prototype

```
UE_API const FTimeSignature * ISongMapEvaluator::GetTimeSignatureAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661152)

<a id="sym-661753"></a>

## ISongMapEvaluator::GetTimeSignaturePointIndexForTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 124 · prototype

```
UE_API int32 ISongMapEvaluator::GetTimeSignaturePointIndexForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661153)

<a id="sym-661754"></a>

## ISongMapEvaluator::GetTimeSignatureAtBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 125 · prototype

```
UE_API const FTimeSignature * ISongMapEvaluator::GetTimeSignatureAtBar(int32 Bar) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661154)

<a id="sym-661755"></a>

## ISongMapEvaluator::GetTimeSignaturePointAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 126 · prototype

```
UE_API const FTimeSignaturePoint * ISongMapEvaluator::GetTimeSignaturePointAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661155)

<a id="sym-661756"></a>

## ISongMapEvaluator::GetTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 127 · prototype

```
UE_API const FTimeSignaturePoint * ISongMapEvaluator::GetTimeSignaturePoint(int32 PointIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661156)

<a id="sym-661757"></a>

## ISongMapEvaluator::GetTimeSignatureChangePointTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 128 · prototype

```
UE_API int32 ISongMapEvaluator::GetTimeSignatureChangePointTick(int32 PointIndex)
```

[Разбор связанной реализации](symbols-0662.md#sym-661157)

<a id="sym-661758"></a>

## ISongMapEvaluator::GetBarIncludingCountInAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 129 · prototype

```
UE_API float ISongMapEvaluator::GetBarIncludingCountInAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661158)

<a id="sym-661759"></a>

## ISongMapEvaluator::GetBarIncludingCountInAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 130 · prototype

```
UE_API float ISongMapEvaluator::GetBarIncludingCountInAtTick(float Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661159)

<a id="sym-661760"></a>

## ISongMapEvaluator::GetMsAtFractionalBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 131 · prototype

```
UE_API float ISongMapEvaluator::GetMsAtFractionalBarIncludingCountIn(float BarIncludingCountIn) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661160)

<a id="sym-661761"></a>

## ISongMapEvaluator::GetMsPerBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 132 · prototype

```
UE_API float ISongMapEvaluator::GetMsPerBarAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661161)

<a id="sym-661762"></a>

## ISongMapEvaluator::GetMsPerBarAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 133 · prototype

```
UE_API float ISongMapEvaluator::GetMsPerBarAtTick(float Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661162)

<a id="sym-661763"></a>

## ISongMapEvaluator::BarMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 134 · prototype

```
UE_API bool ISongMapEvaluator::BarMapIsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661163)

<a id="sym-661764"></a>

## ISongMapEvaluator::TickToMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 135 · prototype

```
UE_API FMusicTimestamp ISongMapEvaluator::TickToMusicTimestamp(float Tick,int32 * OutBeatsPerBar=nullptr) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661164)

<a id="sym-661765"></a>

## ISongMapEvaluator::BarIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 136 · prototype

```
UE_API int32 ISongMapEvaluator::BarIncludingCountInToTick(int32 BarIndex,int32 * OutBeatsPerBar=nullptr,int32 * OutTicksPerBeat=nullptr) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661165)

<a id="sym-661766"></a>

## ISongMapEvaluator::BarBeatTickIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 137 · prototype

```
UE_API int32 ISongMapEvaluator::BarBeatTickIncludingCountInToTick(int32 BarIndex,int32 BeatInBar,int32 TickInBeat) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661166)

<a id="sym-661767"></a>

## ISongMapEvaluator::FractionalBarIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 138 · prototype

```
UE_API float ISongMapEvaluator::FractionalBarIncludingCountInToTick(float FractionalBarIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661167)

<a id="sym-661768"></a>

## ISongMapEvaluator::FractionalBeatIncludingCountInToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 139 · prototype

```
UE_API float ISongMapEvaluator::FractionalBeatIncludingCountInToTick(float FractionalBeatIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661168)

<a id="sym-661769"></a>

## ISongMapEvaluator::TickToBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 140 · prototype

```
UE_API int32 ISongMapEvaluator::TickToBarIncludingCountIn(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661169)

<a id="sym-661770"></a>

## ISongMapEvaluator::TickToFractionalBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 141 · prototype

```
UE_API float ISongMapEvaluator::TickToFractionalBarIncludingCountIn(float Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661170)

<a id="sym-661771"></a>

## ISongMapEvaluator::TickToBarBeatTickIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 142 · prototype

```
UE_API void ISongMapEvaluator::TickToBarBeatTickIncludingCountIn(int32 RawTick,int32 & OutBarIndex,int32 & OutBeatInBar,int32 & OutTickIndexInBeat,int32 * OutBeatsPerBar=nullptr,int32 * OutTicksPerBeat=nullptr) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661171)

<a id="sym-661772"></a>

## ISongMapEvaluator::CalculateMidiTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 143 · prototype

```
UE_API int32 ISongMapEvaluator::CalculateMidiTick(const FMusicTimestamp & Timestamp,const EMidiClockSubdivisionQuantization Quantize) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661175)

<a id="sym-661773"></a>

## ISongMapEvaluator::SubdivisionToMidiTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 144 · prototype

```
UE_API int32 ISongMapEvaluator::SubdivisionToMidiTicks(const EMidiClockSubdivisionQuantization Division,const int32 AtTick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661176)

<a id="sym-661774"></a>

## ISongMapEvaluator::MusicTimestampToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 145 · prototype

```
UE_API float ISongMapEvaluator::MusicTimestampToTick(const FMusicTimestamp & Timestamp) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661177)

<a id="sym-661775"></a>

## ISongMapEvaluator::MusicTimestampBarToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 146 · prototype

```
UE_API int32 ISongMapEvaluator::MusicTimestampBarToTick(int32 BarNumber,int32 * OutBeatsPerBar=nullptr,int32 * OutTicksPerBeat=nullptr) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661178)

<a id="sym-661776"></a>

## ISongMapEvaluator::GetSections

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 149 · prototype

```
UE_API const TArray<FSongSection> & ISongMapEvaluator::GetSections() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661179)

Комментарий исходника

```
sections
```

<a id="sym-661777"></a>

## ISongMapEvaluator::GetNumSections

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 150 · prototype

```
UE_API int32 ISongMapEvaluator::GetNumSections() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661180)

<a id="sym-661778"></a>

## ISongMapEvaluator::GetSectionStartMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 151 · prototype

```
UE_API float ISongMapEvaluator::GetSectionStartMsAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661188)

<a id="sym-661779"></a>

## ISongMapEvaluator::GetSectionEndMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 152 · prototype

```
UE_API float ISongMapEvaluator::GetSectionEndMsAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661189)

<a id="sym-661780"></a>

## ISongMapEvaluator::GetSectionAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 153 · prototype

```
UE_API const FSongSection * ISongMapEvaluator::GetSectionAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661181)

<a id="sym-661781"></a>

## ISongMapEvaluator::GetSectionAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 154 · prototype

```
UE_API const FSongSection * ISongMapEvaluator::GetSectionAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661182)

<a id="sym-661782"></a>

## ISongMapEvaluator::GetSectionIndexAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 155 · prototype

```
UE_API int32 ISongMapEvaluator::GetSectionIndexAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661183)

<a id="sym-661783"></a>

## ISongMapEvaluator::GetSectionWithName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 156 · prototype

```
UE_API const FSongSection * ISongMapEvaluator::GetSectionWithName(const FString & Name) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661184)

<a id="sym-661784"></a>

## ISongMapEvaluator::GetSectionNameAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 157 · prototype

```
UE_API FString ISongMapEvaluator::GetSectionNameAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661185)

<a id="sym-661785"></a>

## ISongMapEvaluator::GetSectionNameAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 158 · prototype

```
UE_API FString ISongMapEvaluator::GetSectionNameAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661186)

<a id="sym-661786"></a>

## ISongMapEvaluator::GetSectionLengthMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 159 · prototype

```
UE_API float ISongMapEvaluator::GetSectionLengthMsAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661187)

<a id="sym-661787"></a>

## ISongMapEvaluator::GetSectionLengthMsAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 160 · prototype

```
UE_API float ISongMapEvaluator::GetSectionLengthMsAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661190)

<a id="sym-661788"></a>

## ISongMapEvaluator::SectionMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 161 · prototype

```
UE_API bool ISongMapEvaluator::SectionMapIsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661191)

<a id="sym-661789"></a>

## ISongMapEvaluator::GetChordAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 164 · prototype

```
UE_API const FChordMapPoint * ISongMapEvaluator::GetChordAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661192)

Комментарий исходника

```
chords
```

<a id="sym-661790"></a>

## ISongMapEvaluator::GetChordAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 165 · prototype

```
UE_API const FChordMapPoint * ISongMapEvaluator::GetChordAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661193)

<a id="sym-661791"></a>

## ISongMapEvaluator::GetChordNameAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 166 · prototype

```
UE_API FName ISongMapEvaluator::GetChordNameAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661194)

<a id="sym-661792"></a>

## ISongMapEvaluator::GetChordNameAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 167 · prototype

```
UE_API FName ISongMapEvaluator::GetChordNameAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661195)

<a id="sym-661793"></a>

## ISongMapEvaluator::GetChordLengthMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 168 · prototype

```
UE_API float ISongMapEvaluator::GetChordLengthMsAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661196)

<a id="sym-661794"></a>

## ISongMapEvaluator::GetChordLengthMsAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 169 · prototype

```
UE_API float ISongMapEvaluator::GetChordLengthMsAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661197)

<a id="sym-661795"></a>

## ISongMapEvaluator::ChordMapIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 170 · prototype

```
UE_API bool ISongMapEvaluator::ChordMapIsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661198)

<a id="sym-661796"></a>

## ISongMapEvaluator::GetSongLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 173 · prototype

```
UE_API float ISongMapEvaluator::GetSongLengthMs() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661112)

Комментарий исходника

```
length
```

<a id="sym-661797"></a>

## ISongMapEvaluator::GetSongLengthBeats

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 174 · prototype

```
UE_API int32 ISongMapEvaluator::GetSongLengthBeats() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661113)

<a id="sym-661798"></a>

## ISongMapEvaluator::GetSongLengthFractionalBars

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 175 · prototype

```
UE_API float ISongMapEvaluator::GetSongLengthFractionalBars() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661114)

<a id="sym-661799"></a>

## ISongMapEvaluator::LengthIsAPerfectSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 176 · prototype

```
UE_API bool ISongMapEvaluator::LengthIsAPerfectSubdivision() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661115)

<a id="sym-661800"></a>

## ISongMapEvaluator::GetSongLengthString

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 177 · prototype

```
UE_API FString ISongMapEvaluator::GetSongLengthString() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661122)

<a id="sym-661801"></a>

## ISongMapEvaluator::QuantizeTickToAnyNearestSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 179 · prototype

```
UE_API int32 ISongMapEvaluator::QuantizeTickToAnyNearestSubdivision(int32 InTick,EMidiFileQuantizeDirection Direction,EMidiClockSubdivisionQuantization & Division) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661116)

<a id="sym-661802"></a>

## ISongMapEvaluator::QuantizeTickToNearestSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 180 · prototype

```
UE_API int32 ISongMapEvaluator::QuantizeTickToNearestSubdivision(int32 InTick,EMidiFileQuantizeDirection Direction,EMidiClockSubdivisionQuantization Division) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661118)

<a id="sym-661803"></a>

## ISongMapEvaluator::GetTicksForNearestSubdivision

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 181 · prototype

```
UE_API void ISongMapEvaluator::GetTicksForNearestSubdivision(int32 InTick,EMidiClockSubdivisionQuantization Division,int32 & LowerTick,int32 & UpperTick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661119)

<a id="sym-661804"></a>

## ISongMapEvaluator::GetSongLengthData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 183 · prototype

```
const FSongLengthData & ISongMapEvaluator::GetSongLengthData() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661805"></a>

## ISongMapEvaluator::GetMusicalTimeAtSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 186 · prototype

```
UE_API FMusicalTime ISongMapEvaluator::GetMusicalTimeAtSeconds(double Seconds) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661120)

Комментарий исходника

```
engine level music types
```

<a id="sym-661806"></a>

## ISongMapEvaluator::GetMusicalTimeAtFractionalBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 187 · prototype

```
UE_API FMusicalTime ISongMapEvaluator::GetMusicalTimeAtFractionalBar(float Bars) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661121)

<a id="sym-661807"></a>

## ISongMapEvaluator::GetTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 192 · prototype

```
const FTempoMap & ISongMapEvaluator::GetTempoMap() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661808"></a>

## ISongMapEvaluator::GetBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 193 · prototype

```
const FBeatMap & ISongMapEvaluator::GetBeatMap() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661809"></a>

## ISongMapEvaluator::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 194 · prototype

```
const FBarMap & ISongMapEvaluator::GetBarMap() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661810"></a>

## ISongMapEvaluator::GetSectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 195 · prototype

```
const FSectionMap & ISongMapEvaluator::GetSectionMap() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661811"></a>

## ISongMapEvaluator::GetChordMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 196 · prototype

```
const FChordProgressionMap & ISongMapEvaluator::GetChordMap() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-661812"></a>

## FSongMaps::FSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 217 · prototype

```
UE_API FSongMaps::FSongMaps()
```

[Разбор связанной реализации](symbols-0662.md#sym-661086)

<a id="sym-661813"></a>

## FSongMaps::FSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 218 · prototype

```
UE_API FSongMaps::FSongMaps(float Bpm,int32 TimeSigNumerator,int32 TimeSigDenominator)
```

[Разбор связанной реализации](symbols-0662.md#sym-661087)

<a id="sym-661814"></a>

## FSongMaps::FSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 219 · prototype

```
UE_API FSongMaps::FSongMaps(const ISongMapEvaluator & Other)
```

[Разбор связанной реализации](symbols-0662.md#sym-661088)

<a id="sym-661815"></a>

## FSongMaps::~FSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 220 · prototype

```
FSongMaps::~FSongMaps()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661816"></a>

## FSongMaps::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 222 · prototype

```
UE_API bool FSongMaps::operator ==(const FSongMaps & Other) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661089)

<a id="sym-661817"></a>

## FSongMaps::Init

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 224 · prototype

```
UE_API void FSongMaps::Init(int32 InTicksPerQuarterNote)
```

[Разбор связанной реализации](symbols-0662.md#sym-661090)

<a id="sym-661818"></a>

## FSongMaps::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 225 · prototype

```
UE_API void FSongMaps::Copy(const ISongMapEvaluator & Other,int32 StartTick=0,int32 EndTick=std::numeric_limits<int32>::max ())
```

[Разбор связанной реализации](symbols-0662.md#sym-661091)

<a id="sym-661819"></a>

## FSongMaps::LoadFromStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 228 · prototype

```
UE_API bool FSongMaps::LoadFromStdMidiFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0662.md#sym-661092)

Комментарий исходника

```
For importing...
```

<a id="sym-661820"></a>

## FSongMaps::LoadFromStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 229 · prototype

```
UE_API bool FSongMaps::LoadFromStdMidiFile(void * Buffer,int32 BufferSize,const FString & Filename)
```

[Разбор связанной реализации](symbols-0662.md#sym-661093)

<a id="sym-661821"></a>

## FSongMaps::LoadFromStdMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 230 · prototype

```
UE_API bool FSongMaps::LoadFromStdMidiFile(TSharedPtr<FArchive> Archive,const FString & Filename)
```

[Разбор связанной реализации](symbols-0662.md#sym-661094)

<a id="sym-661822"></a>

## FSongMaps::FillInFrameBasedMusicMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 233 · prototype

```
UE_API void FSongMaps::FillInFrameBasedMusicMap(UFrameBasedMusicMap * Map) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661095)

Комментарий исходника

```
** BEGIN Support for IMusicMapSource
```

<a id="sym-661823"></a>

## FSongMaps::GetTrackNames

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 237 · function

```
TArray<FString> & FSongMaps::GetTrackNames()
```

Границы Ctags · строки 237–237

```
237 Возвращает TrackNames
```

<a id="sym-661824"></a>

## FSongMaps::GetTrackNames

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 238 · function

```
const TArray<FString> & FSongMaps::GetTrackNames() const
```

Границы Ctags · строки 238–238

```
238 Возвращает TrackNames
```

<a id="sym-661825"></a>

## FSongMaps::GetTrackName

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 239 · prototype

```
UE_API FString FSongMaps::GetTrackName(int32 Index) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661107)

<a id="sym-661826"></a>

## FSongMaps::TrackNamesIsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 240 · function

```
bool FSongMaps::TrackNamesIsEmpty() const
```

Возвращает результат TrackNames.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает TrackNames.IsEmpty()
```

<a id="sym-661827"></a>

## FSongMaps::EmptyTrackNames

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 241 · function

```
void FSongMaps::EmptyTrackNames()
```

Передаёт управление TrackNames.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–241

```
241 Вызывает TrackNames.Empty()
```

<a id="sym-661828"></a>

## FSongMaps::EmptyTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 243 · function

```
void FSongMaps::EmptyTempoMap()
```

Передаёт управление TempoMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–243

```
243 Вызывает TempoMap.Empty()
```

<a id="sym-661829"></a>

## FSongMaps::EmptyBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 244 · function

```
void FSongMaps::EmptyBeatMap()
```

Передаёт управление BeatMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–244

```
244 Вызывает BeatMap.Empty()
```

<a id="sym-661830"></a>

## FSongMaps::EmptyBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 245 · function

```
void FSongMaps::EmptyBarMap()
```

Передаёт управление BarMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–245

```
245 Вызывает BarMap.Empty()
```

<a id="sym-661831"></a>

## FSongMaps::SetLengthTotalBars

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 246 · prototype

```
UE_API void FSongMaps::SetLengthTotalBars(int32 Bars)
```

[Разбор связанной реализации](symbols-0662.md#sym-661172)

<a id="sym-661832"></a>

## FSongMaps::EmptySectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 247 · function

```
void FSongMaps::EmptySectionMap()
```

Передаёт управление SectionMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–247

```
247 Вызывает SectionMap.Empty()
```

<a id="sym-661833"></a>

## FSongMaps::EmptyChordMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 248 · function

```
void FSongMaps::EmptyChordMap()
```

Передаёт управление ChordMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–248

```
248 Вызывает ChordMap.Empty()
```

<a id="sym-661834"></a>

## FSongMaps::EmptyAllMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 250 · prototype

```
UE_API void FSongMaps::EmptyAllMaps()
```

[Разбор связанной реализации](symbols-0662.md#sym-661098)

<a id="sym-661835"></a>

## FSongMaps::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 251 · prototype

```
UE_API bool FSongMaps::IsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661099)

<a id="sym-661836"></a>

## FSongMaps::GetTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 254 · function

```
const FTempoMap & FSongMaps::GetTempoMap() const
```

Границы Ctags · строки 254–254

```
254 Возвращает TempoMap
```

<a id="sym-661837"></a>

## FSongMaps::GetBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 255 · function

```
const FBeatMap & FSongMaps::GetBeatMap() const
```

Границы Ctags · строки 255–255

```
255 Возвращает BeatMap
```

<a id="sym-661838"></a>

## FSongMaps::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 256 · function

```
const FBarMap & FSongMaps::GetBarMap() const
```

Границы Ctags · строки 256–256

```
256 Возвращает BarMap
```

<a id="sym-661839"></a>

## FSongMaps::GetSectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 257 · function

```
const FSectionMap & FSongMaps::GetSectionMap() const
```

Границы Ctags · строки 257–257

```
257 Возвращает SectionMap
```

<a id="sym-661840"></a>

## FSongMaps::GetChordMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 258 · function

```
const FChordProgressionMap & FSongMaps::GetChordMap() const
```

Границы Ctags · строки 258–258

```
258 Возвращает ChordMap
```

<a id="sym-661841"></a>

## FSongMaps::GetSongLengthData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 259 · function

```
const FSongLengthData & FSongMaps::GetSongLengthData() const
```

Границы Ctags · строки 259–259

```
259 Возвращает LengthData
```

<a id="sym-661842"></a>

## FSongMaps::GetTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 262 · function

```
FTempoMap & FSongMaps::GetTempoMap()
```

Границы Ctags · строки 262–262

```
262 Возвращает TempoMap
```

<a id="sym-661843"></a>

## FSongMaps::GetBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 263 · function

```
FBeatMap & FSongMaps::GetBeatMap()
```

Границы Ctags · строки 263–263

```
263 Возвращает BeatMap
```

<a id="sym-661844"></a>

## FSongMaps::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 264 · function

```
FBarMap & FSongMaps::GetBarMap()
```

Границы Ctags · строки 264–264

```
264 Возвращает BarMap
```

<a id="sym-661845"></a>

## FSongMaps::GetSectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 265 · function

```
FSectionMap & FSongMaps::GetSectionMap()
```

Границы Ctags · строки 265–265

```
265 Возвращает SectionMap
```

<a id="sym-661846"></a>

## FSongMaps::GetChordMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 266 · function

```
FChordProgressionMap & FSongMaps::GetChordMap()
```

Границы Ctags · строки 266–266

```
266 Возвращает ChordMap
```

<a id="sym-661847"></a>

## FSongMaps::GetSongLengthData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 267 · function

```
FSongLengthData & FSongMaps::GetSongLengthData()
```

Границы Ctags · строки 267–267

```
267 Возвращает LengthData
```

<a id="sym-661848"></a>

## FSongMaps::GetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 269 · function

```
int32 FSongMaps::GetTicksPerQuarterNote() const
```

AST · строки 269–269

```
269 Возвращает TicksPerQuarterNote
```

<a id="sym-661849"></a>

## FSongMaps::SetStartBar

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 271 · prototype

```
UE_API void FSongMaps::SetStartBar(int32 StartBar)
```

[Разбор связанной реализации](symbols-0662.md#sym-661100)

<a id="sym-661850"></a>

## FSongMaps::SetSongLengthTicks

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 272 · prototype

```
UE_API void FSongMaps::SetSongLengthTicks(int32 NewLengthTicks)
```

[Разбор связанной реализации](symbols-0662.md#sym-661101)

<a id="sym-661851"></a>

## FSongMaps::FinalizeBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 273 · prototype

```
UE_API void FSongMaps::FinalizeBarMap(int32 InLastTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661102)

<a id="sym-661852"></a>

## FSongMaps::AddTempoChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 275 · prototype

```
UE_API void FSongMaps::AddTempoChange(int32 Tick,float TempoBPM)
```

[Разбор связанной реализации](symbols-0662.md#sym-661173)

<a id="sym-661853"></a>

## FSongMaps::AddTimeSigChange

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 276 · prototype

```
UE_API void FSongMaps::AddTimeSigChange(int32 Tick,int32 TimeSigNum,int32 TimeSigDenom)
```

[Разбор связанной реализации](symbols-0662.md#sym-661174)

<a id="sym-661854"></a>

## FSongMaps::AddTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 278 · prototype

```
UE_API bool FSongMaps::AddTempoInfoPoint(int32 MicrosecondsPerQuarterNote,int32 Tick,bool SortNow=true)
```

[Разбор связанной реализации](symbols-0662.md#sym-661103)

<a id="sym-661855"></a>

## FSongMaps::AddTimeSignatureAtBarIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 279 · prototype

```
UE_API bool FSongMaps::AddTimeSignatureAtBarIncludingCountIn(int32 BarIndex,int32 InNumerator,int32 InDenominator,bool SortNow=true,bool FailOnError=true)
```

[Разбор связанной реализации](symbols-0662.md#sym-661104)

<a id="sym-661856"></a>

## FSongMaps::GetMutableTimeSignaturePoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 280 · prototype

```
UE_API FTimeSignaturePoint * FSongMaps::GetMutableTimeSignaturePoint(int32 PointIndex)
```

[Разбор связанной реализации](symbols-0662.md#sym-661105)

<a id="sym-661857"></a>

## FSongMaps::StringLengthToMT

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 306 · prototype

```
UE_API void FSongMaps::StringLengthToMT(const FString & LengthString,int32 & OutBars,int32 & OutTicks)
```

[Разбор связанной реализации](symbols-0662.md#sym-661106)

<a id="sym-661858"></a>

## FSongMaps::ReadWithReader

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 307 · prototype

```
UE_API bool FSongMaps::ReadWithReader(FStdMidiFileReader & Reader)
```

[Разбор связанной реализации](symbols-0662.md#sym-661097)

<a id="sym-661859"></a>

## FSongMaps::FinalizeRead

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 308 · prototype

```
UE_API bool FSongMaps::FinalizeRead(IMidiReader * Reader)
```

[Разбор связанной реализации](symbols-0662.md#sym-661096)

<a id="sym-661860"></a>

## FSongMapsWithAlternateTempoSource::FSongMapsWithAlternateTempoSource

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 314 · function

```
FSongMapsWithAlternateTempoSource::FSongMapsWithAlternateTempoSource(const TSharedPtr<const ISongMapEvaluator> & SongMapsWithTempo,const TSharedPtr<const ISongMapEvaluator> & SongMapsWithOthers)
```

AST · строки 314–317

```
315 Инициализирует — : SongMapsWithTempoMap(SongMapsWithTempo) , SongMapsWithOtherMaps(SongMapsWithOthers)
317 Пустое тело функции.
```

<a id="sym-661861"></a>

## FSongMapsWithAlternateTempoSource::FSongMapsWithAlternateTempoSource

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 319 · function

```
FSongMapsWithAlternateTempoSource::FSongMapsWithAlternateTempoSource(const TSharedPtr<const ISongMapEvaluator> & SongMaps)
```

AST · строки 319–323

```
320 Инициализирует — : SongMapsWithTempoMap(SongMaps) , SongMapsWithOtherMaps(SongMaps)
322 Пустое тело функции.
```

<a id="sym-661862"></a>

## FSongMapsWithAlternateTempoSource::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 325 · function

```
FSongMapsWithAlternateTempoSource & FSongMapsWithAlternateTempoSource::operator =(const TSharedPtr<const FSongMapsWithAlternateTempoSource> & Other)
```

Границы Ctags · строки 325–330

```
327 Записывает в SongMapsWithTempoMap значение Other->SongMapsWithTempoMap
328 Записывает в SongMapsWithOtherMaps значение Other->SongMapsWithOtherMaps
329 Возвращает *this
```

<a id="sym-661863"></a>

## FSongMapsWithAlternateTempoSource::~FSongMapsWithAlternateTempoSource

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 332 · prototype

```
FSongMapsWithAlternateTempoSource::~FSongMapsWithAlternateTempoSource()
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661864"></a>

## FSongMapsWithAlternateTempoSource::operator bool

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 334 · function

```
FSongMapsWithAlternateTempoSource::operator bool() const
```

Границы Ctags · строки 334–337

```
336 Возвращает SongMapsWithTempoMap.IsValid() && SongMapsWithOtherMaps.IsValid()
```

<a id="sym-661865"></a>

## FSongMapsWithAlternateTempoSource::GetSongMapsWithTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 339 · function

```
const TSharedPtr<const ISongMapEvaluator> & FSongMapsWithAlternateTempoSource::GetSongMapsWithTempoMap() const
```

Границы Ctags · строки 339–339

```
339 Возвращает SongMapsWithTempoMap
```

<a id="sym-661866"></a>

## FSongMapsWithAlternateTempoSource::GetSongMapsWithOtherMaps

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 340 · function

```
const TSharedPtr<const ISongMapEvaluator> & FSongMapsWithAlternateTempoSource::GetSongMapsWithOtherMaps() const
```

Границы Ctags · строки 340–340

```
340 Возвращает SongMapsWithOtherMaps
```

<a id="sym-661867"></a>

## FSongMapsWithAlternateTempoSource::AllMapsHaveOneSource

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 342 · function

```
bool FSongMapsWithAlternateTempoSource::AllMapsHaveOneSource() const
```

Результат определяет оператор == для левого операнда SongMapsWithTempoMap и правого операнда SongMapsWithOtherMaps.

AST · строки 342–342

```
342 Возвращает SongMapsWithTempoMap == SongMapsWithOtherMaps
```

<a id="sym-661868"></a>

## FSongMapsWithAlternateTempoSource::GetTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 345 · prototype

```
UE_API const FTempoMap & FSongMapsWithAlternateTempoSource::GetTempoMap() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661199)

<a id="sym-661869"></a>

## FSongMapsWithAlternateTempoSource::GetBeatMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 346 · prototype

```
UE_API const FBeatMap & FSongMapsWithAlternateTempoSource::GetBeatMap() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661200)

<a id="sym-661870"></a>

## FSongMapsWithAlternateTempoSource::GetBarMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 347 · prototype

```
UE_API const FBarMap & FSongMapsWithAlternateTempoSource::GetBarMap() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661201)

<a id="sym-661871"></a>

## FSongMapsWithAlternateTempoSource::GetSectionMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 348 · prototype

```
UE_API const FSectionMap & FSongMapsWithAlternateTempoSource::GetSectionMap() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661202)

<a id="sym-661872"></a>

## FSongMapsWithAlternateTempoSource::GetChordMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 349 · prototype

```
UE_API const FChordProgressionMap & FSongMapsWithAlternateTempoSource::GetChordMap() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661203)

<a id="sym-661873"></a>

## FSongMapsWithAlternateTempoSource::GetSongLengthData

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/SongMaps.h, строка 350 · prototype

```
UE_API const FSongLengthData & FSongMapsWithAlternateTempoSource::GetSongLengthData() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661204)

<a id="sym-661874"></a>

## FTempoInfoPoint::FTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 22 · function

```
FTempoInfoPoint::FTempoInfoPoint()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-661875"></a>

## FTempoInfoPoint::FTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 25 · function

```
FTempoInfoPoint::FTempoInfoPoint(float InMs,int32 InMidiTempo,int32 InStartTick,int32 InLengthTicks=1)
```

AST · строки 25–30

```
26 Инициализирует — : FMusicMapTimespanBase(InStartTick, InLengthTicks) , Ms(InMs) , MidiTempo(InMidiTempo)
29 Пустое тело функции.
```

<a id="sym-661876"></a>

## FTempoInfoPoint::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 32 · function

```
bool FTempoInfoPoint::operator ==(const FTempoInfoPoint & Other) const
```

AST · строки 32–35

```
34 Возвращает Ms == Other.Ms && MidiTempo == Other.MidiTempo
```

<a id="sym-661877"></a>

## FTempoInfoPoint::GetBPM

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 37 · function

```
float FTempoInfoPoint::GetBPM() const
```

Возвращает результат Harmonix::Midi::Constants::MidiTempoToBPM с аргументами MidiTempo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Harmonix::Midi::Constants::MidiTempoToBPM(MidiTempo)
```

<a id="sym-661878"></a>

## FTempoInfoPoint::GetMsPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 39 · function

```
float FTempoInfoPoint::GetMsPerQuarterNote() const
```

AST · строки 39–39

```
39 Возвращает (float)MidiTempo / 1000.0f
```

<a id="sym-661879"></a>

## FTempoInfoPoint::TimeLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 48 · function

```
bool FTempoInfoPoint::TimeLessThan::operator ()(float InMs,const FTempoInfoPoint & Point) const
```

Результат определяет оператор < для левого операнда InMs и правого операнда Point.Ms.

AST · строки 48–48

```
48 Возвращает InMs < Point.Ms
```

<a id="sym-661880"></a>

## FTempoInfoPoint::TimeLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 49 · function

```
bool FTempoInfoPoint::TimeLessThan::operator ()(const FTempoInfoPoint & Point,float InMs) const
```

Результат определяет оператор < для левого операнда Point.Ms и правого операнда InMs.

AST · строки 49–49

```
49 Возвращает Point.Ms < InMs
```

<a id="sym-661881"></a>

## FTempoInfoPoint::TimeLessThan::operator ()

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 50 · function

```
bool FTempoInfoPoint::TimeLessThan::operator ()(const FTempoInfoPoint & PointA,const FTempoInfoPoint & PointB) const
```

Результат определяет оператор < для левого операнда PointA.Ms и правого операнда PointB.Ms.

AST · строки 50–50

```
50 Возвращает PointA.Ms < PointB.Ms
```

<a id="sym-661882"></a>

## FTempoMap::FTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 68 · function

```
FTempoMap::FTempoMap()
```

AST · строки 68–70

```
69 Инициализирует — : TicksPerQuarterNote(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
70 Пустое тело функции.
```

<a id="sym-661883"></a>

## FTempoMap::~FTempoMap

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 71 · prototype

```
FTempoMap::~FTempoMap()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-661884"></a>

## FTempoMap::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 73 · prototype

```
UE_API bool FTempoMap::operator ==(const FTempoMap & Other) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661208)

<a id="sym-661885"></a>

## FTempoMap::Empty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 75 · prototype

```
UE_API void FTempoMap::Empty()
```

[Разбор связанной реализации](symbols-0662.md#sym-661209)

<a id="sym-661886"></a>

## FTempoMap::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 76 · prototype

```
UE_API void FTempoMap::Copy(const FTempoMap & Other,int32 StartTick=0,int32 EndTick=std::numeric_limits<int32>::max ())
```

[Разбор связанной реализации](symbols-0662.md#sym-661210)

<a id="sym-661887"></a>

## FTempoMap::IsEmpty

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 77 · prototype

```
UE_API bool FTempoMap::IsEmpty() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661211)

<a id="sym-661888"></a>

## FTempoMap::SetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 80 · function

```
void FTempoMap::SetTicksPerQuarterNote(int32 InTicksPerQuarterNote)
```

Выполняет присваивание TicksPerQuarterNote из InTicksPerQuarterNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
```

<a id="sym-661889"></a>

## FTempoMap::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 86 · prototype

```
UE_API float FTempoMap::TickToMs(float Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661212)

Комментарий исходника

```
Get the time (in milliseconds) at a given tick:
```

<a id="sym-661890"></a>

## FTempoMap::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 99 · prototype

```
UE_API float FTempoMap::TickToMs(float Tick,int32 Index,int32 * NextIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661213)

Комментарий исходника

```
Get the time (in milliseconds) at the given tick.

This flavor of the function can speed up iteration through midi data
when you might be making many calls to TickToMs in a row with sequencial 
tick numbers.

@param Tick Midi tick position
@param Index The index of the tempo point to be checked first.
@param NextIndex Filles in with the tempo point most likely to contain the next tick you are likely to request.
```

<a id="sym-661891"></a>

## FTempoMap::MsToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 102 · prototype

```
UE_API float FTempoMap::MsToTick(float TimeMs) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661215)

Комментарий исходника

```
Get the tick at a given time (in milliseconds)
```

<a id="sym-661892"></a>

## FTempoMap::MsToTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 115 · prototype

```
UE_API float FTempoMap::MsToTick(float TimeMs,int32 Index,int32 * NextIndex) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661216)

Комментарий исходника

```
Get the tick at the given millisecond.

This flavor of the function can speed up iteration through midi data
when you might be making many calls to MsToTick in a row with sequencial 
times.

@param TimeMs Millisecond
@param Index The index of the tempo point to be checked first.
@param NextIndex Fills in with the tempo point most likely to contain the next tick you are likely to request.
```

<a id="sym-661893"></a>

## FTempoMap::GetMsPerQuarterNoteAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 118 · prototype

```
UE_API float FTempoMap::GetMsPerQuarterNoteAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661205)

Комментарий исходника

```
Get the tempo in ms/quarter-note
```

<a id="sym-661894"></a>

## FTempoMap::GetMicrosecondsPerQuarterNoteAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 121 · prototype

```
UE_API int32 FTempoMap::GetMicrosecondsPerQuarterNoteAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661206)

Комментарий исходника

```
Get the tempo in us/quarter-note
```

<a id="sym-661895"></a>

## FTempoMap::GetTempoAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 124 · prototype

```
UE_API float FTempoMap::GetTempoAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661207)

Комментарий исходника

```
Get the tempo in beats (quarter-notes)/min
```

<a id="sym-661896"></a>

## FTempoMap::GetTempoPointAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 127 · prototype

```
UE_API const FTempoInfoPoint * FTempoMap::GetTempoPointAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661220)

Комментарий исходника

```
Get the tempo info point
```

<a id="sym-661897"></a>

## FTempoMap::GetTempoPointIndexAtTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 130 · prototype

```
UE_API int32 FTempoMap::GetTempoPointIndexAtTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661221)

Комментарий исходника

```
Get the tempo info point
```

<a id="sym-661898"></a>

## FTempoMap::GetNumTempoChangePoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 133 · prototype

```
UE_API int32 FTempoMap::GetNumTempoChangePoints() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661222)

Комментарий исходника

```
The number of 'tempo events' in the song
```

<a id="sym-661899"></a>

## FTempoMap::GetTempoChangePointTick

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 136 · prototype

```
UE_API int32 FTempoMap::GetTempoChangePointTick(int32 Index) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661223)

Комментарий исходника

```
Return the tick of the nth tempo change point.
```

<a id="sym-661900"></a>

## FTempoMap::Finalize

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 139 · prototype

```
UE_API void FTempoMap::Finalize(int32 LastTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661224)

Комментарий исходника

```
Call when you're done changing it
```

<a id="sym-661901"></a>

## FTempoMap::AddTempoInfoPoint

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 141 · prototype

```
UE_API bool FTempoMap::AddTempoInfoPoint(int32 MicrosecondsPerQuarterNote,int32 Tick,bool SortNow=true)
```

[Разбор связанной реализации](symbols-0662.md#sym-661218)

<a id="sym-661902"></a>

## FTempoMap::WipeTempoInfoPoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 144 · prototype

```
UE_API void FTempoMap::WipeTempoInfoPoints(int32 Tick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661219)

Комментарий исходника

```
Remove every point from the given tick onward
```

<a id="sym-661903"></a>

## FTempoMap::SupplyDefault

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 147 · prototype

```
UE_API void FTempoMap::SupplyDefault()
```

[Разбор связанной реализации](symbols-0662.md#sym-661226)

Комментарий исходника

```
if there are no points, supply a default tempo of 120.
```

<a id="sym-661904"></a>

## FTempoMap::GetTempoPoints

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 150 · function

```
const TArray<FTempoInfoPoint> & FTempoMap::GetTempoPoints() const
```

Границы Ctags · строки 150–150

```
150 Возвращает Points
```

<a id="sym-661905"></a>

## FTempoMap::GetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 152 · function

```
int32 FTempoMap::GetTicksPerQuarterNote() const
```

AST · строки 152–152

```
152 Возвращает TicksPerQuarterNote
```

<a id="sym-661906"></a>

## FTempoMap::PointIndexForTime

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 163 · prototype

```
UE_API int32 FTempoMap::PointIndexForTime(float TimeMs) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661225)

Комментарий исходника

```
Given a time, find the TempoInfoPoint at or before it.
```

<a id="sym-661907"></a>

## FTempoMap::TickToMsInternal

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 167 · prototype

```
UE_API float FTempoMap::TickToMsInternal(float Tick,const FTempoInfoPoint & prevTempoInfoPoint) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661214)

Комментарий исходника

```
Assuming prevInfoPoint is the last TempoInfoPoint before tick,
calculate tick as time in ms
```

<a id="sym-661908"></a>

## FTempoMap::MsToTickInternal

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidi/TempoMap.h, строка 168 · prototype

```
UE_API float FTempoMap::MsToTickInternal(float TimeMs,const FTempoInfoPoint & prevTempoInfoPoint) const
```

[Разбор связанной реализации](symbols-0662.md#sym-661217)

<a id="sym-661909"></a>

## FHarmonixMidiModule::StartupModule

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidiModule.h, строка 10 · prototype

```
void FHarmonixMidiModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-661910"></a>

## FHarmonixMidiModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixMidi/Public/HarmonixMidiModule.h, строка 11 · prototype

```
void FHarmonixMidiModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0662.md#sym-661228)

<a id="sym-661911"></a>

## UAssetDefinition_MidiFile::GetAssetClass

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MidiFile::GetAssetClass() const
```

Возвращает результат UMidiFile::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UMidiFile::StaticClass()
```

<a id="sym-661912"></a>

## UAssetDefinition_MidiFile::GetAssetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 28 · function

```
FText UAssetDefinition_MidiFile::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "MIDIFileDefinition", "Standard MIDI File". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает NSLOCTEXT("AssetTypeActions", "MIDIFileDefinition", "Standard MIDI File")
```

<a id="sym-661913"></a>

## UAssetDefinition_MidiFile::GetAssetColor

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 33 · function

```
FLinearColor UAssetDefinition_MidiFile::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 0.5f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает FLinearColor(1.0f, 0.5f, 0.0f)
```

<a id="sym-661914"></a>

## UAssetDefinition_MidiFile::GetAssetCategories

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 39 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MidiFile::GetAssetCategories() const
```

AST · строки 39–43

```
41 Объявляет — static const auto Categories = { EAssetCategoryPaths::Audio / NSLOCTEXT("Harmonix", "HmxAssetCategoryName", "Harmonix") };
42 Возвращает Categories
```

<a id="sym-661915"></a>

## UAssetDefinition_MidiFile::CanImport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 45 · function

```
bool UAssetDefinition_MidiFile::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-661916"></a>

## UAssetDefinition_MidiFile::RegisterContextMenu

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 50 · function

```
void UAssetDefinition_MidiFile::RegisterContextMenu()
```

AST · строки 50–89

```
52 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.MidiFile");
53 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
55 Вызывает Section.AddDynamicEntry("MidiFile_ExportMid", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("MidiFile_ExportMid", "Export Standard MIDI File (.mid)"); const TAttribute<FText> ToolTip = LOCTEXT("MidiFile_ExportMidToolTip", "Exports standard MIDI file(s)"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MidiFile"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::ExecuteExportMidiFile); InSection.AddMenuEntry("MidiFile_ExportMid", Label, ToolTip, Icon, UIAction); }) )
65 Вызывает Section.AddDynamicEntry("MidiFile_Compare", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("MidiFile_Compare", "Compare Standard MIDI File Assets"); const TAttribute<FText> ToolTip = LOCTEXT("MidiFile_CompareMidToolTip", "Compares selected Midi File Assets"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MidiFile"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::ExecuteCompareMidiFiles); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::CanExecuteCompareMidiFiles); InSection.AddMenuEntry("MidiFile_CompareMid", Label, ToolTip, FSlateIcon(), UIAction); }) )
77 Вызывает Section.AddDynamicEntry("MidiFile_OpenExtern", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TAttribute<FText> Label = LOCTEXT("MidiFile_OpenExtern", "View Standard MIDI File In External Application"); const TAttribute<FText> ToolTip = LOCTEXT("MidiFile_OpenExternToolTip", "Opens the selected Standard MIDI File in the default viewer for '.mid' files on you PC."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MidiFile"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::ExecuteOpenMidiFileInExternalEditor); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::CanExecuteOpenMidiFileInExternalEditor); InSection.AddMenuEntry("MidiFile_OpenExtern", Label, ToolTip, FSlateIcon(), UIAction); }) )
```

<a id="sym-661917"></a>

## UAssetDefinition_MidiFile::RegisterContextMenu::__anon3c5c21830102

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 57 · function

```
UAssetDefinition_MidiFile::RegisterContextMenu::__anon3c5c21830102(FToolMenuSection& InSection)
```

Лямбда AST · строки 57–63

```
56 Захват лямбды — []
58 Объявляет — const TAttribute<FText> Label = LOCTEXT("MidiFile_ExportMid", "Export Standard MIDI File (.mid)");
59 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MidiFile_ExportMidToolTip", "Exports standard MIDI file(s)");
60 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MidiFile");
61 Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::ExecuteExportMidiFile);
62 Вызывает InSection.AddMenuEntry("MidiFile_ExportMid", Label, ToolTip, Icon, UIAction)
```

<a id="sym-661918"></a>

## UAssetDefinition_MidiFile::RegisterContextMenu::__anon3c5c21830202

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 67 · function

```
UAssetDefinition_MidiFile::RegisterContextMenu::__anon3c5c21830202(FToolMenuSection& InSection)
```

Лямбда AST · строки 67–75

```
66 Захват лямбды — []
68 Объявляет — const TAttribute<FText> Label = LOCTEXT("MidiFile_Compare", "Compare Standard MIDI File Assets");
69 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MidiFile_CompareMidToolTip", "Compares selected Midi File Assets");
70 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MidiFile");
71 Объявляет — FToolUIAction UIAction;
72 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::ExecuteCompareMidiFiles)
73 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::CanExecuteCompareMidiFiles)
74 Вызывает InSection.AddMenuEntry("MidiFile_CompareMid", Label, ToolTip, FSlateIcon(), UIAction)
```

<a id="sym-661919"></a>

## UAssetDefinition_MidiFile::RegisterContextMenu::__anon3c5c21830302

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 79 · function

```
UAssetDefinition_MidiFile::RegisterContextMenu::__anon3c5c21830302(FToolMenuSection& InSection)
```

Лямбда AST · строки 79–87

```
78 Захват лямбды — []
80 Объявляет — const TAttribute<FText> Label = LOCTEXT("MidiFile_OpenExtern", "View Standard MIDI File In External Application");
81 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MidiFile_OpenExternToolTip", "Opens the selected Standard MIDI File in the default viewer for '.mid' files on you PC.");
82 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.MidiFile");
83 Объявляет — FToolUIAction UIAction;
84 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::ExecuteOpenMidiFileInExternalEditor)
85 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&UAssetDefinition_MidiFile::CanExecuteOpenMidiFileInExternalEditor)
86 Вызывает InSection.AddMenuEntry("MidiFile_OpenExtern", Label, ToolTip, FSlateIcon(), UIAction)
```

<a id="sym-661920"></a>

## UAssetDefinition_MidiFile::ExecuteExportMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 91 · function

```
void UAssetDefinition_MidiFile::ExecuteExportMidiFile(const FToolMenuContext & MenuContext)
```

AST · строки 91–130

```
93 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
95   Если (Context->SelectedAssets.Num() > 1)
97     Вызывает ExportAllMidiToFolder(Context)
99   Иначе
101     Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
102     Если (DesktopPlatform)
104       Объявляет — UMidiFile* MidiFile = Context->LoadFirstSelectedObject<UMidiFile>();
105       Объявляет — FString DefaultFileName = MidiFile->GetName() + TEXT(".mid");
106       Объявляет — TArray<FString> SaveFileNames;
107       Объявляет — const bool bFileSelected = DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("MidiFile_ExportMid_SaveFileDialogTitle", "Save Standard MIDI File as...").ToString(), LastMidiExportFolder.IsEmpty() ? FPaths::ProjectDir() : LastMidiExportFolder, DefaultFileName, TEXT("Standard MIDI File (*.mid)|*.mid"), EFileDialogFlags::None, SaveFileNames);
116       Если (!bFileSelected)
118         Завершает вызов без значения
121       Если (ensure(SaveFileNames.Num() == 1))
123         Объявляет — FString OutputFileName = SaveFileNames[0];
124         Вызывает MidiFile->SaveStdMidiFile(OutputFileName)
125         Записывает в LastMidiExportFolder значение FPaths::GetPath(OutputFileName)
```

<a id="sym-661921"></a>

## UAssetDefinition_MidiFile::ExportAllMidiToFolder

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 132 · function

```
void UAssetDefinition_MidiFile::ExportAllMidiToFolder(const UContentBrowserAssetContextMenuContext * Context)
```

AST · строки 132–165

```
134 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
135 Если (DesktopPlatform)
137   Объявляет — FString SelectedFolderName;
138   Если (DesktopPlatform->OpenDirectoryDialog(FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), "Select destination for Standard MIDI Files...", LastMidiExportFolder.IsEmpty() ? FPaths::ProjectDir() : LastMidiExportFolder, SelectedFolderName))
140     Записывает в LastMidiExportFolder значение SelectedFolderName
141     Объявляет — bool bKeepWarning = true;
142     Перебор — for (UMidiFile* MidiFile : Context->LoadSelectedObjects<UMidiFile>())
144       Объявляет — FString OutFilePath = FPaths::Combine(LastMidiExportFolder, MidiFile->GetName() + TEXT(".mid"));
145       Если (bKeepWarning && FPaths::FileExists(OutFilePath))
147         Объявляет — EAppReturnType::Type AskResult = AskOverwrite(OutFilePath);
148         Если (AskResult == EAppReturnType::NoAll)
150           Выходит из ближайшего цикла или switch — break;
152         Если (AskResult == EAppReturnType::No)
154           Переходит к следующей итерации — continue;
156         Если (AskResult == EAppReturnType::YesAll)
158           Записывает в bKeepWarning значение false
161       Вызывает MidiFile->SaveStdMidiFile(OutFilePath)
```

<a id="sym-661922"></a>

## UAssetDefinition_MidiFile::ExecuteCompareMidiFiles

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 167 · function

```
void UAssetDefinition_MidiFile::ExecuteCompareMidiFiles(const FToolMenuContext & MenuContext)
```

AST · строки 167–189

```
169 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
171   Объявляет — TArray<UMidiFile*> AsMidiFiles = Context->LoadSelectedObjects<UMidiFile>();
172   Если (AsMidiFiles.Num() < 2)
174     Завершает вызов без значения
176   Объявляет — bool TheSame = true;
177   Цикл — for (int32 i = 1; i < AsMidiFiles.Num(); ++i)
179     Если (*AsMidiFiles[0] != *AsMidiFiles[i])
181       Записывает в TheSame значение false
182       Выходит из ближайшего цикла или switch — break;
185   Объявляет — FText Equal = LOCTEXT("MidiFile_Compare_Equal", "The selected MIDI files are the same.");
186   Объявляет — FText Different = LOCTEXT("MidiFile_Compare_Different", "The selected MIDI files are different.");
187   Вызывает FMessageDialog::Open(EAppMsgType::Ok, TheSame ? Equal : Different, LOCTEXT("MidiFile_Compare_Result_Title", "MIDI File Comparison..."))
```

<a id="sym-661923"></a>

## UAssetDefinition_MidiFile::CanExecuteCompareMidiFiles

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 191 · function

```
bool UAssetDefinition_MidiFile::CanExecuteCompareMidiFiles(const FToolMenuContext & MenuContext)
```

AST · строки 191–210

```
193 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
195   Если (Context->SelectedAssets.Num() < 2)
197     Возвращает false
199   Объявляет — int32 MidiCount = 0;
200   Перебор — for (const FAssetData& AssetData : Context->SelectedAssets)
202     Если (AssetData.AssetClassPath.GetAssetName() == "MidiFile")
204       Операция — ++MidiCount
207   Возвращает MidiCount > 1
209 Возвращает false
```

<a id="sym-661924"></a>

## UAssetDefinition_MidiFile::ExecuteOpenMidiFileInExternalEditor

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 212 · function

```
void UAssetDefinition_MidiFile::ExecuteOpenMidiFileInExternalEditor(const FToolMenuContext & MenuContext)
```

AST · строки 212–236

```
214 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
216   Объявляет — TArray<UMidiFile*> AsMidiFiles = Context->LoadSelectedObjects<UMidiFile>();
218   Объявляет — IFileManager& FileManager = IFileManager::Get();
219   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
221   Объявляет — FString UserTempPath = FDesktopPlatformModule::Get()->GetUserTempPath();
222   Объявляет — FString MidiTempPath = FPaths::Combine(UserTempPath, "UnrealEditor", "TempMidi");
224   Вызывает FileManager.DeleteDirectory(*MidiTempPath, false, true)
225   Вызывает FileManager.MakeDirectory(*MidiTempPath, true)
227   Объявляет — FString DestFilePrefix = FString::Format(TEXT("VIEW_ONLY_{0}"), { *AsMidiFiles[0]->GetName() });
229   Объявляет — FString DestFilePath = FPaths::CreateTempFilename(*MidiTempPath, *DestFilePrefix, TEXT(".mid"));
230   Вызывает AsMidiFiles[0]->SaveStdMidiFile(*DestFilePath)
232   Объявляет — FString DestFileAsArg = FString::Format(TEXT("\"{0}\""), {*DestFilePath});
234   Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*DestFileAsArg, NULL, ELaunchVerb::Open)
```

<a id="sym-661925"></a>

## UAssetDefinition_MidiFile::CanExecuteOpenMidiFileInExternalEditor

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 238 · function

```
bool UAssetDefinition_MidiFile::CanExecuteOpenMidiFileInExternalEditor(const FToolMenuContext & MenuContext)
```

AST · строки 238–257

```
240 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
242   Если (Context->SelectedAssets.Num() != 1)
244     Возвращает false
246   Объявляет — int32 MidiCount = 0;
247   Перебор — for (const FAssetData& AssetData : Context->SelectedAssets)
249     Если (AssetData.AssetClassPath.GetAssetName() == "MidiFile")
251       Операция — ++MidiCount
254   Возвращает MidiCount == 1
256 Возвращает false
```

<a id="sym-661926"></a>

## UAssetDefinition_MidiFile::AskOverwrite

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.cpp, строка 259 · function

```
EAppReturnType::Type UAssetDefinition_MidiFile::AskOverwrite(FString & OutPath)
```

AST · строки 259–264

```
261 Объявляет — FText OutPathText = FText::FromString(*OutPath);
262 Возвращает FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::YesNoYesAllNoAll, FText::Format(LOCTEXT("MidiFile_ExportMid_OverwriteMessage", "{0} exists.\n\nWould you like to overwrite it?"), OutPathText))
```

<a id="sym-661927"></a>

## UAssetDefinition_MidiFile::GetAssetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 20 · prototype

```
FText UAssetDefinition_MidiFile::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661912)

<a id="sym-661928"></a>

## UAssetDefinition_MidiFile::GetAssetColor

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 21 · prototype

```
FLinearColor UAssetDefinition_MidiFile::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661913)

<a id="sym-661929"></a>

## UAssetDefinition_MidiFile::GetAssetClass

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 22 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MidiFile::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661911)

<a id="sym-661930"></a>

## UAssetDefinition_MidiFile::GetAssetCategories

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MidiFile::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661914)

<a id="sym-661931"></a>

## UAssetDefinition_MidiFile::CanImport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 24 · prototype

```
bool UAssetDefinition_MidiFile::CanImport() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661915)

<a id="sym-661932"></a>

## UAssetDefinition_MidiFile::RegisterContextMenu

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 26 · prototype

```
void UAssetDefinition_MidiFile::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-0662.md#sym-661916)

<a id="sym-661933"></a>

## UAssetDefinition_MidiFile::ExecuteExportMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 28 · prototype

```
void UAssetDefinition_MidiFile::ExecuteExportMidiFile(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0662.md#sym-661920)

<a id="sym-661934"></a>

## UAssetDefinition_MidiFile::ExportAllMidiToFolder

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 29 · prototype

```
void UAssetDefinition_MidiFile::ExportAllMidiToFolder(const UContentBrowserAssetContextMenuContext * Context)
```

[Разбор связанной реализации](symbols-0662.md#sym-661921)

<a id="sym-661935"></a>

## UAssetDefinition_MidiFile::ExecuteCompareMidiFiles

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 30 · prototype

```
void UAssetDefinition_MidiFile::ExecuteCompareMidiFiles(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0662.md#sym-661922)

<a id="sym-661936"></a>

## UAssetDefinition_MidiFile::CanExecuteCompareMidiFiles

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 31 · prototype

```
bool UAssetDefinition_MidiFile::CanExecuteCompareMidiFiles(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0662.md#sym-661923)

<a id="sym-661937"></a>

## UAssetDefinition_MidiFile::ExecuteOpenMidiFileInExternalEditor

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 32 · prototype

```
void UAssetDefinition_MidiFile::ExecuteOpenMidiFileInExternalEditor(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0662.md#sym-661924)

<a id="sym-661938"></a>

## UAssetDefinition_MidiFile::CanExecuteOpenMidiFileInExternalEditor

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 33 · prototype

```
bool UAssetDefinition_MidiFile::CanExecuteOpenMidiFileInExternalEditor(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0662.md#sym-661925)

<a id="sym-661939"></a>

## UAssetDefinition_MidiFile::AskOverwrite

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/AssetDefinition_MidiFile.h, строка 35 · prototype

```
EAppReturnType::Type UAssetDefinition_MidiFile::AskOverwrite(FString & OutPath)
```

[Разбор связанной реализации](symbols-0662.md#sym-661926)

<a id="sym-661940"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/HarmonixMidiEditorModule.cpp, строка 18 · function

```
DEFINE_LOG_CATEGORY(LogHarmonixMidiEditor)
```

Границы Ctags · строки 18–38

```
22 Объявляет — FPropertyEditorModule& propertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Вызывает propertyModule.RegisterCustomPropertyTypeLayout("MidiNote", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMidiNoteCustomization::MakeInstance))
24 Вызывает propertyModule.NotifyCustomizationModuleChanged()
26 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(MakeShareable(new FMidiNotePinFactory()))
29 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
30 Вызывает PropertyModule.RegisterCustomClassLayout( UMidiFile::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMidiFileDetailCustomization::MakeInstance) )
35 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
37 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FHarmonixMidiEditorModule::RegisterAssetContextMenus))
```

<a id="sym-661941"></a>

## FHarmonixMidiEditorModule::RegisterAssetContextMenus

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/HarmonixMidiEditorModule.cpp, строка 40 · function

```
void FHarmonixMidiEditorModule::RegisterAssetContextMenus()
```

AST · строки 40–44

```
42 Объявляет — FToolMenuOwnerScoped MenuOwner(this);
43 Вызывает UAssetDefinition_MidiFile::RegisterContextMenu()
```

<a id="sym-661942"></a>

## FHarmonixMidiEditorModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/HarmonixMidiEditorModule.cpp, строка 46 · function

```
void FHarmonixMidiEditorModule::ShutdownModule()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-661943"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/HarmonixMidiEditorModule.cpp, строка 50 · prototype

```
IMPLEMENT_MODULE(FHarmonixMidiEditorModule,HarmonixMidiEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-661944"></a>

## FMidiFileDetailCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.cpp, строка 10 · function

```
void FMidiFileDetailCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 10–14

```
12 Записывает в DetailBuilder значение InDetailBuilder
13 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-661945"></a>

## FMidiFileDetailCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.cpp, строка 16 · function

```
void FMidiFileDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 16–117

```
19 Объявляет — IDetailCategoryBuilder& MidiFileImportSettingsCategory = DetailLayout.EditCategory(TEXT("Import Settings"));
20 Объявляет — TSharedPtr<IPropertyHandle> AssetImportHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMidiFile, AssetImportData));
21 Вызывает MidiFileImportSettingsCategory.AddProperty(AssetImportHandle)
24 Объявляет — IDetailCategoryBuilder& MidiFileStartBarCategory = DetailLayout.EditCategory(TEXT("Midi File Start Bar"));
25 Объявляет — TSharedPtr<IPropertyHandle> StartBarHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMidiFile, StartBar));
26 Вызывает MidiFileStartBarCategory.AddProperty(StartBarHandle)
29 Объявляет — IDetailCategoryBuilder& MidiFileLengthCategory = DetailLayout.EditCategory(TEXT("Midi File Length"));
32 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
33 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
34 Если (Objects.Num() != 1)
36   Завершает вызов без значения
38 Записывает в MidiFile значение Objects.Last()
39 Объявляет — TWeakObjectPtr<UMidiFile> MidiFileBeingEdited = Cast<UMidiFile>(MidiFile);
42 Записывает в LengthRow значение &MidiFileLengthCategory.AddCustomRow(FText::FromString("Midi File Length"))
43 Операция — LengthRow->NameContent() [ SNew(STextBlock) .Text(FText::FromString("File Length")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
50 Вызывает BuildLengthRow(MidiFileBeingEdited.Get())
53 Объявляет — FDetailWidgetRow* DurationRow = &MidiFileLengthCategory.AddCustomRow(FText::FromString("Midi File Duration"));
54 Операция — DurationRow->NameContent() [ SNew(STextBlock) .Text(FText::FromString("File Duration")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
60 Операция — DurationRow->ValueContent() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("MIDIFileDuration", "{0} secs"), MidiFileBeingEdited->GetSongMaps()->GetSongLengthMs() / 1000.0f)) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::White) .ToolTipText(LOCTEXT("MIDIFileDurationTooltip", "Duration of the midi file in seconds.")) ]
69 Объявляет — IDetailCategoryBuilder& TrackInfoCategory = DetailLayout.EditCategory(TEXT("Track Info"), LOCTEXT("TrackInfo", "Tracks:"));
70 Объявляет — const UMidiFile::FMidiTrackList& Tracks = MidiFileBeingEdited->GetTracks();
71 Перебор — for (const FMidiTrack& Track : Tracks)
73   Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Track.GetAllocatedSize(), EUnit::Bytes);
74   Объявляет — FString SizeInBytes = FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units));
76   Операция — TrackInfoCategory.AddCustomRow(FText::FromString("Tracks")) .NameContent() [ SNew(STextBlock) .Text(&Track == &Tracks[0] ? FText::FromString("Conductor (tempo & time signature)") : FText::FromString(*Track.GetName())) .Font(IDetailLayoutBuilder::GetDetailFont()) ].ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f) [ SNew(STextBlock) .Text(FText::Format(FTextFormat::FromString("{0} MIDI Events"), { Track.GetEvents().Num() })) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f) [ SNew(STextBlock) .Text(FText::Format(FTextFormat::FromString("{0} Strings (including track name)"), { Track.GetTextRepository() ? Track.GetTextRepository()->Num() : 0 })) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(*SizeInBytes)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-661946"></a>

## FMidiFileDetailCustomization::BuildLengthRow

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.cpp, строка 119 · function

```
void FMidiFileDetailCustomization::BuildLengthRow(UMidiFile * TheMidiFile)
```

AST · строки 119–256

```
121 Объявляет — auto const RoundedLengthToolTipText = LOCTEXT("MIDIFileLengthTooltip", "Length of the midi file in bars | beats.");
123 Объявляет — bool bLengthIsAPerfectSubdivision = TheMidiFile->GetSongMaps()->LengthIsAPerfectSubdivision();
124 Если (bLengthIsAPerfectSubdivision)
126   Записывает в FileLengthText значение FText::FromString(TheMidiFile->GetSongMaps()->GetSongLengthString())
128 Иначе
130   Записывает в FileLengthText значение FText::Format(LOCTEXT("NonQualtizedMIDIFileLength", "{0} (Warning: File is not quantized to any standard musical subdivision.)"), FText::FromString(TheMidiFile->GetSongMaps()->GetSongLengthString()))
135 Объявляет — auto OnLengthConformTrivial = [this, TheMidiFile] { TheMidiFile->QuantizeLengthToNearestPerfectSubdivision(EMidiFileQuantizeDirection::Nearest); TheMidiFile->PostEditChange(); BuildLengthRow(TheMidiFile); return FReply::Handled(); };
143 Объявляет — auto OnLengthConformGross = [this, TheMidiFile] { int32 CurrentLengthTicks = TheMidiFile->GetSongMaps()->GetSongLengthData().LengthTicks; EMidiClockSubdivisionQuantization Subdivision = EMidiClockSubdivisionQuantization::None; int32 QuantizedLengthTick = TheMidiFile->GetSongMaps()->QuantizeTickToAnyNearestSubdivision(CurrentLengthTicks, EMidiFileQuantizeDirection::Nearest, Subdivision); UMidiFileFactory::AskOrDoGrossConform(TheMidiFile, false, nullptr, CurrentLengthTicks, QuantizedLengthTick, Subdivision); TheMidiFile->PostEditChange(); BuildLengthRow(TheMidiFile); return FReply::Handled(); };
154 Объявляет — bool bLengthBoxIsNew = false;
155 Если (!LengthBox.IsValid())
157   Записывает в bLengthBoxIsNew значение true
158   Операция — LengthRow->ValueContent() [ SAssignNew(LengthBox, SHorizontalBox) ]
163 Вызывает LengthBox->ClearChildren()
165 Если (bLengthIsAPerfectSubdivision)
167   Операция — LengthBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(FileLengthTextBlock, STextBlock) .Text(FileLengthText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::White) .ToolTipText(RoundedLengthToolTipText) ]
179 Иначе
179   Если (UMidiFileFactory::LengthCanBeTriviallyConformed(TheMidiFile))
181     Операция — LengthBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(FileLengthTextBlock, STextBlock) .Text(FileLengthText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FLinearColor::Yellow) .ToolTipText(RoundedLengthToolTipText) ]
192     Операция — LengthBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ConformByPrompt", "MIDI file is only a tick or two away from a musical subdivision: ")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .Text(LOCTEXT("ConformTrivial", "Conform To Nearest Subdivision")) .OnClicked_Lambda(OnLengthConformTrivial) ] ]
220   Иначе
222     Операция — LengthBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(FileLengthTextBlock, STextBlock) .Text(FileLengthText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(bLengthIsAPerfectSubdivision ? FLinearColor::White : FLinearColor::Yellow) .ToolTipText(RoundedLengthToolTipText) ]
233     Операция — LengthBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(30.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .Text(LOCTEXT("ConformByWorkflow", "Conform...")) .OnClicked_Lambda(OnLengthConformGross) ] ]
252 Если (!bLengthBoxIsNew)
254   Вызывает LengthBox->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-661947"></a>

## FMidiFileDetailCustomization::BuildLengthRow::__anona95bc0070102

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.cpp, строка 136 · function

```
FMidiFileDetailCustomization::BuildLengthRow::__anona95bc0070102
```

Лямбда AST · строки 136–141

```
135 Захват лямбды — [this, TheMidiFile]
137 Вызывает TheMidiFile->QuantizeLengthToNearestPerfectSubdivision(EMidiFileQuantizeDirection::Nearest)
138 Вызывает TheMidiFile->PostEditChange()
139 Вызывает BuildLengthRow(TheMidiFile)
140 Возвращает FReply::Handled()
```

<a id="sym-661948"></a>

## FMidiFileDetailCustomization::BuildLengthRow::__anona95bc0070202

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.cpp, строка 144 · function

```
FMidiFileDetailCustomization::BuildLengthRow::__anona95bc0070202
```

Лямбда AST · строки 144–152

```
143 Захват лямбды — [this, TheMidiFile]
145 Объявляет — int32 CurrentLengthTicks = TheMidiFile->GetSongMaps()->GetSongLengthData().LengthTicks;
146 Объявляет — EMidiClockSubdivisionQuantization Subdivision = EMidiClockSubdivisionQuantization::None;
147 Объявляет — int32 QuantizedLengthTick = TheMidiFile->GetSongMaps()->QuantizeTickToAnyNearestSubdivision(CurrentLengthTicks, EMidiFileQuantizeDirection::Nearest, Subdivision);
148 Вызывает UMidiFileFactory::AskOrDoGrossConform(TheMidiFile, false, nullptr, CurrentLengthTicks, QuantizedLengthTick, Subdivision)
149 Вызывает TheMidiFile->PostEditChange()
150 Вызывает BuildLengthRow(TheMidiFile)
151 Возвращает FReply::Handled()
```

<a id="sym-661949"></a>

## FMidiFileDetailCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.h, строка 26 · function

```
TSharedRef<IDetailCustomization> FMidiFileDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMidiFileDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает MakeShareable(new FMidiFileDetailCustomization)
```

<a id="sym-661950"></a>

## FMidiFileDetailCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.h, строка 32 · prototype

```
void FMidiFileDetailCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0662.md#sym-661944)

Комментарий исходника

```
Text Display for midi file length
```

<a id="sym-661951"></a>

## FMidiFileDetailCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.h, строка 33 · prototype

```
void FMidiFileDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0662.md#sym-661945)

<a id="sym-661952"></a>

## FMidiFileDetailCustomization::BuildLengthRow

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileDetailCustomization.h, строка 44 · prototype

```
void FMidiFileDetailCustomization::BuildLengthRow(UMidiFile * TheMidiFile)
```

[Разбор связанной реализации](symbols-0662.md#sym-661946)

<a id="sym-661953"></a>

## UMidiFileFactory::UMidiFileFactory

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 16 · function

```
UMidiFileFactory::UMidiFileFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–26

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bCreateNew значение false
20 Записывает в SupportedClass значение UMidiFile::StaticClass()
22 Записывает в bEditorImport значение true
23 Записывает в bText значение false
25 Вызывает Formats.Add(TEXT("mid;Standard MIDI File"))
```

<a id="sym-661954"></a>

## UMidiFileFactory::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 28 · function

```
FText UMidiFileFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ImporterFactory_Name", "Standard MIDI File". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ImporterFactory_Name", "Standard MIDI File")
```

<a id="sym-661955"></a>

## UMidiFileFactory::GetToolTip

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 33 · function

```
FText UMidiFileFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "ImporterFactory_Description", "Standard MIDI Files exported from Digital Audio Workstations". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("ImporterFactory_Description", "Standard MIDI Files exported from Digital Audio Workstations")
```

<a id="sym-661956"></a>

## UMidiFileFactory::FactoryCanImport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 38 · function

```
bool UMidiFileFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-661957"></a>

## UMidiFileFactory::FactoryCreateFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 43 · function

```
UObject * UMidiFileFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 43–61

```
45 Объявляет — UMidiFile* MidiFileAsset = FindObject<UMidiFile>(InParent, *InName.ToString());
46 Если (!MidiFileAsset)
48   Записывает в MidiFileAsset значение NewObject<UMidiFile>(InParent, InClass, InName, Flags)
51 Объявляет — UMidiFile::ELoadResult Result = MidiFileAsset->LoadStdMidiFile(Filename, Harmonix::Midi::Constants::GTicksPerQuarterNoteInt);
52 Если (Result != UMidiFile::ELoadResult::Success)
54   Возвращает nullptr
58 Вызывает ImportedFiles.Add(MidiFileAsset)
60 Возвращает MidiFileAsset
```

<a id="sym-661958"></a>

## UMidiFileFactory::CleanUp

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 63 · function

```
void UMidiFileFactory::CleanUp()
```

AST · строки 63–67

```
65 Вызывает CheckImportedFilesForValidLengths()
66 Вызывает Super::CleanUp()
```

<a id="sym-661959"></a>

## UMidiFileFactory::CanReimport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 69 · function

```
bool UMidiFileFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 69–92

```
71 Если (UMidiFile* AsMidiFile = Cast<UMidiFile>(Obj))
73   Объявляет — FString FilePath = AsMidiFile->GetImportedSrcFilePath();
74   Если (FilePath.IsEmpty())
76     Вызывает UE_LOGF(LogHarmonixMidiEditor, Warning, "Couldn't find source path for %ls!", *AsMidiFile->GetPathName())
77     Возвращает false
82   Если (!PreferredReimportPath.IsEmpty() && !IsSupportedFileExtension(PreferredReimportPath))
84     Вызывает UE_LOGF(LogHarmonixMidiEditor, Warning, "%ls: Failed to reimport with new file. Invalid extension: %ls", *AsMidiFile->GetPathName(), *FPaths::GetExtension(PreferredReimportPath))
85     Возвращает false
88   Вызывает OutFilenames.Push(FilePath)
89   Возвращает true
91 Возвращает false
```

<a id="sym-661960"></a>

## UMidiFileFactory::SetReimportPaths

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 94 · function

```
void UMidiFileFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 94–100

```
96 Если (UMidiFile* AsMidiFile = Cast<UMidiFile>(Obj))
98   Вызывает AsMidiFile->AssetImportData->UpdateFilenameOnly(FPaths::ConvertRelativePathToFull(NewReimportPaths[0]))
```

<a id="sym-661961"></a>

## UMidiFileFactory::Reimport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 102 · function

```
EReimportResult::Type UMidiFileFactory::Reimport(UObject * Obj)
```

AST · строки 102–145

```
104 Объявляет — UMidiFile* AsMidiFile = Cast<UMidiFile>(Obj);
105 Если (!AsMidiFile)
106   Возвращает EReimportResult::Failed
108 Объявляет — FString ReimportPath = AsMidiFile->GetImportedSrcFilePath();
109 Если (ReimportPath.IsEmpty())
111   Вызывает UE_LOGF(LogHarmonixMidiEditor, Warning, "Failed to reimport MIDI file: %ls", *AsMidiFile->GetFullName())
112   Возвращает EReimportResult::Failed
115 Объявляет — bool OutCanceled = false;
116 Объявляет — UObject* ImportedObject = ImportObject(AsMidiFile->GetClass(), AsMidiFile->GetOuter(), *AsMidiFile->GetName(), RF_Public | RF_Standalone, ReimportPath, nullptr, OutCanceled);
117 Если (ImportedObject && !OutCanceled)
120   Вызывает ensure(ImportedObject == AsMidiFile)
122   Вызывает CheckImportedFilesForValidLengths()
124   Если (AsMidiFile->GetOuter())
126     Вызывает AsMidiFile->GetOuter()->MarkPackageDirty()
128   Иначе
130     Вызывает AsMidiFile->MarkPackageDirty()
133 Иначе
133   Если (OutCanceled)
135     Вызывает UE_LOGF(LogHarmonixMidiEditor, Warning, "import canceled")
136     Возвращает EReimportResult::Cancelled
138   Иначе
140     Вызывает UE_LOGF(LogHarmonixMidiEditor, Warning, "import failed")
141     Возвращает EReimportResult::Failed
144 Возвращает EReimportResult::Succeeded
```

<a id="sym-661962"></a>

## UMidiFileFactory::PostImportCleanUp

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 147 · function

```
void UMidiFileFactory::PostImportCleanUp()
```

Передаёт управление CheckImportedFilesForValidLengths без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает CheckImportedFilesForValidLengths()
```

<a id="sym-661963"></a>

## UMidiFileFactory::CheckImportedFilesForValidLengths

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 152 · function

```
void UMidiFileFactory::CheckImportedFilesForValidLengths()
```

AST · строки 152–181

```
154 Цикл — for (int FileIndex = 0; FileIndex < ImportedFiles.Num(); FileIndex++)
156   Объявляет — UMidiFile* MidiFileAsset = ImportedFiles[FileIndex];
158   Если (!MidiFileAsset->GetSongMaps()->LengthIsAPerfectSubdivision())
161     Объявляет — int32 CurrentLengthTicks = MidiFileAsset->GetSongMaps()->GetSongLengthData().LengthTicks;
162     Объявляет — EMidiClockSubdivisionQuantization Subdivision = EMidiClockSubdivisionQuantization::None;
163     Объявляет — int32 QuantizedLengthTick = MidiFileAsset->GetSongMaps()->QuantizeTickToAnyNearestSubdivision(CurrentLengthTicks, EMidiFileQuantizeDirection::Nearest, Subdivision);
164     Если (LengthCanBeTriviallyConformed(MidiFileAsset))
166       Вызывает AskOrDoTrivialConform(MidiFileAsset, FileIndex < (ImportedFiles.Num() - 1), this, CurrentLengthTicks, QuantizedLengthTick)
168     Иначе
170       Вызывает AskOrDoGrossConform(MidiFileAsset, FileIndex < (ImportedFiles.Num() - 1), this, CurrentLengthTicks, QuantizedLengthTick, Subdivision)
174 Вызывает ImportedFiles.Empty()
175 Записывает в bApplyGrossConformToAll значение false
176 Записывает в bDontApplyGrossConformToAll значение false
177 Записывает в bApplyOffByOneConformToAll значение false
178 Записывает в bDontApplyOffByOneConformToAll значение false
179 Записывает в ApplyGrossConformDirection значение EMidiFileQuantizeDirection::Up
180 Записывает в GrossConformSubdivision значение EMidiClockSubdivisionQuantization::None
```

<a id="sym-661964"></a>

## UMidiFileFactory::LengthCanBeTriviallyConformed

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 183 · function

```
bool UMidiFileFactory::LengthCanBeTriviallyConformed(UMidiFile * MidiFile)
```

AST · строки 183–190

```
185 Объявляет — int32 CurrentLengthTicks = MidiFile->GetSongMaps()->GetSongLengthData().LengthTicks;
186 Объявляет — EMidiClockSubdivisionQuantization Division = EMidiClockSubdivisionQuantization::None;
187 Объявляет — int32 QuantizedLengthTick = MidiFile->GetSongMaps()->QuantizeTickToAnyNearestSubdivision(CurrentLengthTicks, EMidiFileQuantizeDirection::Nearest, Division);
189 Возвращает (FMath::Abs(CurrentLengthTicks - QuantizedLengthTick) <= kMaxTickErrorForTrivialConform)
```

<a id="sym-661965"></a>

## UMidiFileFactory::AskOrDoTrivialConform

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 192 · function

```
void UMidiFileFactory::AskOrDoTrivialConform(UMidiFile * MidiFileAsset,bool bIsOneOfMany,UMidiFileFactory * CallingFactory,int32 CurrentLengthTicks,int32 QuantizedLengthTicks)
```

AST · строки 192–227

```
194 Если (CallingFactory && CallingFactory->bDontApplyOffByOneConformToAll)
197   Завершает вызов без значения
200 Объявляет — EAppReturnType::Type Result = EAppReturnType::Type::No;
201 Если (!CallingFactory || !CallingFactory->bApplyOffByOneConformToAll)
203   Записывает в Result значение FMessageDialog::Open( EAppMsgCategory::Warning, bIsOneOfMany ? EAppMsgType::YesNoYesAllNoAll : EAppMsgType::YesNo, EAppReturnType::Type::Yes, FText::Format(LOCTEXT("ImporterFactory_OffByOneWarningMsg", "The MIDI File \"{0}\" has a length that is {1} tick(s) off\n" "from of being evenly divisible by any musical subdivision.\n\n" "It is HIGHLY recommended that you conform this length to the nearest musical\n" "subdivision so that looping, sequential playback, etc. stays in sync.\n\n" "Can I conform this length?"), FText::FromString(MidiFileAsset->GetName()), CurrentLengthTicks - QuantizedLengthTicks), LOCTEXT("ImporterFactory_OffByOneWarningTitle", "MIDI Import Warning: Minor Length Issue..."))
213   Если (CallingFactory && Result == EAppReturnType::Type::YesAll)
215     Записывает в CallingFactory->bApplyOffByOneConformToAll значение true
217   Иначе
217     Если (CallingFactory && Result == EAppReturnType::Type::NoAll)
219       Записывает в CallingFactory->bDontApplyOffByOneConformToAll значение true
223 Если (Result == EAppReturnType::Type::Yes || (CallingFactory && CallingFactory->bApplyOffByOneConformToAll))
225   Вызывает MidiFileAsset->QuantizeLengthToNearestPerfectSubdivision(EMidiFileQuantizeDirection::Nearest)
```

<a id="sym-661966"></a>

## UMidiFileFactory::AskOrDoGrossConform

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 229 · function

```
void UMidiFileFactory::AskOrDoGrossConform(UMidiFile * MidiFileAsset,bool bIsOneOfMany,UMidiFileFactory * CallingFactory,int32 CurrentLengthTicks,int32 QuantizedLengthTick,EMidiClockSubdivisionQuantization BestSubdivision)
```

AST · строки 229–295

```
231 Если (CallingFactory && CallingFactory->bDontApplyGrossConformToAll)
234   Завершает вызов без значения
237 Объявляет — EMidiFileQuantizeDirection Direction = CallingFactory ? CallingFactory->ApplyGrossConformDirection : EMidiFileQuantizeDirection::Nearest;
238 Объявляет — EMidiClockSubdivisionQuantization Subdivision = CallingFactory ? CallingFactory->GrossConformSubdivision : EMidiClockSubdivisionQuantization::None;
240 Если (!CallingFactory || !CallingFactory->bApplyGrossConformToAll)
243   Объявляет — EMidiFileQuantizeDirection RecommendedDirection = QuantizedLengthTick > CurrentLengthTicks ? EMidiFileQuantizeDirection::Up : EMidiFileQuantizeDirection::Down;
246   Объявляет — TSharedPtr<SWindow> ParentWindow;
247   Вызывает SAssignNew(ParentWindow, SWindow) .Title(LOCTEXT("ImporterFactory_GrossConformTitle", "MIDI Import Warning: Significant Length Issue...")) .ClientSize(FVector2D(600, 250))
252   Объявляет — FString MidiFileName = MidiFileAsset->GetName();
253   Объявляет — FText Description = FText::Format(LOCTEXT("ImporterFactory_FileSpecs", "MIDI File Name: {0}.mid\nLength: {1}"), FText::FromString(MidiFileName), FText::FromString(MidiFileAsset->GetSongMaps()->GetSongLengthString()));
258   Объявляет — TSharedRef<SConformMidiFileLengthDialog> ConformMidiFileLengthDialog = SNew(SConformMidiFileLengthDialog) .ParentWindow(ParentWindow) .bMultipleFiles(bIsOneOfMany) .FileDescription(Description) .RecommendedDirection(RecommendedDirection) .RecommendedSubdivision(BestSubdivision);
266   Вызывает FSlateApplication::Get().AddModalWindow(ParentWindow.ToSharedRef(), nullptr)
269   Если (!ConformMidiFileLengthDialog->bUserTookAction || ConformMidiFileLengthDialog->ConformSubdivision == EMidiClockSubdivisionQuantization::None)
271     Если (CallingFactory && ConformMidiFileLengthDialog->bUserTookAction)
273       Записывает в CallingFactory->bDontApplyGrossConformToAll значение ConformMidiFileLengthDialog->bDoForAll
276     Завершает вызов без значения
279   Записывает в Direction значение ConformMidiFileLengthDialog->ConformDirection
280   Записывает в Subdivision значение ConformMidiFileLengthDialog->ConformSubdivision
282   Если (CallingFactory)
284     Записывает в CallingFactory->bApplyGrossConformToAll значение ConformMidiFileLengthDialog->bDoForAll
285     Записывает в CallingFactory->ApplyGrossConformDirection значение ConformMidiFileLengthDialog->ConformDirection
286     Записывает в CallingFactory->GrossConformSubdivision значение ConformMidiFileLengthDialog->ConformSubdivision
290 Если (Subdivision != EMidiClockSubdivisionQuantization::None)
292   Вызывает MidiFileAsset->QuantizeLengthToSubdivision(Direction, Subdivision)
293   Вызывает MidiFileAsset->PostEditChange()
```

<a id="sym-661967"></a>

## SConformMidiFileLengthDialog::Construct

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 297 · function

```
void SConformMidiFileLengthDialog::Construct(const FArguments & InArgs)
```

AST · строки 297–540

```
299 Вызывает check(InArgs._ParentWindow)
301 Вызывает DirectionNames.Add(MakeShared<FString>(StaticEnum<EMidiFileQuantizeDirection>()->GetDisplayNameTextByValue(0).ToString()))
302 Вызывает DirectionNames.Add(MakeShared<FString>(StaticEnum<EMidiFileQuantizeDirection>()->GetDisplayNameTextByValue(1).ToString()))
303 Вызывает DirectionNames.Add(MakeShared<FString>(StaticEnum<EMidiFileQuantizeDirection>()->GetDisplayNameTextByValue(2).ToString()))
304 Записывает в SelectedDirection значение DirectionNames[(int32)InArgs._RecommendedDirection]
306 Вызывает QuantizationSubdivisions.Empty()
307 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::Bar, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::Bar).ToString()))
308 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::Beat, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::Beat).ToString()))
309 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::WholeNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::WholeNote).ToString()))
310 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::HalfNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::HalfNote).ToString()))
311 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::QuarterNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::QuarterNote).ToString()))
312 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::EighthNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::EighthNote).ToString()))
313 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::SixteenthNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::SixteenthNote).ToString()))
314 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::ThirtySecondNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::ThirtySecondNote).ToString()))
315 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::DottedWholeNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::DottedWholeNote).ToString()))
316 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::DottedHalfNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::DottedHalfNote).ToString()))
317 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::DottedQuarterNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::DottedQuarterNote).ToString()))
318 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::DottedEighthNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::DottedEighthNote).ToString()))
319 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::DottedSixteenthNote, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::DottedSixteenthNote).ToString()))
320 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::HalfNoteTriplet, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::HalfNoteTriplet).ToString()))
321 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::QuarterNoteTriplet, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::QuarterNoteTriplet).ToString()))
322 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::EighthNoteTriplet, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::EighthNoteTriplet).ToString()))
323 Вызывает QuantizationSubdivisions.Add(MakeShared<FSubdivisionEntry>(EMidiClockSubdivisionQuantization::SixteenthNoteTriplet, StaticEnum<EMidiClockSubdivisionQuantization>()->GetDisplayNameTextByValue((int64)EMidiClockSubdivisionQuantization::SixteenthNoteTriplet).ToString()))
325 Если (TSharedPtr<FSubdivisionEntry>* Match = QuantizationSubdivisions.FindByPredicate([Recommended = InArgs._RecommendedSubdivision](const TSharedPtr<FSubdivisionEntry>& Item) { return Item->Value == Recommended; }))
327   Записывает в SelectedQuantizationSubdivision значение *Match
330 Иначе
332   Записывает в SelectedQuantizationSubdivision значение QuantizationSubdivisions[0]
335 Объявляет — TSharedPtr<SHorizontalBox> ActionButtonPanel;
337 Операция — ChildSlot [ SNew(SBorder) .HAlign(HAlign_Center).VAlign(VAlign_Center).BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight().HAlign(HAlign_Left).VAlign(VAlign_Center).Padding(20.0f, 10.0f) [ SNew(STextBlock) .TextStyle(&MidiFileInformationStyle) .Text(InArgs._FileDescription) ] + SVerticalBox::Slot() .AutoHeight().HAlign(HAlign_Center).VAlign(VAlign_Center).Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("ImporterFactory_GrossConformExplanation", "Some or all of the MIDI files you are importing have a length\n" "That is not evenly divisible by any standard musical subdivision.\n\n" "It is highly recommended that you conform MIDI file lengths to a\n" "musical subdivision so that synchronization doesn't drift when looping\n" "or sequencing (stiching) midi files end-to-end.")) ] + SVerticalBox::Slot() .AutoHeight().Padding(5).VAlign(VAlign_Center).HAlign(HAlign_Center) [ // Direction SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ImporterFactory_Label_Round", "Round:")) ] + SHorizontalBox::Slot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(STextComboBox) .OptionsSource(&DirectionNames) .InitiallySelectedItem(SelectedDirection) //.Font(IDetailLayoutBuilder::GetDetailFont()) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> InDirection, ESelectInfo::Type InSelectType) { SelectedDirection = InDirection; }) ] + SHorizontalBox::Slot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ImporterFactory_Label_Subdivision", "Subdivision:")) ] + SHorizontalBox::Slot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(SComboBox<TSharedPtr<FSubdivisionEntry>>) .OptionsSource(&QuantizationSubdivisions) .OnGenerateWidget_Lambda([](TSharedPtr<FSubdivisionEntry> InQuantizationUnit) { return SNew(STextBlock) .Text(FText::FromString(InQuantizationUnit->DisplayString)) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()); }) .InitiallySelectedItem(SelectedQuantizationSubdivision) .OnSelectionChanged_Lambda([this](TSharedPtr<FSubdivisionEntry> InQuantizationUnit, ESelectInfo::Type InSelectType) { SelectedQuantizationSubdivision = InQuantizationUnit; }) .Content() [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda([this]() { return FText::FromString(SelectedQuantizationSubdivision->DisplayString); }) ] ] ] + SVerticalBox::Slot() .AutoHeight().Padding(5).VAlign(VAlign_Center).HAlign(HAlign_Center) [ SAssignNew(ActionButtonPanel, SHorizontalBox) ] ] ]
424 Если (!InArgs._bMultipleFiles)
426   Операция — ActionButtonPanel->AddSlot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ImporterFactory_Button_Conform", "Conform")) .OnClicked_Lambda([this, ParentWindow = InArgs._ParentWindow]()->FReply { bDoForAll = false; bUserTookAction = true; ConformDirection = (EMidiFileQuantizeDirection)StaticEnum<EMidiFileQuantizeDirection>()->GetValueByNameString(*SelectedDirection); if (SelectedQuantizationSubdivision) { ConformSubdivision = SelectedQuantizationSubdivision->Value; } else { ConformSubdivision = EMidiClockSubdivisionQuantization::None; } ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ]
448   Операция — ActionButtonPanel->AddSlot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ImporterFactory_Button_Dont_Conform", "Don't Conform")) .OnClicked_Lambda([this, ParentWindow = InArgs._ParentWindow]()->FReply { bDoForAll = false; bUserTookAction = true; ConformSubdivision = EMidiClockSubdivisionQuantization::None; ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ]
463 Иначе
465   Операция — ActionButtonPanel->AddSlot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ImporterFactory_Button_Conform", "Conform")) .OnClicked_Lambda([this, ParentWindow = InArgs._ParentWindow]()->FReply { bDoForAll = false; bUserTookAction = true; ConformDirection = (EMidiFileQuantizeDirection)StaticEnum<EMidiFileQuantizeDirection>()->GetValueByNameString(*SelectedDirection); if (SelectedQuantizationSubdivision) { ConformSubdivision = SelectedQuantizationSubdivision->Value; } else { ConformSubdivision = EMidiClockSubdivisionQuantization::None; } ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ]
487   Операция — ActionButtonPanel->AddSlot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ImporterFactory_Button_Conform_All", "Conform All")) .OnClicked_Lambda([this, ParentWindow = InArgs._ParentWindow]()->FReply { bDoForAll = true; bUserTookAction = true; ConformDirection = (EMidiFileQuantizeDirection)StaticEnum<EMidiFileQuantizeDirection>()->GetValueByNameString(*SelectedDirection); if (SelectedQuantizationSubdivision) { ConformSubdivision = SelectedQuantizationSubdivision->Value; } else { ConformSubdivision = EMidiClockSubdivisionQuantization::None; } ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ]
509   Операция — ActionButtonPanel->AddSlot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ImporterFactory_Button_Dont_Conform", "Don't Conform")) .OnClicked_Lambda([this, ParentWindow = InArgs._ParentWindow]()->FReply { bDoForAll = false; bUserTookAction = true; ConformSubdivision = EMidiClockSubdivisionQuantization::None; ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ]
523   Операция — ActionButtonPanel->AddSlot() .Padding(5, 5).HAlign(HAlign_Center).VAlign(VAlign_Center).AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ImporterFactory_Button_Dont_Conform_Any", "Don't Conform Any")) .OnClicked_Lambda([this, ParentWindow = InArgs._ParentWindow]()->FReply { bDoForAll = true; bUserTookAction = true; ConformSubdivision = EMidiClockSubdivisionQuantization::None; ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ]
539 Вызывает InArgs._ParentWindow->SetContent(this->AsShared())
```

<a id="sym-661968"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530102

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 325 · function

```
SConformMidiFileLengthDialog::Construct::__anon8f3da8530102(const TSharedPtr<FSubdivisionEntry>& Item)
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [Recommended = InArgs._RecommendedSubdivision]
325 Возвращает Item->Value == Recommended
```

<a id="sym-661969"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530202

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 379 · function

```
SConformMidiFileLengthDialog::Construct::__anon8f3da8530202(TSharedPtr<FString> InDirection, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [this]
380 Записывает в SelectedDirection значение InDirection
```

<a id="sym-661970"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530302

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 395 · function

```
SConformMidiFileLengthDialog::Construct::__anon8f3da8530302(TSharedPtr<FSubdivisionEntry> InQuantizationUnit)
```

Лямбда AST · строки 395–399

```
394 Захват лямбды — []
396 Возвращает SNew(STextBlock) .Text(FText::FromString(InQuantizationUnit->DisplayString)) .Font(IPropertyTypeCustomizationUtils::GetRegularFont())
```

<a id="sym-661971"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530402

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 402 · function

```
SConformMidiFileLengthDialog::Construct::__anon8f3da8530402(TSharedPtr<FSubdivisionEntry> InQuantizationUnit, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this]
403 Записывает в SelectedQuantizationSubdivision значение InQuantizationUnit
```

<a id="sym-661972"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530502

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 410 · function

```
SConformMidiFileLengthDialog::Construct::__anon8f3da8530502()
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [this]
411 Возвращает FText::FromString(SelectedQuantizationSubdivision->DisplayString)
```

<a id="sym-661973"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530602

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 432 · function

```
FReply SConformMidiFileLengthDialog::Construct::__anon8f3da8530602()
```

Лямбда AST · строки 432–446

```
431 Захват лямбды — [this, ParentWindow = InArgs._ParentWindow]
433 Записывает в bDoForAll значение false
434 Записывает в bUserTookAction значение true
435 Записывает в ConformDirection значение (EMidiFileQuantizeDirection)StaticEnum<EMidiFileQuantizeDirection>()->GetValueByNameString(*SelectedDirection)
436 Если (SelectedQuantizationSubdivision)
438   Записывает в ConformSubdivision значение SelectedQuantizationSubdivision->Value
440 Иначе
442   Записывает в ConformSubdivision значение EMidiClockSubdivisionQuantization::None
444 Вызывает ParentWindow->RequestDestroyWindow()
445 Возвращает FReply::Handled()
```

<a id="sym-661974"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530702

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 454 · function

```
FReply SConformMidiFileLengthDialog::Construct::__anon8f3da8530702()
```

Лямбда AST · строки 454–460

```
453 Захват лямбды — [this, ParentWindow = InArgs._ParentWindow]
455 Записывает в bDoForAll значение false
456 Записывает в bUserTookAction значение true
457 Записывает в ConformSubdivision значение EMidiClockSubdivisionQuantization::None
458 Вызывает ParentWindow->RequestDestroyWindow()
459 Возвращает FReply::Handled()
```

<a id="sym-661975"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530802

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 471 · function

```
FReply SConformMidiFileLengthDialog::Construct::__anon8f3da8530802()
```

Лямбда AST · строки 471–485

```
470 Захват лямбды — [this, ParentWindow = InArgs._ParentWindow]
472 Записывает в bDoForAll значение false
473 Записывает в bUserTookAction значение true
474 Записывает в ConformDirection значение (EMidiFileQuantizeDirection)StaticEnum<EMidiFileQuantizeDirection>()->GetValueByNameString(*SelectedDirection)
475 Если (SelectedQuantizationSubdivision)
477   Записывает в ConformSubdivision значение SelectedQuantizationSubdivision->Value
479 Иначе
481   Записывает в ConformSubdivision значение EMidiClockSubdivisionQuantization::None
483 Вызывает ParentWindow->RequestDestroyWindow()
484 Возвращает FReply::Handled()
```

<a id="sym-661976"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530902

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 493 · function

```
FReply SConformMidiFileLengthDialog::Construct::__anon8f3da8530902()
```

Лямбда AST · строки 493–507

```
492 Захват лямбды — [this, ParentWindow = InArgs._ParentWindow]
494 Записывает в bDoForAll значение true
495 Записывает в bUserTookAction значение true
496 Записывает в ConformDirection значение (EMidiFileQuantizeDirection)StaticEnum<EMidiFileQuantizeDirection>()->GetValueByNameString(*SelectedDirection)
497 Если (SelectedQuantizationSubdivision)
499   Записывает в ConformSubdivision значение SelectedQuantizationSubdivision->Value
501 Иначе
503   Записывает в ConformSubdivision значение EMidiClockSubdivisionQuantization::None
505 Вызывает ParentWindow->RequestDestroyWindow()
506 Возвращает FReply::Handled()
```

<a id="sym-661977"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530a02

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 515 · function

```
FReply SConformMidiFileLengthDialog::Construct::__anon8f3da8530a02()
```

Лямбда AST · строки 515–521

```
514 Захват лямбды — [this, ParentWindow = InArgs._ParentWindow]
516 Записывает в bDoForAll значение false
517 Записывает в bUserTookAction значение true
518 Записывает в ConformSubdivision значение EMidiClockSubdivisionQuantization::None
519 Вызывает ParentWindow->RequestDestroyWindow()
520 Возвращает FReply::Handled()
```

<a id="sym-661978"></a>

## SConformMidiFileLengthDialog::Construct::__anon8f3da8530b02

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.cpp, строка 529 · function

```
FReply SConformMidiFileLengthDialog::Construct::__anon8f3da8530b02()
```

Лямбда AST · строки 529–535

```
528 Захват лямбды — [this, ParentWindow = InArgs._ParentWindow]
530 Записывает в bDoForAll значение true
531 Записывает в bUserTookAction значение true
532 Записывает в ConformSubdivision значение EMidiClockSubdivisionQuantization::None
533 Вызывает ParentWindow->RequestDestroyWindow()
534 Возвращает FReply::Handled()
```

<a id="sym-661979"></a>

## UMidiFileFactory::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 31 · prototype

```
FText UMidiFileFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661954)

Комментарий исходника

```
~ BEGIN UFactory interface
```

<a id="sym-661980"></a>

## UMidiFileFactory::GetToolTip

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 32 · prototype

```
FText UMidiFileFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0662.md#sym-661955)

<a id="sym-661981"></a>

## UMidiFileFactory::FactoryCanImport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 33 · prototype

```
bool UMidiFileFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0662.md#sym-661956)

<a id="sym-661982"></a>

## UMidiFileFactory::FactoryCreateFile

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 34 · prototype

```
UObject * UMidiFileFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0662.md#sym-661957)

<a id="sym-661983"></a>

## UMidiFileFactory::CleanUp

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 35 · prototype

```
void UMidiFileFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0662.md#sym-661958)

<a id="sym-661984"></a>

## UMidiFileFactory::CanReimport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 39 · prototype

```
bool UMidiFileFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0662.md#sym-661959)

Комментарий исходника

```
~ BEGIN FReimportHandler interface --
```

<a id="sym-661985"></a>

## UMidiFileFactory::SetReimportPaths

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 40 · prototype

```
void UMidiFileFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0662.md#sym-661960)

<a id="sym-661986"></a>

## UMidiFileFactory::Reimport

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 41 · prototype

```
EReimportResult::Type UMidiFileFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0662.md#sym-661961)

<a id="sym-661987"></a>

## UMidiFileFactory::PostImportCleanUp

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 42 · prototype

```
void UMidiFileFactory::PostImportCleanUp()
```

[Разбор связанной реализации](symbols-0662.md#sym-661962)

<a id="sym-661988"></a>

## UMidiFileFactory::LengthCanBeTriviallyConformed

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 46 · prototype

```
bool UMidiFileFactory::LengthCanBeTriviallyConformed(UMidiFile * MidiFile)
```

[Разбор связанной реализации](symbols-0662.md#sym-661964)

<a id="sym-661989"></a>

## UMidiFileFactory::AskOrDoTrivialConform

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 58 · prototype

```
void UMidiFileFactory::AskOrDoTrivialConform(UMidiFile * MidiFileAsset,bool bIsOneOfMany,UMidiFileFactory * CallingFactory,int32 CurrentLengthTicks,int32 QuantizedLengthTick)
```

[Разбор связанной реализации](symbols-0662.md#sym-661965)

Комментарий исходника

```
making these static means we can call them from other places in the editor UI...
```

<a id="sym-661990"></a>

## UMidiFileFactory::AskOrDoGrossConform

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 59 · prototype

```
void UMidiFileFactory::AskOrDoGrossConform(UMidiFile * MidiFileAsset,bool bIsOneOfMany,UMidiFileFactory * CallingFactory,int32 CurrentLengthTicks,int32 QuantizedLengthTick,EMidiClockSubdivisionQuantization BestSubdivision)
```

[Разбор связанной реализации](symbols-0662.md#sym-661966)

<a id="sym-661991"></a>

## UMidiFileFactory::CheckImportedFilesForValidLengths

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 62 · prototype

```
void UMidiFileFactory::CheckImportedFilesForValidLengths()
```

[Разбор связанной реализации](symbols-0662.md#sym-661963)

<a id="sym-661992"></a>

## SConformMidiFileLengthDialog::SLATE_BEGIN_ARGS

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 74 · function

```
SConformMidiFileLengthDialog::SLATE_BEGIN_ARGS(SConformMidiFileLengthDialog)
```

AST · строки 74–80

```
75 Инициализирует — : _ParentWindow() , _bMultipleFiles(false) , _FileDescription() , _RecommendedDirection(EMidiFileQuantizeDirection::Nearest) , _RecommendedSubdivision(EMidiClockSubdivisionQuantization::Bar)
80 Пустое тело функции.
```

<a id="sym-661993"></a>

## SConformMidiFileLengthDialog::SLATE_ARGUMENT

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 82 · prototype

```
SConformMidiFileLengthDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-661994"></a>

## SConformMidiFileLengthDialog::FSubdivisionEntry::FSubdivisionEntry

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiFileFactory.h, строка 106 · function

```
SConformMidiFileLengthDialog::FSubdivisionEntry::FSubdivisionEntry(EMidiClockSubdivisionQuantization InValue,const FString & InString)
```

AST · строки 106–109

```
107 Инициализирует — : Value(InValue) , DisplayString(InString)
109 Пустое тело функции.
```

<a id="sym-661995"></a>

## FMidiNoteCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.cpp, строка 16 · function

```
void FMidiNoteCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–37

```
18 Записывает в MidiNoteValuePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMidiNote, NoteNumber))
20 Объявляет — FPropertyComboBoxArgs ComboArgs(MidiNoteValuePropertyHandle, FOnGetPropertyComboBoxStrings::CreateSP(this, &FMidiNoteCustomization::OnGetStrings), FOnGetPropertyComboBoxValue::CreateSP(this, &FMidiNoteCustomization::OnGetValueString), FOnPropertyComboBoxValueSelected::CreateSP(this, &FMidiNoteCustomization::OnValueStringSelected) );
25 Записывает в ComboArgs.ShowSearchForItemCount значение 1
27 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), FText::GetEmpty()) ] .ValueContent() .MaxDesiredWidth(0.0f) // don't constrain the combo button width [ PropertyCustomizationHelpers::MakePropertyComboBox(ComboArgs) ]
```

<a id="sym-661996"></a>

## FMidiNoteCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.cpp, строка 40 · function

```
void FMidiNoteCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-661997"></a>

## FMidiNoteCustomization::OnValueStringSelected

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.cpp, строка 45 · function

```
void FMidiNoteCustomization::OnValueStringSelected(const FString & SelectedString)
```

AST · строки 45–51

```
47 Если (!MidiNoteValuePropertyHandle.IsValid() || !MidiNoteValuePropertyHandle->IsValidHandle())
48   Завершает вызов без значения
50 Вызывает MidiNoteValuePropertyHandle->SetValue(FMidiNote::NoteNumberFromEditorString(SelectedString))
```

<a id="sym-661998"></a>

## FMidiNoteCustomization::OnGetStrings

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.cpp, строка 54 · function

```
void FMidiNoteCustomization::OnGetStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 54–61

```
56 Цикл — for (uint8 NoteNumber = Harmonix::Midi::Constants::GMinNote; NoteNumber < Harmonix::Midi::Constants::GMaxNumNotes; ++NoteNumber)
58   Вызывает OutStrings.Add(MakeShared<FString>(FMidiNote(NoteNumber).ToEditorString()))
59   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-661999"></a>

## FMidiNoteCustomization::OnGetValueString

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.cpp, строка 63 · function

```
FString FMidiNoteCustomization::OnGetValueString() const
```

AST · строки 63–82

```
65 Если (!MidiNoteValuePropertyHandle.IsValid() || !MidiNoteValuePropertyHandle->IsValidHandle())
66   Возвращает LOCTEXT("MidiNote_None", "INVALID").ToString()
68 Объявляет — uint8 NoteNumber;
69 Объявляет — const FPropertyAccess::Result RowResult = MidiNoteValuePropertyHandle->GetValue(NoteNumber);
70 Если (RowResult == FPropertyAccess::Success)
72   Возвращает FMidiNote(NoteNumber).ToEditorString()
74 Иначе
74   Если (RowResult == FPropertyAccess::Fail)
76     Возвращает LOCTEXT("MidiNote_None", "INVALID").ToString()
78   Иначе
80     Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
```

<a id="sym-662000"></a>

## FMidiNoteCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/Private/MidiNoteCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FMidiNoteCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMidiNoteCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FMidiNoteCustomization)
```

