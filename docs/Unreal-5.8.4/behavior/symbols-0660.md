# Записи 659001–660000

[По модулям](README.md) · [Предыдущий том](symbols-0659.md) · [Следующий том](symbols-0661.md)

<a id="sym-659001"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 175 · function

```
void HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Reset(const FResetParams & Params)
```

AST · строки 175–185

```
177 Записывает в bRunning значение false
178 Вызывает Outputs.Capture->Reset()
179 Записывает в *Outputs.CaptureDuration значение 0.0f
180 Вызывает Outputs.Play->Reset()
181 Записывает в *Outputs.PlayDuration значение 0.0f
182 Записывает в *Outputs.Reverse значение false
183 Вызывает Outputs.Reset->Reset()
184 Вызывает PulseGenerator.Reset()
```

<a id="sym-659002"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 187 · function

```
void HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Execute()
```

AST · строки 187–246

```
189 Вызывает Outputs.Capture->AdvanceBlock()
190 Вызывает Outputs.Play->AdvanceBlock()
191 Вызывает Outputs.Reset->AdvanceBlock()
193 Вызывает PulseGenerator.SetInterval({ *Inputs.Spacing, *Inputs.Spacing, 1, 0 })
200 Если (!bRunning && Inputs.Start->IsTriggeredInBlock())
202   Записывает в bTriggerStart значение true
205 Вызывает PulseGenerator.Process(*Inputs.MidiClock, [this](const Midi::Ops::FPulseGenerator::FPulseInfo& Pulse) { if (bRunning) { const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator(); EMusicTimeSpanLengthUnits AudibleDuration = static_cast<EMusicTimeSpanLengthUnits>(Inputs.AudibleDuration->ToInt()); int32 NumTicksToPlay = MusicalTimeSpan::CalculateMusicalSpanLengthTicks(AudibleDuration, SongMaps, Pulse.Tick); float MsOfPlayStart = SongMaps.TickToMs(Pulse.Tick); float MsOfPlayEnd = SongMaps.TickToMs(Pulse.Tick + NumTicksToPlay); float NewPlayDuration = ((MsOfPlayEnd - MsOfPlayStart) / 1000.0f) / Inputs.MidiClock->GetSpeedAtBlockSampleFrame(Pulse.BlockFrameIndex); *Outputs.PlayDuration = NewPlayDuration; *Outputs.Reverse = *Inputs.Reverse; Outputs.Play->TriggerFrame(Pulse.BlockFrameIndex); } if (!bRunning && bTriggerStart) { const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator(); EMusicTimeSpanLengthUnits CaptureDuration = static_cast<EMusicTimeSpanLengthUnits>(Inputs.CaptureDuration->ToInt()); int32 NumTicksToCapture = MusicalTimeSpan::CalculateMusicalSpanLengthTicks(CaptureDuration, SongMaps, Pulse.Tick); float MsOfCaptureStart = SongMaps.TickToMs(Pulse.Tick); float MsOfCaptureEnd = SongMaps.TickToMs(Pulse.Tick + NumTicksToCapture); *Outputs.CaptureDuration = ((MsOfCaptureEnd - MsOfCaptureStart) / 1000.0f) / Inputs.MidiClock->GetSpeedAtBlockSampleFrame(Pulse.BlockFrameIndex); Outputs.Capture->TriggerFrame(Pulse.BlockFrameIndex); bRunning = true; } bTriggerStart = false; }, [this](const Midi::Ops::FPulseGenerator::FPulseInfo& PulseOff) { })
240 Если (bRunning && Inputs.Start->Last() < Inputs.Stop->Last())
242   Записывает в bTriggerStart значение false
243   Записывает в bRunning значение false
244   Вызывает Outputs.Reset->TriggerFrame(Inputs.Stop->Last())
```

<a id="sym-659003"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Execute::__anona78f66300202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 207 · function

```
HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Execute::__anona78f66300202(const Midi::Ops::FPulseGenerator::FPulseInfo& Pulse)
```

Лямбда AST · строки 207–234

```
206 Захват лямбды — [this]
208 Если (bRunning)
210   Объявляет — const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator();
211   Объявляет — EMusicTimeSpanLengthUnits AudibleDuration = static_cast<EMusicTimeSpanLengthUnits>(Inputs.AudibleDuration->ToInt());
212   Объявляет — int32 NumTicksToPlay = MusicalTimeSpan::CalculateMusicalSpanLengthTicks(AudibleDuration, SongMaps, Pulse.Tick);
213   Объявляет — float MsOfPlayStart = SongMaps.TickToMs(Pulse.Tick);
214   Объявляет — float MsOfPlayEnd = SongMaps.TickToMs(Pulse.Tick + NumTicksToPlay);
215   Объявляет — float NewPlayDuration = ((MsOfPlayEnd - MsOfPlayStart) / 1000.0f) / Inputs.MidiClock->GetSpeedAtBlockSampleFrame(Pulse.BlockFrameIndex);
216   Записывает в *Outputs.PlayDuration значение NewPlayDuration
217   Записывает в *Outputs.Reverse значение *Inputs.Reverse
218   Вызывает Outputs.Play->TriggerFrame(Pulse.BlockFrameIndex)
221 Если (!bRunning && bTriggerStart)
223   Объявляет — const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator();
224   Объявляет — EMusicTimeSpanLengthUnits CaptureDuration = static_cast<EMusicTimeSpanLengthUnits>(Inputs.CaptureDuration->ToInt());
225   Объявляет — int32 NumTicksToCapture = MusicalTimeSpan::CalculateMusicalSpanLengthTicks(CaptureDuration, SongMaps, Pulse.Tick);
226   Объявляет — float MsOfCaptureStart = SongMaps.TickToMs(Pulse.Tick);
227   Объявляет — float MsOfCaptureEnd = SongMaps.TickToMs(Pulse.Tick + NumTicksToCapture);
228   Записывает в *Outputs.CaptureDuration значение ((MsOfCaptureEnd - MsOfCaptureStart) / 1000.0f) / Inputs.MidiClock->GetSpeedAtBlockSampleFrame(Pulse.BlockFrameIndex)
229   Вызывает Outputs.Capture->TriggerFrame(Pulse.BlockFrameIndex)
230   Записывает в bRunning значение true
233 Записывает в bTriggerStart значение false
```

<a id="sym-659004"></a>

## HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Execute::__anona78f66300302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 236 · function

```
HarmonixMetasound::StutterControllerNode::FStutterControllerOperator::Execute::__anona78f66300302(const Midi::Ops::FPulseGenerator::FPulseInfo& PulseOff)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [this]
236 Пустое тело функции.
```

<a id="sym-659005"></a>

## HarmonixMetasound::StutterControllerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterControllerNode.cpp, строка 260 · prototype

```
HarmonixMetasound::StutterControllerNode::METASOUND_REGISTER_NODE(FStutterControllerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-659006"></a>

## HarmonixMetasound::StutterSequencerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 29 · prototype

```
HarmonixMetasound::StutterSequencerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enabled,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659007"></a>

## HarmonixMetasound::StutterSequencerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 31 · prototype

```
HarmonixMetasound::StutterSequencerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659008"></a>

## HarmonixMetasound::StutterSequencerNode::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 46 · function

```
FVertexInterface HarmonixMetasound::StutterSequencerNode::GetVertexInterface()
```

AST · строки 46–69

```
48 Объявляет — FInputVertexInterface InputInterface;
49 Объявляет — FOutputVertexInterface OutputInterface;
51 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enabled)))
52 Вызывает InputInterface.Add(TInputDataVertex<FStutterSequenceAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::StutterSequence)))
53 Вызывает InputInterface.Add(TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)))
54 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Start)))
55 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Stop)))
57 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Capture)))
58 Вызывает OutputInterface.Add(TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::CaptureDuration)))
59 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Play)))
60 Вызывает OutputInterface.Add(TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::PlayDuration)))
61 Вызывает OutputInterface.Add(TOutputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Reverse)))
62 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Reset)))
64 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-659009"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::FStutterSequencerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 93 · function

```
HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::FStutterSequencerOperator(const FBuildOperatorParams & Params,FInputs && Inputs,FOutputs && Outputs)
```

AST · строки 93–98

```
94 Инициализирует — : Inputs(MoveTemp(Inputs)) , Outputs(MoveTemp(Outputs))
97 Вызывает Reset(Params)
```

<a id="sym-659010"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 100 · function

```
const FNodeClassMetadata & HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::GetNodeInfo()
```

Границы Ctags · строки 100–120

```
102 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty(); Info.ClassName = { HarmonixNodeNamespace, TEXT("StutterSequencer"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("StutterSequencer_DisplayName", "Stutter Sequencer"); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix }; Info.Description = METASOUND_LOCTEXT("StutterSequencer_Description", "Takes a Stutter Sequence asset and uses it to control a Simple Sampler node to create a stutter edit effect."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); return Info; };
117 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
119 Возвращает Info
```

<a id="sym-659011"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::GetNodeInfo::__anon73455bf70102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 103 · function

```
FNodeClassMetadata HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::GetNodeInfo::__anon73455bf70102()
```

Лямбда AST · строки 103–115

```
102 Захват лямбды — []
104 Объявляет — FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty();
105 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("StutterSequencer"), TEXT("") }
106 Записывает в Info.MajorVersion значение 0
107 Записывает в Info.MinorVersion значение 1
108 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("StutterSequencer_DisplayName", "Stutter Sequencer")
109 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix }
110 Записывает в Info.Description значение METASOUND_LOCTEXT("StutterSequencer_Description", "Takes a Stutter Sequence asset and uses it to control a Simple Sampler node to create a stutter edit effect.")
111 Записывает в Info.Author значение PluginAuthor
112 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
113 Записывает в Info.DefaultInterface значение GetVertexInterface()
114 Возвращает Info
```

<a id="sym-659012"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 122 · function

```
TUniquePtr<IOperator> HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 122–148

```
124 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
126 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnabledName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FStutterSequenceAsset>(Inputs::StutterSequenceName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(Inputs::MidiClockName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::StartName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<FTrigger>(Inputs::StopName, InParams.OperatorSettings), };
134 Объявляет — FOutputs Outputs { FTriggerWriteRef::CreateNew(InParams.OperatorSettings), FFloatWriteRef::CreateNew(), FTriggerWriteRef::CreateNew(InParams.OperatorSettings), FFloatWriteRef::CreateNew(), FBoolWriteRef::CreateNew(), FTriggerWriteRef::CreateNew(InParams.OperatorSettings), };
143 Возвращает MakeUnique<FStutterSequencerOperator>( InParams, MoveTemp(Inputs), MoveTemp(Outputs) )
```

<a id="sym-659013"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 150 · function

```
void HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 150–157

```
152 Вызывает InVertexData.BindReadVertex(Inputs::EnabledName, Inputs.Enabled)
153 Вызывает InVertexData.BindReadVertex(Inputs::StutterSequenceName, Inputs.StutterSequence)
154 Вызывает InVertexData.BindReadVertex(Inputs::MidiClockName, Inputs.MidiClock)
155 Вызывает InVertexData.BindReadVertex(Inputs::StartName, Inputs.Start)
156 Вызывает InVertexData.BindReadVertex(Inputs::StopName, Inputs.Stop)
```

<a id="sym-659014"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 159 · function

```
void HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 159–167

```
161 Вызывает InVertexData.BindReadVertex(Outputs::CaptureName, Outputs.Capture)
162 Вызывает InVertexData.BindReadVertex(Outputs::CaptureDurationName, Outputs.CaptureDuration)
163 Вызывает InVertexData.BindReadVertex(Outputs::PlayName, Outputs.Play)
164 Вызывает InVertexData.BindReadVertex(Outputs::PlayDurationName, Outputs.PlayDuration)
165 Вызывает InVertexData.BindReadVertex(Outputs::ReverseName, Outputs.Reverse)
166 Вызывает InVertexData.BindReadVertex(Outputs::ResetName, Outputs.Reset)
```

<a id="sym-659015"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 169 · function

```
void HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::Reset(const FResetParams & Params)
```

AST · строки 169–183

```
171 Записывает в StutterTable значение Inputs.StutterSequence->GetRenderable()
172 Записывает в bRunning значение false
173 Записывает в StartTick значение -1
174 Записывает в NextStutterTick значение -1
175 Записывает в CurrentStutterEntryIndex значение 0
176 Записывает в NumStuttersPlayedThisEntry значение 0
177 Вызывает Outputs.Capture->Reset()
178 Записывает в *Outputs.CaptureDuration значение 0.0f
179 Вызывает Outputs.Play->Reset()
180 Записывает в *Outputs.PlayDuration значение 0.0f
181 Записывает в *Outputs.Reverse значение false
182 Вызывает Outputs.Reset->Reset()
```

<a id="sym-659016"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 185 · function

```
void HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::Execute()
```

AST · строки 185–301

```
187 Вызывает Outputs.Capture->AdvanceBlock()
188 Вызывает Outputs.Play->AdvanceBlock()
189 Вызывает Outputs.Reset->AdvanceBlock()
191 Вызывает CheckForUpdatedStutterTable()
194 Если (!StutterTable || !*Inputs.Enabled || (!bRunning && !Inputs.Start->IsTriggeredInBlock()))
196   Если (bRunning)
198     Записывает в bRunning значение false
199     Если (StutterTable && StutterTable->ResetOnCompletion)
201       Вызывает Outputs.Reset->TriggerFrame(0)
204   Завершает вызов без значения
207 Если (Inputs.MidiClock->GetTransportStateAtStartOfBlock() != EMusicPlayerTransportState::Playing && Inputs.MidiClock->GetTransportStateAtEndOfBlock() != EMusicPlayerTransportState::Playing)
211   Завершает вызов без значения
214 Если (StutterTable->ResetOnCompletion)
216   Перебор — for (int32 StopFrame : Inputs.Stop->GetTriggeredFrames())
218     Вызывает Outputs.Reset->TriggerFrame(StopFrame)
222 Если (!bRunning)
225   Объявляет — int32 BlockFrame = Inputs.Start->Last();
226   Вызывает Outputs.Capture->TriggerFrame(BlockFrame)
227   Записывает в StartTick значение Inputs.MidiClock->GetNextTickToProcessAtBlockFrame(BlockFrame)
228   Записывает в NextStutterTick значение StartTick
229   Записывает в CurrentStutterEntryIndex значение 0
230   Записывает в NumStuttersPlayedThisEntry значение 0
231   Объявляет — const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator();
232   Объявляет — int32 NumTicksToCapture = MusicalTimeSpan::CalculateMusicalSpanLengthTicks(StutterTable->CaptureDuration, SongMaps, StartTick);
233   Объявляет — float MsOfCaptureStart = SongMaps.TickToMs(StartTick);
234   Объявляет — float MsOfCaptureEnd = SongMaps.TickToMs(StartTick + NumTicksToCapture);
235   Записывает в *Outputs.CaptureDuration значение ((MsOfCaptureEnd - MsOfCaptureStart) / 1000.0f) / Inputs.MidiClock->GetSpeedAtBlockSampleFrame(BlockFrame)
236   Записывает в bRunning значение true
239 Перебор — for (const FMidiClockEvent& Event : Inputs.MidiClock->GetMidiClockEventsInBlock())
241   Объявляет — using namespace MidiClockMessageTypes;
243   Если (const FAdvance* AsAdvance = Event.TryGet<FAdvance>())
245     Если (AsAdvance->LastTickToProcess() >= NextStutterTick)
248       Если (CurrentStutterEntryIndex == StutterTable->Stutters.Num())
251         Записывает в NextStutterTick значение -1
252         Записывает в bRunning значение false
253         Если (StutterTable->ResetOnCompletion)
255           Вызывает Outputs.Reset->TriggerFrame(Event.BlockFrameIndex)
257         Выходит из ближайшего цикла или switch — break;
261       Вызывает Outputs.Play->TriggerFrame(Event.BlockFrameIndex)
265       Объявляет — const ISongMapEvaluator& SongMaps = Inputs.MidiClock->GetSongMapEvaluator();
266       Объявляет — int32 NumTicksToPlay = MusicalTimeSpan::CalculateMusicalSpanLengthTicks(StutterTable->Stutters[CurrentStutterEntryIndex].AudibleDuration, SongMaps, NextStutterTick);
267       Объявляет — int32 NumTicksToNextStutter = MusicalTimeSpan::CalculateMusicalSpanLengthTicks(StutterTable->Stutters[CurrentStutterEntryIndex].Spacing, SongMaps, NextStutterTick);
268       Если (NumTicksToNextStutter < NumTicksToPlay)
270         Записывает в NumTicksToPlay значение NumTicksToNextStutter
272       Объявляет — float MsOfPlayStart = SongMaps.TickToMs(NextStutterTick);
273       Объявляет — float MsOfPlayEnd = SongMaps.TickToMs(NextStutterTick + NumTicksToPlay);
274       Объявляет — float NewPlayDuration = ((MsOfPlayEnd - MsOfPlayStart) / 1000.0f) / Inputs.MidiClock->GetSpeedAtBlockSampleFrame(Event.BlockFrameIndex);
275       Записывает в *Outputs.PlayDuration значение NewPlayDuration
277       Записывает в *Outputs.Reverse значение StutterTable->Stutters[CurrentStutterEntryIndex].Reverse
279       Обновляет NextStutterTick операцией += с NumTicksToNextStutter
280       Операция — ++NumStuttersPlayedThisEntry
281       Если (NumStuttersPlayedThisEntry >= StutterTable->Stutters[CurrentStutterEntryIndex].Count)
283         Операция — ++CurrentStutterEntryIndex
284         Записывает в NumStuttersPlayedThisEntry значение 0
291 Если (Inputs.Start->Last() < Inputs.Stop->Last())
293   Записывает в bRunning значение false
294   Записывает в StartTick значение -1
295   Записывает в NextStutterTick значение -1
296   Если (StutterTable->ResetOnCompletion)
298     Вызывает Outputs.Reset->TriggerFrame(Inputs.Stop->Last())
```

<a id="sym-659017"></a>

## HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::CheckForUpdatedStutterTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 303 · function

```
void HarmonixMetasound::StutterSequencerNode::FStutterSequencerOperator::CheckForUpdatedStutterTable()
```

AST · строки 303–319

```
305 Объявляет — FStutterSequenceTableProxy::NodePtr Tester = Inputs.StutterSequence->GetRenderable();
306 Если (Tester != StutterTable)
308   Записывает в StutterTable значение Inputs.StutterSequence->GetRenderable()
309   Завершает вызов без значения
311 Если (StutterTable)
313   Объявляет — TRefCountedAudioRenderableWithQueuedChanges<FStutterSequenceTable>* AsTableWithPossibleChanges = StutterTable;
314   Если (AsTableWithPossibleChanges->HasUpdate())
316     Записывает в StutterTable значение AsTableWithPossibleChanges->GetUpdate()
```

<a id="sym-659018"></a>

## HarmonixMetasound::StutterSequencerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/StutterSequencerNode.cpp, строка 334 · prototype

```
HarmonixMetasound::StutterSequencerNode::METASOUND_REGISTER_NODE(FStutterSequencerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-659019"></a>

## HarmonixMetasound::TapeSSNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 27 · prototype

```
HarmonixMetasound::TapeSSNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Enabled,CommonPinNames::Inputs::Enable)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659020"></a>

## HarmonixMetasound::TapeSSNode::CreateVertexNames

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 43 · function

```
TArray<FVertexName> HarmonixMetasound::TapeSSNode::CreateVertexNames(const TCHAR * Prefix,int32 NumChannels)
```

AST · строки 43–57

```
45 Объявляет — TStringBuilder<32> NameStr;
46 Объявляет — TArray<FVertexName> Names;
47 Вызывает Names.AddUninitialized(NumChannels)
49 Цикл — for (int ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
51   Операция — NameStr << Prefix << ChannelIndex
52   Записывает в Names[ChannelIndex] значение *NameStr
53   Вызывает NameStr.Reset()
56 Возвращает Names
```

<a id="sym-659021"></a>

## HarmonixMetasound::TapeSSNode::GetAudioInputDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 63 · function

```
const FText HarmonixMetasound::TapeSSNode::GetAudioInputDisplayName(uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "AudioInputDisplayName", "In {0}", ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает METASOUND_LOCTEXT_FORMAT("AudioInputDisplayName", "In {0}", ChannelIndex)
```

<a id="sym-659022"></a>

## HarmonixMetasound::TapeSSNode::GetAudioOutputDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 68 · function

```
const FText HarmonixMetasound::TapeSSNode::GetAudioOutputDisplayName(uint32 ChannelIndex)
```

Возвращает результат METASOUND_LOCTEXT_FORMAT с аргументами "AudioOutputDisplayName", "Out {0}", ChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает METASOUND_LOCTEXT_FORMAT("AudioOutputDisplayName", "Out {0}", ChannelIndex)
```

<a id="sym-659023"></a>

## HarmonixMetasound::TapeSSNode::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 74 · function

```
FVertexInterface HarmonixMetasound::TapeSSNode::GetVertexInterface(int32 NumChannels)
```

AST · строки 74–124

```
76 Объявляет — using namespace HarmonixMetasound::TapeSSNode;
78 Объявляет — FInputVertexInterface InputInterface;
79 Объявляет — FOutputVertexInterface OutputInterface;
81 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Enabled)))
82 Вызывает InputInterface.Add(TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Stop)))
83 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::RampDuration)))
85 Вызывает OutputInterface.Add(TOutputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::InputAudioInUse)))
86 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OnStopped)))
87 Вызывает OutputInterface.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::OnFullSpeed)))
88 Вызывает OutputInterface.Add(TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::CurrentSpeed)))
90 Вызывает check (InputInterface.Num() == Inputs::kNumNonAudioInputs)
91 Вызывает check (NumChannels <= kMaxChannels)
93 Объявляет — TStringBuilder<32> NameStr;
94 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
96   Ветка препроцессора — #if WITH_EDITOR
97     Объявляет — const FDataVertexMetadata AudioInputMetadata { METASOUND_LOCTEXT("AudioInputDescription", "Audio Input"), GetAudioInputDisplayName(ChannelIndex) };
102     Ветка препроцессора — #else
103       Объявляет — const FDataVertexMetadata AudioInputMetadata;
105   Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(AudioInputNames[ChannelIndex], AudioInputMetadata))
107   Ветка препроцессора — #if WITH_EDITOR
108     Объявляет — const FDataVertexMetadata AudioOutputMetadata { METASOUND_LOCTEXT("AudioOutputDescription", "Audio Output"), GetAudioOutputDisplayName(ChannelIndex) };
113     Ветка препроцессора — #else
114       Объявляет — const FDataVertexMetadata AudioOutputMetadata;
116   Вызывает OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(AudioOutputNames[ChannelIndex], AudioOutputMetadata))
119 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-659024"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::FTapeSSOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 146 · function

```
HarmonixMetasound::TapeSSNode::FTapeSSOperator::FTapeSSOperator(const FBuildOperatorParams & Params,FInputs && Inputs,FOutputs && Outputs)
```

AST · строки 146–153

```
147 Инициализирует — : Inputs(MoveTemp(Inputs)) , Outputs(MoveTemp(Outputs))
150 Объявляет — TSharedPtr<const FTapeSSNodeOperatorData> InOperatorData = StaticCastSharedPtr<const FTapeSSNodeOperatorData>(Params.Node.GetOperatorData());
151 Записывает в MaxRampSeconds значение InOperatorData ? InOperatorData->MaxRampSeconds : 5.0f
152 Вызывает Reset(Params)
```

<a id="sym-659025"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 155 · function

```
const FNodeClassMetadata & HarmonixMetasound::TapeSSNode::FTapeSSOperator::GetNodeInfo()
```

Границы Ctags · строки 155–175

```
157 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty(); Info.ClassName = { HarmonixNodeNamespace, TEXT("TapeSS"), TEXT("") }; Info.MajorVersion = 0; Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("TapeSS_DisplayName", "Tape Stop/Start"); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix }; Info.Description = METASOUND_LOCTEXT("TapeSS_Description", "Simulates the stopping and starting of a tape machine."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(1); return Info; };
172 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
174 Возвращает Info
```

<a id="sym-659026"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::GetNodeInfo::__anon9612a8810102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 158 · function

```
FNodeClassMetadata HarmonixMetasound::TapeSSNode::FTapeSSOperator::GetNodeInfo::__anon9612a8810102()
```

Лямбда AST · строки 158–170

```
157 Захват лямбды — []
159 Объявляет — FNodeClassMetadata Info = FNodeClassMetadata::GetEmpty();
160 Записывает в Info.ClassName значение { HarmonixNodeNamespace, TEXT("TapeSS"), TEXT("") }
161 Записывает в Info.MajorVersion значение 0
162 Записывает в Info.MinorVersion значение 1
163 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("TapeSS_DisplayName", "Tape Stop/Start")
164 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix }
165 Записывает в Info.Description значение METASOUND_LOCTEXT("TapeSS_Description", "Simulates the stopping and starting of a tape machine.")
166 Записывает в Info.Author значение PluginAuthor
167 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
168 Записывает в Info.DefaultInterface значение GetVertexInterface(1)
169 Возвращает Info
```

<a id="sym-659027"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 177 · function

```
TUniquePtr<IOperator> HarmonixMetasound::TapeSSNode::FTapeSSOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 177–211

```
179 Объявляет — const FVertexInterface& NodeInterface = InParams.Node.GetVertexInterface();
180 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
182 Объявляет — TArray<FAudioBufferReadRef> AudioInputs;
183 Объявляет — TArray<FAudioBufferWriteRef> AudioOutputs;
184 Объявляет — int32 NumAudioChannels = NodeInterface.GetInputInterface().Num() - Inputs::kNumNonAudioInputs;
185 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumAudioChannels; ++ChannelIndex)
187   Вызывает AudioInputs.Emplace(InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(AudioInputNames[ChannelIndex], InParams.OperatorSettings))
188   Вызывает AudioOutputs.Emplace(TDataWriteReferenceFactory<FAudioBuffer>::CreateExplicitArgs(InParams.OperatorSettings))
191 Объявляет — FInputs Inputs { InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::EnabledName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<bool>(Inputs::StopName, InParams.OperatorSettings), InputData.GetOrCreateDefaultDataReadReference<float>(Inputs::RampDurationName, InParams.OperatorSettings), MoveTemp(AudioInputs) };
198 Объявляет — FOutputs Outputs { FBoolWriteRef::CreateNew(), FTriggerWriteRef::CreateNew(InParams.OperatorSettings), FTriggerWriteRef::CreateNew(InParams.OperatorSettings), FFloatWriteRef::CreateNew(), MoveTemp(AudioOutputs) };
206 Возвращает MakeUnique<FTapeSSOperator>( InParams, MoveTemp(Inputs), MoveTemp(Outputs) )
```

<a id="sym-659028"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 213 · function

```
void HarmonixMetasound::TapeSSNode::FTapeSSOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 213–222

```
215 Вызывает InVertexData.BindReadVertex(Inputs::EnabledName, Inputs.Enabled)
216 Вызывает InVertexData.BindReadVertex(Inputs::StopName, Inputs.Stop)
217 Вызывает InVertexData.BindReadVertex(Inputs::RampDurationName, Inputs.RampDuration)
218 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Inputs.AudioInputs.Num(); ++ChannelIndex)
220   Вызывает InVertexData.BindReadVertex(AudioInputNames[ChannelIndex], Inputs.AudioInputs[ChannelIndex])
```

<a id="sym-659029"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 224 · function

```
void HarmonixMetasound::TapeSSNode::FTapeSSOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 224–234

```
226 Вызывает InVertexData.BindReadVertex(Outputs::InputAudioInUseName, Outputs.InputAudioInUse)
227 Вызывает InVertexData.BindReadVertex(Outputs::OnStoppedName, Outputs.OnStopped)
228 Вызывает InVertexData.BindReadVertex(Outputs::OnFullSpeedName, Outputs.OnFullSpeed)
229 Вызывает InVertexData.BindReadVertex(Outputs::CurrentSpeedName, Outputs.CurrentSpeed)
230 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Outputs.AudioOutputs.Num(); ++ChannelIndex)
232   Вызывает InVertexData.BindReadVertex(AudioOutputNames[ChannelIndex], Outputs.AudioOutputs[ChannelIndex])
```

<a id="sym-659030"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 236 · function

```
void HarmonixMetasound::TapeSSNode::FTapeSSOperator::Reset(const FResetParams & Params)
```

AST · строки 236–245

```
238 Вызывает TapeSS.Prepare(Params.OperatorSettings.GetSampleRate(), Inputs.AudioInputs.Num(), MaxRampSeconds)
239 Записывает в *Outputs.InputAudioInUse значение true
240 Вызывает Outputs.OnStopped->Reset()
241 Вызывает Outputs.OnFullSpeed->Reset()
242 Записывает в *Outputs.CurrentSpeed значение 0.0f
243 Вызывает ChannelInputPointers.SetNumUninitialized(Inputs.AudioInputs.Num())
244 Вызывает ChannelOutputPointers.SetNumUninitialized(Inputs.AudioInputs.Num())
```

<a id="sym-659031"></a>

## HarmonixMetasound::TapeSSNode::FTapeSSOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 247 · function

```
void HarmonixMetasound::TapeSSNode::FTapeSSOperator::Execute()
```

AST · строки 247–296

```
249 Вызывает Outputs.OnStopped->AdvanceBlock()
250 Вызывает Outputs.OnFullSpeed->AdvanceBlock()
252 Если (!*Inputs.Enabled)
254   Записывает в *Outputs.InputAudioInUse значение true
255   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Outputs.AudioOutputs.Num(); ++ChannelIndex)
257     Вызывает FMemory::Memcpy(Outputs.AudioOutputs[ChannelIndex]->GetData(), Inputs.AudioInputs[ChannelIndex]->GetData(), sizeof(float) * Outputs.AudioOutputs[ChannelIndex]->Num())
259   Завершает вызов без значения
262 Если (*Inputs.Stop && TapeSS.GetState() != FTapeStopStart::EState::Stop)
264   Вызывает TapeSS.SetState(FTapeStopStart::EState::Stop, FMath::Min(*Inputs.RampDuration, MaxRampSeconds))
266 Иначе
266   Если (!*Inputs.Stop && TapeSS.GetState() == FTapeStopStart::EState::Stop)
268     Вызывает TapeSS.SetState(FTapeStopStart::EState::Play, FMath::Min(*Inputs.RampDuration, MaxRampSeconds))
271 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Inputs.AudioInputs.Num(); ++ChannelIndex)
273   Записывает в ChannelInputPointers[ChannelIndex] значение Inputs.AudioInputs[ChannelIndex]->GetData()
274   Записывает в ChannelOutputPointers[ChannelIndex] значение Outputs.AudioOutputs[ChannelIndex]->GetData()
277 Объявляет — FTapeStopStart::EPhase CurrentPhase = TapeSS.Process(ChannelInputPointers, ChannelOutputPointers, Inputs.AudioInputs[0]->Num());
278 Если (CurrentPhase != LastPhase)
280   Если (CurrentPhase == FTapeStopStart::EPhase::Playing)
282     Вызывает Outputs.OnFullSpeed->TriggerFrame(0)
284   Иначе
284     Если (CurrentPhase == FTapeStopStart::EPhase::Stopped)
286       Вызывает Outputs.OnStopped->TriggerFrame(0)
288   Записывает в LastPhase значение CurrentPhase
290 Записывает в *Outputs.InputAudioInUse значение true
291 Если (CurrentPhase == FTapeStopStart::EPhase::Stopped || (CurrentPhase == FTapeStopStart::EPhase::SlowingDown && TapeSS.GetSpeed() < 0.5f))
293   Записывает в *Outputs.InputAudioInUse значение false
295 Записывает в *Outputs.CurrentSpeed значение TapeSS.GetSpeed()
```

<a id="sym-659032"></a>

## HarmonixMetasound::TapeSSNode::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 310 · prototype

```
HarmonixMetasound::TapeSSNode::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FTapeSSNode,FHarmonixTapeSSNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

<a id="sym-659033"></a>

## FHarmonixTapeSSNodeConfiguration::OverrideDefaultInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 313 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FHarmonixTapeSSNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 313–316

```
315 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(HarmonixMetasound::TapeSSNode::GetVertexInterface(NumChannels)))
```

<a id="sym-659034"></a>

## FHarmonixTapeSSNodeConfiguration::GetOperatorData

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TapeSSNode.cpp, строка 318 · function

```
TSharedPtr<const Metasound::IOperatorData> FHarmonixTapeSSNodeConfiguration::GetOperatorData() const
```

AST · строки 318–321

```
320 Возвращает MakeShared<HarmonixMetasound::TapeSSNode::FTapeSSNodeOperatorData>(MaxRampSeconds)
```

<a id="sym-659035"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 20 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::TransportToTriggerNode::GetClassName()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("TransportToTrigger"), TEXT("") };
23 Возвращает ClassName
```

<a id="sym-659036"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 26 · function

```
int32 HarmonixMetasound::Nodes::TransportToTriggerNode::GetCurrentMajorVersion()
```

AST · строки 26–29

```
28 Возвращает 0
```

<a id="sym-659037"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 33 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Transport,CommonPinNames::Inputs::Transport)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659038"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 38 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(TransportPrepare,CommonPinNames::Outputs::TransportPrepare)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659039"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 39 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(TransportPlay,CommonPinNames::Outputs::TransportPlay)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659040"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 40 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(TransportPause,CommonPinNames::Outputs::TransportPause)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659041"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 41 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(TransportContinue,CommonPinNames::Outputs::TransportContinue)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659042"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 42 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(TransportStop,CommonPinNames::Outputs::TransportStop)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659043"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 43 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(TransportKill,CommonPinNames::Outputs::TransportKill)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659044"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 44 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(TransportSeek,CommonPinNames::Outputs::TransportSeek)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659045"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::FTransportToTriggerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 50 · function

```
HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::FTransportToTriggerOperator(const FBuildOperatorParams & InParams,const FMusicTransportEventStreamReadRef & InTransport)
```

AST · строки 50–62

```
52 Инициализирует — : TransportInPin(InTransport) , PrepareOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , PlayOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , PauseOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , ContinueOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , StopOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , KillOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , SeekOutPin(FTriggerWriteRef::CreateNew(InParams.OperatorSettings))
61 Вызывает Reset(InParams)
```

<a id="sym-659046"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 64 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::GetVertexInterface()
```

Границы Ctags · строки 64–84

```
66 Объявляет — using namespace CommonPinNames;
68 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Transport)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportPrepare)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportPlay)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportPause)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportContinue)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportStop)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportKill)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportSeek)) ) );
83 Возвращает Interface
```

<a id="sym-659047"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 86 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::GetNodeInfo()
```

Границы Ctags · строки 86–106

```
88 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("TransportToTriggerNode_DisplayName", "Music Transport to Trigger"); Info.Description = METASOUND_LOCTEXT("TransportToTriggerNode_Description", "Breaks out music transport requests into individual triggers"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
103 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
105 Возвращает Info
```

<a id="sym-659048"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::GetNodeInfo::__anonf0a1b4550102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 89 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::GetNodeInfo::__anonf0a1b4550102()
```

Лямбда AST · строки 89–101

```
88 Захват лямбды — []
90 Объявляет — FNodeClassMetadata Info;
91 Записывает в Info.ClassName значение GetClassName()
92 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
93 Записывает в Info.MinorVersion значение 1
94 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("TransportToTriggerNode_DisplayName", "Music Transport to Trigger")
95 Записывает в Info.Description значение METASOUND_LOCTEXT("TransportToTriggerNode_Description", "Breaks out music transport requests into individual triggers")
96 Записывает в Info.Author значение PluginAuthor
97 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
98 Записывает в Info.DefaultInterface значение GetVertexInterface()
99 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
100 Возвращает Info
```

<a id="sym-659049"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 108 · function

```
void HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 108–113

```
110 Объявляет — using namespace CommonPinNames;
112 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Transport), TransportInPin)
```

<a id="sym-659050"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 115 · function

```
void HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 115–126

```
117 Объявляет — using namespace CommonPinNames;
119 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportPrepare), PrepareOutPin)
120 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportPlay), PlayOutPin)
121 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportPause), PauseOutPin)
122 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportContinue), ContinueOutPin)
123 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportStop), StopOutPin)
124 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportKill), KillOutPin)
125 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportSeek), SeekOutPin)
```

<a id="sym-659051"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 128 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 128–136

```
130 Объявляет — using namespace CommonPinNames;
132 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
133 Объявляет — FMusicTransportEventStreamReadRef InTransport = InputData.GetOrCreateDefaultDataReadReference<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME(Inputs::Transport), InParams.OperatorSettings);
135 Возвращает MakeUnique<FTransportToTriggerOperator>(InParams, InTransport)
```

<a id="sym-659052"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 138 · function

```
void HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::Reset(const FResetParams & ResetParams)
```

AST · строки 138–147

```
140 Вызывает PrepareOutPin->Reset()
141 Вызывает PlayOutPin->Reset()
142 Вызывает PauseOutPin->Reset()
143 Вызывает ContinueOutPin->Reset()
144 Вызывает StopOutPin->Reset()
145 Вызывает KillOutPin->Reset()
146 Вызывает SeekOutPin->Reset()
```

<a id="sym-659053"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 149 · function

```
void HarmonixMetasound::Nodes::TransportToTriggerNode::FTransportToTriggerOperator::Execute()
```

AST · строки 149–192

```
152 Вызывает PrepareOutPin->AdvanceBlock()
153 Вызывает PlayOutPin->AdvanceBlock()
154 Вызывает PauseOutPin->AdvanceBlock()
155 Вызывает ContinueOutPin->AdvanceBlock()
156 Вызывает StopOutPin->AdvanceBlock()
157 Вызывает KillOutPin->AdvanceBlock()
158 Вызывает SeekOutPin->AdvanceBlock()
161 Объявляет — const FMusicTransportEventStream::FEventList& TransportEventsThisBlock = TransportInPin->GetTransportEventsInBlock();
163 Перебор — for (const FMusicTransportEventStream::FRequestEvent& Event : TransportEventsThisBlock)
165   Выбор ветви — switch (Event.Request)
167     Ветка EMusicPlayerTransportRequest::Prepare
168       Вызывает PrepareOutPin->TriggerFrame(Event.SampleIndex)
169       Выходит из ближайшего цикла или switch — break;
170     Ветка EMusicPlayerTransportRequest::Play
171       Вызывает PlayOutPin->TriggerFrame(Event.SampleIndex)
172       Выходит из ближайшего цикла или switch — break;
173     Ветка EMusicPlayerTransportRequest::Pause
174       Вызывает PauseOutPin->TriggerFrame(Event.SampleIndex)
175       Выходит из ближайшего цикла или switch — break;
176     Ветка EMusicPlayerTransportRequest::Continue
177       Вызывает ContinueOutPin->TriggerFrame(Event.SampleIndex)
178       Выходит из ближайшего цикла или switch — break;
179     Ветка EMusicPlayerTransportRequest::Stop
180       Вызывает StopOutPin->TriggerFrame(Event.SampleIndex)
181       Выходит из ближайшего цикла или switch — break;
182     Ветка EMusicPlayerTransportRequest::Kill
183       Вызывает KillOutPin->TriggerFrame(Event.SampleIndex)
184       Выходит из ближайшего цикла или switch — break;
185     Ветка EMusicPlayerTransportRequest::Seek
186       Вызывает SeekOutPin->TriggerFrame(Event.SampleIndex)
187       Выходит из ближайшего цикла или switch — break;
188     Ветка default
189       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-659054"></a>

## HarmonixMetasound::Nodes::TransportToTriggerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportToTriggerNode.cpp, строка 210 · prototype

```
HarmonixMetasound::Nodes::TransportToTriggerNode::METASOUND_REGISTER_NODE(FTransportToTriggerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-659055"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 21 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::GetClassName()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("TransportWavePlayerController"), TEXT("") };
24 Возвращает ClassName
```

<a id="sym-659056"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 27 · function

```
int32 HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::GetCurrentMajorVersion()
```

AST · строки 27–30

```
29 Возвращает 0
```

<a id="sym-659057"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 34 · prototype

```
HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(Transport,CommonPinNames::Inputs::Transport)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659058"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 35 · prototype

```
HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(MidiClock,CommonPinNames::Inputs::MidiClock)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659059"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::FTransportWavePlayerControllerOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 48 · function

```
HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::FTransportWavePlayerControllerOperator(const FOperatorSettings & InSettings,const FMusicTransportEventStreamReadRef & InTransport,const FMidiClockReadRef & InMidiClock,bool bInHasClockInput)
```

AST · строки 48–62

```
52 Инициализирует — : FMusicTransportControllable(EMusicPlayerTransportState::Prepared) , TransportInPin(InTransport) , MidiClockInPin(InMidiClock) , bHasClockInput(bInHasClockInput) , PlayOutPin(FTriggerWriteRef::CreateNew(InSettings)) , StopOutPin(FTriggerWriteRef::CreateNew(InSettings)) , StartTimeOutPin(FTimeWriteRef::CreateNew()) , BlockSizeFrames(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate())
61 Пустое тело функции.
```

<a id="sym-659060"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 64 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::GetVertexInterface()
```

Границы Ctags · строки 64–79

```
66 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::Transport)), TInputDataVertex<FMidiClock>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::MidiClock)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportPlay)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::TransportStop)), TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::StartTime)) ) );
78 Возвращает Interface
```

<a id="sym-659061"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 81 · function

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::GetNodeInfo()
```

Границы Ctags · строки 81–101

```
83 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 1; Info.DisplayName = METASOUND_LOCTEXT("TransportWavePlayerControllerNode_DisplayName", "Music Transport Wave Player Controller"); Info.Description = METASOUND_LOCTEXT("TransportWavePlayerControllerNode_Description", "An interface between a music transport and a wave player"); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Generators }; return Info; };
98 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
100 Возвращает Info
```

<a id="sym-659062"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::GetNodeInfo::__anonc34da0420102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 84 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::GetNodeInfo::__anonc34da0420102()
```

Лямбда AST · строки 84–96

```
83 Захват лямбды — []
85 Объявляет — FNodeClassMetadata Info;
86 Записывает в Info.ClassName значение GetClassName()
87 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
88 Записывает в Info.MinorVersion значение 1
89 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("TransportWavePlayerControllerNode_DisplayName", "Music Transport Wave Player Controller")
90 Записывает в Info.Description значение METASOUND_LOCTEXT("TransportWavePlayerControllerNode_Description", "An interface between a music transport and a wave player")
91 Записывает в Info.Author значение PluginAuthor
92 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
93 Записывает в Info.DefaultInterface значение GetVertexInterface()
94 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Generators }
95 Возвращает Info
```

<a id="sym-659063"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 103 · function

```
void HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 103–108

```
105 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::Transport), TransportInPin)
106 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), MidiClockInPin)
107 Записывает в bHasClockInput значение InVertexData.IsVertexBound(METASOUND_GET_PARAM_NAME(Inputs::MidiClock))
```

<a id="sym-659064"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 110 · function

```
void HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 110–117

```
112 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportPlay), PlayOutPin)
113 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::TransportStop), StopOutPin)
114 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::StartTime), StartTimeOutPin)
116 Записывает в bNeedsTransportInit значение true
```

<a id="sym-659065"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 119 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 119–129

```
121 Объявляет — using namespace CommonPinNames;
123 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
124 Объявляет — FMusicTransportEventStreamReadRef InTransport = InputData.GetOrCreateDefaultDataReadReference<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME(Inputs::Transport), InParams.OperatorSettings);
125 Объявляет — FMidiClockReadRef InMidiClock = InputData.GetOrCreateDefaultDataReadReference<FMidiClock>(METASOUND_GET_PARAM_NAME(Inputs::MidiClock), InParams.OperatorSettings);
126 Объявляет — bool bHasClockInput = InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(Inputs::MidiClock));
128 Возвращает MakeUnique<FTransportWavePlayerControllerOperator>(InParams.OperatorSettings, InTransport, InMidiClock, bHasClockInput)
```

<a id="sym-659066"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 131 · function

```
void HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::Execute()
```

AST · строки 131–220

```
134 Вызывает PlayOutPin->AdvanceBlock()
135 Вызывает StopOutPin->AdvanceBlock()
137 Вызывает InitTransportIfNeeded()
139 Объявляет — TransportSpanProcessor TransportHandler = [this](int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState) { switch (CurrentState) { case EMusicPlayerTransportState::Invalid: case EMusicPlayerTransportState::Preparing: return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Prepared: return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Starting: if (!ReceivedSeekWhileStopped()) { // Play from the beginning if we haven't received a seek call while we were stopped...
						*StartTimeOutPin = FTime();
					}
					PlayOutPin->TriggerFrame(StartFrameIndex);
					bPlaying = true;
					return EMusicPlayerTransportState::Playing;

				case EMusicPlayerTransportState::Playing:
					return EMusicPlayerTransportState::Playing;

				case EMusicPlayerTransportState::Seeking:
				{
					float NextSeekMs = bHasClockInput ? MidiClockInPin->GetCurrentSongPosMs() :
						TransportInPin->GetNextSeekDestination().Type == ESeekPointType::Millisecond ? TransportInPin->GetNextSeekDestination().Ms :
						0.0f;
					float NextSeekSeconds = NextSeekMs * 0.001f;
					if (ReceivedSeekWhileStopped())
					{
						// Assumes the MidiClock is stopped for the remainder of the block.
						*StartTimeOutPin = FTime(NextSeekSeconds);
					}
					else
					{
						StopOutPin->TriggerFrame(StartFrameIndex);
						int32 PlayFrameIndex = FMath::Min(StartFrameIndex + 1, EndFrameIndex);

						// Assumes the MidiClock is playing for the remainder of the block.
						*StartTimeOutPin = FTime(NextSeekSeconds - (BlockSizeFrames - PlayFrameIndex) / SampleRate);
						PlayOutPin->TriggerFrame(PlayFrameIndex);
					}
					// Here we will return that we want to be in the same state we were in before this request to 
					// seek since we can seek "instantaneously"...
					return GetTransportState();
				}
				case EMusicPlayerTransportState::Continuing:
					// Assumes the StartTimeOutPin won't change for the remainder of the block. PlayOutPin->TriggerFrame(StartFrameIndex); bPlaying = true; return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Pausing: bPlaying = false; StopOutPin->TriggerFrame(StartFrameIndex); // Assumes the MidiClock is paused for the remainder of the block. *StartTimeOutPin = FTime(MidiClockInPin->GetCurrentSongPosMs() * 0.001f); return EMusicPlayerTransportState::Paused; case EMusicPlayerTransportState::Paused: return EMusicPlayerTransportState::Paused; case EMusicPlayerTransportState::Stopping: case EMusicPlayerTransportState::Killing: if (bPlaying) { bPlaying = false; StopOutPin->TriggerFrame(StartFrameIndex); } *StartTimeOutPin = FTime(); return EMusicPlayerTransportState::Prepared; default: checkNoEntry(); return EMusicPlayerTransportState::Invalid; } };
219 Вызывает ExecuteTransportSpans(TransportInPin, BlockSizeFrames, TransportHandler)
```

<a id="sym-659067"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::Execute::__anonc34da0420202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 140 · function

```
HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::Execute::__anonc34da0420202(int32 StartFrameIndex, int32 EndFrameIndex, EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 140–218

```
139 Захват лямбды — [this]
141 Выбор ветви — switch (CurrentState)
143   Ветка EMusicPlayerTransportState::Invalid
144   Ветка EMusicPlayerTransportState::Preparing
145     Возвращает EMusicPlayerTransportState::Prepared
147   Ветка EMusicPlayerTransportState::Prepared
148     Возвращает EMusicPlayerTransportState::Prepared
150   Ветка EMusicPlayerTransportState::Starting
151     Если (!ReceivedSeekWhileStopped())
154       Записывает в *StartTimeOutPin значение FTime()
156     Вызывает PlayOutPin->TriggerFrame(StartFrameIndex)
157     Записывает в bPlaying значение true
158     Возвращает EMusicPlayerTransportState::Playing
160   Ветка EMusicPlayerTransportState::Playing
161     Возвращает EMusicPlayerTransportState::Playing
163   Ветка EMusicPlayerTransportState::Seeking
165     Объявляет — float NextSeekMs = bHasClockInput ? MidiClockInPin->GetCurrentSongPosMs() : TransportInPin->GetNextSeekDestination().Type == ESeekPointType::Millisecond ? TransportInPin->GetNextSeekDestination().Ms : 0.0f;
168     Объявляет — float NextSeekSeconds = NextSeekMs * 0.001f;
169     Если (ReceivedSeekWhileStopped())
172       Записывает в *StartTimeOutPin значение FTime(NextSeekSeconds)
174     Иначе
176       Вызывает StopOutPin->TriggerFrame(StartFrameIndex)
177       Объявляет — int32 PlayFrameIndex = FMath::Min(StartFrameIndex + 1, EndFrameIndex);
180       Записывает в *StartTimeOutPin значение FTime(NextSeekSeconds - (BlockSizeFrames - PlayFrameIndex) / SampleRate)
181       Вызывает PlayOutPin->TriggerFrame(PlayFrameIndex)
185     Возвращает GetTransportState()
187   Ветка EMusicPlayerTransportState::Continuing
189     Вызывает PlayOutPin->TriggerFrame(StartFrameIndex)
190     Записывает в bPlaying значение true
191     Возвращает EMusicPlayerTransportState::Playing
193   Ветка EMusicPlayerTransportState::Pausing
194     Записывает в bPlaying значение false
195     Вызывает StopOutPin->TriggerFrame(StartFrameIndex)
198     Записывает в *StartTimeOutPin значение FTime(MidiClockInPin->GetCurrentSongPosMs() * 0.001f)
199     Возвращает EMusicPlayerTransportState::Paused
201   Ветка EMusicPlayerTransportState::Paused
202     Возвращает EMusicPlayerTransportState::Paused
204   Ветка EMusicPlayerTransportState::Stopping
205   Ветка EMusicPlayerTransportState::Killing
206     Если (bPlaying)
208       Записывает в bPlaying значение false
209       Вызывает StopOutPin->TriggerFrame(StartFrameIndex)
211     Записывает в *StartTimeOutPin значение FTime()
212     Возвращает EMusicPlayerTransportState::Prepared
214   Ветка default
215     Вызывает checkNoEntry()
216     Возвращает EMusicPlayerTransportState::Invalid
```

<a id="sym-659068"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 222 · function

```
void HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 222–234

```
224 Вызывает PlayOutPin->Reset()
225 Вызывает StopOutPin->Reset()
226 Записывает в *StartTimeOutPin значение FTime()
228 Записывает в BlockSizeFrames значение InParams.OperatorSettings.GetNumFramesPerBlock()
229 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
231 Записывает в bPlaying значение false
233 Записывает в bNeedsTransportInit значение true
```

<a id="sym-659069"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::InitTransportIfNeeded

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 254 · function

```
void HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::InitTransportIfNeeded()
```

AST · строки 254–298

```
256 Если (bNeedsTransportInit)
259   Объявляет — FTransportInitFn InitFn = [this](EMusicPlayerTransportState CurrentState) { switch (CurrentState) { case EMusicPlayerTransportState::Invalid: case EMusicPlayerTransportState::Preparing: case EMusicPlayerTransportState::Prepared: case EMusicPlayerTransportState::Stopping: case EMusicPlayerTransportState::Killing: StopOutPin->TriggerFrame(0); return EMusicPlayerTransportState::Prepared; case EMusicPlayerTransportState::Starting: case EMusicPlayerTransportState::Playing: case EMusicPlayerTransportState::Continuing: // Catch up with our MidiClock *StartTimeOutPin = FTime(MidiClockInPin->GetCurrentSongPosMs() * 0.001f); PlayOutPin->TriggerFrame(0); bPlaying = true; return EMusicPlayerTransportState::Playing; case EMusicPlayerTransportState::Seeking: // seeking is omitted from init, shouldn't happen checkNoEntry(); return EMusicPlayerTransportState::Invalid; case EMusicPlayerTransportState::Pausing: case EMusicPlayerTransportState::Paused: StopOutPin->TriggerFrame(0); return EMusicPlayerTransportState::Paused; default: checkNoEntry(); return EMusicPlayerTransportState::Invalid; } };
294   Вызывает Init(*TransportInPin, MoveTemp(InitFn))
296   Записывает в bNeedsTransportInit значение false
```

<a id="sym-659070"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::InitTransportIfNeeded::__anonc34da0420302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 260 · function

```
HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::FTransportWavePlayerControllerOperator::InitTransportIfNeeded::__anonc34da0420302(EMusicPlayerTransportState CurrentState)
```

Лямбда AST · строки 260–293

```
259 Захват лямбды — [this]
261 Выбор ветви — switch (CurrentState)
263   Ветка EMusicPlayerTransportState::Invalid
264   Ветка EMusicPlayerTransportState::Preparing
265   Ветка EMusicPlayerTransportState::Prepared
266   Ветка EMusicPlayerTransportState::Stopping
267   Ветка EMusicPlayerTransportState::Killing
268     Вызывает StopOutPin->TriggerFrame(0)
269     Возвращает EMusicPlayerTransportState::Prepared
271   Ветка EMusicPlayerTransportState::Starting
272   Ветка EMusicPlayerTransportState::Playing
273   Ветка EMusicPlayerTransportState::Continuing
275     Записывает в *StartTimeOutPin значение FTime(MidiClockInPin->GetCurrentSongPosMs() * 0.001f)
276     Вызывает PlayOutPin->TriggerFrame(0)
277     Записывает в bPlaying значение true
278     Возвращает EMusicPlayerTransportState::Playing
280   Ветка EMusicPlayerTransportState::Seeking
281     Вызывает checkNoEntry()
282     Возвращает EMusicPlayerTransportState::Invalid
284   Ветка EMusicPlayerTransportState::Pausing
285   Ветка EMusicPlayerTransportState::Paused
286     Вызывает StopOutPin->TriggerFrame(0)
287     Возвращает EMusicPlayerTransportState::Paused
289   Ветка default
290     Вызывает checkNoEntry()
291     Возвращает EMusicPlayerTransportState::Invalid
```

<a id="sym-659071"></a>

## HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TransportWavePlayerControllerNode.cpp, строка 302 · prototype

```
HarmonixMetasound::Nodes::TransportWavePlayerControllerNode::METASOUND_REGISTER_NODE(FTransportWavePlayerControllerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-659072"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 23 · function

```
const FNodeClassName & HarmonixMetasound::Nodes::TriggerToTransportNode::GetClassName()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static const FNodeClassName ClassName { HarmonixNodeNamespace, TEXT("TriggerToTransport"), TEXT("") };
26 Возвращает ClassName
```

<a id="sym-659073"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::GetCurrentMajorVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 29 · function

```
int32 HarmonixMetasound::Nodes::TriggerToTransportNode::GetCurrentMajorVersion()
```

AST · строки 29–32

```
31 Возвращает 0
```

<a id="sym-659074"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::GetNodeInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 37 · prototype

```
const FNodeClassMetadata & HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::GetNodeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-659075"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 38 · prototype

```
const FVertexInterface & HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::GetVertexInterface()
```

[Разбор связанной реализации](symbols-0660.md#sym-659093)

<a id="sym-659076"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 39 · prototype

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0660.md#sym-659094)

<a id="sym-659077"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::FTriggerToTransportOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 41 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::FTriggerToTransportOperator(const FBuildOperatorParams & InParams,const FTriggerReadRef & InTriggerPrepare,const FTriggerReadRef & InTriggerPlay,const FTriggerReadRef & InTriggerPause,const FTriggerReadRef & InTriggerContinue,const FTriggerReadRef & InTriggerStop,const FTriggerReadRef & InTriggerKill,const FTriggerReadRef & InTriggerSeek,const FMusicSeekTargetReadRef & InSeekDestination)
```

[Разбор связанной реализации](symbols-0660.md#sym-659095)

<a id="sym-659078"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 51 · prototype

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0660.md#sym-659096)

<a id="sym-659079"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 52 · prototype

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0660.md#sym-659097)

<a id="sym-659080"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 54 · prototype

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Reset(const FResetParams & ResetParams)
```

[Разбор связанной реализации](symbols-0660.md#sym-659098)

<a id="sym-659081"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 56 · prototype

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Execute()
```

[Разбор связанной реализации](symbols-0660.md#sym-659099)

<a id="sym-659082"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::METASOUND_REGISTER_NODE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 74 · function

```
HarmonixMetasound::Nodes::TriggerToTransportNode::METASOUND_REGISTER_NODE(FTriggerToTransportNode) const
```

Границы Ctags · строки 74–96

```
78 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = GetClassName(); Info.MajorVersion = GetCurrentMajorVersion(); Info.MinorVersion = 2; Info.DisplayName = METASOUND_LOCTEXT("TriggerToTransportNode_DisplayName", "Trigger To Music Transport"); Info.Description = METASOUND_LOCTEXT("TriggerToTransportNode_Description", "Combines input triggers into meaningful music transport requests."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { MetasoundNodeCategories::Harmonix, NodeCategories::Music }; return Info; };
93 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
95 Возвращает Info
```

<a id="sym-659083"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::METASOUND_REGISTER_NODE::__anonb42e65f50102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 79 · function

```
FNodeClassMetadata HarmonixMetasound::Nodes::TriggerToTransportNode::METASOUND_REGISTER_NODE::__anonb42e65f50102()
```

Лямбда AST · строки 79–91

```
78 Захват лямбды — []
80 Объявляет — FNodeClassMetadata Info;
81 Записывает в Info.ClassName значение GetClassName()
82 Записывает в Info.MajorVersion значение GetCurrentMajorVersion()
83 Записывает в Info.MinorVersion значение 2
84 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("TriggerToTransportNode_DisplayName", "Trigger To Music Transport")
85 Записывает в Info.Description значение METASOUND_LOCTEXT("TriggerToTransportNode_Description", "Combines input triggers into meaningful music transport requests.")
86 Записывает в Info.Author значение PluginAuthor
87 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
88 Записывает в Info.DefaultInterface значение GetVertexInterface()
89 Записывает в Info.CategoryHierarchy значение { MetasoundNodeCategories::Harmonix, NodeCategories::Music }
90 Возвращает Info
```

<a id="sym-659084"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 100 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TransportPrepare,CommonPinNames::Inputs::TransportPrepare)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659085"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 101 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TransportPlay,CommonPinNames::Inputs::TransportPlay)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659086"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 102 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TransportPause,CommonPinNames::Inputs::TransportPause)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659087"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 103 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TransportContinue,CommonPinNames::Inputs::TransportContinue)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659088"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 104 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TransportStop,CommonPinNames::Inputs::TransportStop)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659089"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 105 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TransportKill,CommonPinNames::Inputs::TransportKill)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659090"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 106 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(TriggerSeek,CommonPinNames::Inputs::TriggerSeek)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659091"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 107 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Inputs::DEFINE_METASOUND_PARAM_ALIAS(SeekDestination,CommonPinNames::Inputs::SeekDestination)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659092"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 112 · prototype

```
HarmonixMetasound::Nodes::TriggerToTransportNode::Outputs::DEFINE_METASOUND_PARAM_ALIAS(Transport,CommonPinNames::Outputs::Transport)
```

[Одноимённые определения макроса](macros.md#macro-426)

<a id="sym-659093"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::GetVertexInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 115 · function

```
const FVertexInterface & HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::GetVertexInterface()
```

Границы Ctags · строки 115–134

```
117 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TransportPrepare)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TransportPlay)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TransportPause)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TransportContinue)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TransportStop)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TransportKill)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::TriggerSeek)), TInputDataVertex<FMusicSeekTarget>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::SeekDestination)) ), FOutputVertexInterface( TOutputDataVertex<FMusicTransportEventStream>(METASOUND_GET_PARAM_NAME_AND_METADATA(Outputs::Transport)) ) );
133 Возвращает Interface
```

<a id="sym-659094"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::CreateOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 136 · function

```
TUniquePtr<IOperator> HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 136–156

```
138 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
139 Объявляет — FTriggerReadRef InTriggerPrepare = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TransportPrepare), InParams.OperatorSettings);
140 Объявляет — FTriggerReadRef InTriggerPlay = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TransportPlay), InParams.OperatorSettings);
141 Объявляет — FTriggerReadRef InTriggerPause = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TransportPause), InParams.OperatorSettings);
142 Объявляет — FTriggerReadRef InTriggerContinue = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TransportContinue), InParams.OperatorSettings);
143 Объявляет — FTriggerReadRef InTriggerStop = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TransportStop), InParams.OperatorSettings);
144 Объявляет — FTriggerReadRef InTriggerKill = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TransportKill), InParams.OperatorSettings);
145 Объявляет — FTriggerReadRef InTriggerSeek = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(Inputs::TriggerSeek), InParams.OperatorSettings);
146 Объявляет — FMusicSeekTargetReadRef InSeekDestination = InputData.GetOrCreateDefaultDataReadReference<FMusicSeekTarget>(METASOUND_GET_PARAM_NAME(Inputs::SeekDestination), InParams.OperatorSettings);
147 Возвращает MakeUnique<FTriggerToTransportOperator>(InParams, InTriggerPrepare, InTriggerPlay, InTriggerPause, InTriggerContinue, InTriggerStop, InTriggerKill, InTriggerSeek, InSeekDestination)
```

<a id="sym-659095"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::FTriggerToTransportOperator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 158 · function

```
HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::FTriggerToTransportOperator(const FBuildOperatorParams & InParams,const FTriggerReadRef & InTriggerPrepare,const FTriggerReadRef & InTriggerPlay,const FTriggerReadRef & InTriggerPause,const FTriggerReadRef & InTriggerContinue,const FTriggerReadRef & InTriggerStop,const FTriggerReadRef & InTriggerKill,const FTriggerReadRef & InTriggerSeek,const FMusicSeekTargetReadRef & InSeekDestination)
```

AST · строки 158–178

```
167 Инициализирует — : PrepareInPin(InTriggerPrepare) , PlayInPin(InTriggerPlay) , PauseInPin(InTriggerPause) , ContinueInPin(InTriggerContinue) , StopInPin(InTriggerStop) , KillInPin(InTriggerKill) , TriggerSeekInPin(InTriggerSeek) , SeekDestinationInPin(InSeekDestination) , TransportOutPin(FMusicTransportEventStreamWriteRef::CreateNew(InParams.OperatorSettings))
177 Вызывает Reset(InParams)
```

<a id="sym-659096"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindInputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 180 · function

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 180–190

```
182 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TransportPrepare), PrepareInPin)
183 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TransportPlay), PlayInPin)
184 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TransportPause), PauseInPin)
185 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TransportContinue), ContinueInPin)
186 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TransportStop), StopInPin)
187 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TransportKill), KillInPin)
188 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::TriggerSeek), TriggerSeekInPin)
189 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::SeekDestination), SeekDestinationInPin)
```

<a id="sym-659097"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 192 · function

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 192–195

```
194 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Outputs::Transport), TransportOutPin)
```

<a id="sym-659098"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 197 · function

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Reset(const FResetParams & ResetParams)
```

Передаёт управление TransportOutPin->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает TransportOutPin->Reset()
```

<a id="sym-659099"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 202 · function

```
void HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Execute()
```

AST · строки 202–241

```
204 Вызывает TransportOutPin->Reset()
207 Если (!PrepareInPin->IsTriggeredInBlock() && !PlayInPin->IsTriggeredInBlock() && !PauseInPin->IsTriggeredInBlock() && !ContinueInPin->IsTriggeredInBlock() && !StopInPin->IsTriggeredInBlock() && !KillInPin->IsTriggeredInBlock() && !TriggerSeekInPin->IsTriggeredInBlock())
215   Завершает вызов без значения
218 Объявляет — auto AddEvents = [this](FTriggerReadRef& Pin, EMusicPlayerTransportRequest Request) { for (int32 SampleFrame : Pin->GetTriggeredFrames()) { TransportOutPin->AddTransportRequest(Request, SampleFrame); } };
230 Перебор — for (int32 SampleFrame : TriggerSeekInPin->GetTriggeredFrames())
232   Вызывает TransportOutPin->AddSeekRequest(SampleFrame, *SeekDestinationInPin)
234 Вызывает AddEvents(PrepareInPin, EMusicPlayerTransportRequest::Prepare)
235 Вызывает AddEvents(PlayInPin, EMusicPlayerTransportRequest::Play)
236 Вызывает AddEvents(PauseInPin, EMusicPlayerTransportRequest::Pause)
237 Вызывает AddEvents(ContinueInPin, EMusicPlayerTransportRequest::Continue)
238 Вызывает AddEvents(StopInPin, EMusicPlayerTransportRequest::Stop)
239 Вызывает AddEvents(KillInPin, EMusicPlayerTransportRequest::Kill)
```

<a id="sym-659100"></a>

## HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Execute::__anonb42e65f50202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Nodes/TriggerToTransportNode.cpp, строка 219 · function

```
HarmonixMetasound::Nodes::TriggerToTransportNode::FTriggerToTransportOperator::Execute::__anonb42e65f50202(FTriggerReadRef& Pin, EMusicPlayerTransportRequest Request)
```

Лямбда AST · строки 219–224

```
218 Захват лямбды — [this]
220 Перебор — for (int32 SampleFrame : Pin->GetTriggeredFrames())
222   Вызывает TransportOutPin->AddTransportRequest(Request, SampleFrame)
```

<a id="sym-659101"></a>

## UMidiClockUpdateSubsystem::Initialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 26 · function

```
void UMidiClockUpdateSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 26–29

```
28 Записывает в EngineSamplingInputDelegate значение FCoreDelegates::OnSamplingInput.AddUObject(this, &UMidiClockUpdateSubsystem::CoreDelegatesSamplingInput)
```

<a id="sym-659102"></a>

## UMidiClockUpdateSubsystem::Deinitialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 31 · function

```
void UMidiClockUpdateSubsystem::Deinitialize()
```

Передаёт управление FCoreDelegates::OnSamplingInput.Remove с аргументами EngineSamplingInputDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FCoreDelegates::OnSamplingInput.Remove(EngineSamplingInputDelegate)
```

<a id="sym-659103"></a>

## UMidiClockUpdateSubsystem::TrackMusicClockComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 36 · function

```
void UMidiClockUpdateSubsystem::TrackMusicClockComponent(UMusicClockComponent * Clock)
```

AST · строки 36–45

```
38 Вызывает check(GEngine)
40 Объявляет — UMidiClockUpdateSubsystem* UpdateSubsystem = GEngine->GetEngineSubsystem<UMidiClockUpdateSubsystem>();
42 Вызывает check(UpdateSubsystem)
44 Вызывает UpdateSubsystem->TrackMusicClockComponentImpl(Clock)
```

<a id="sym-659104"></a>

## UMidiClockUpdateSubsystem::StopTrackingMusicClockComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 47 · function

```
void UMidiClockUpdateSubsystem::StopTrackingMusicClockComponent(UMusicClockComponent * Clock)
```

AST · строки 47–56

```
49 Если (GEngine)
51   Если (UMidiClockUpdateSubsystem* UpdateSubsystem = GEngine->GetEngineSubsystem<UMidiClockUpdateSubsystem>())
53     Вызывает UpdateSubsystem->StopTrackingMusicClockComponentImpl(Clock)
```

<a id="sym-659105"></a>

## UMidiClockUpdateSubsystem::TrackMusicSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 58 · function

```
void UMidiClockUpdateSubsystem::TrackMusicSource(UObject * Source)
```

AST · строки 58–64

```
60 Вызывает check(GEngine)
61 Объявляет — UMidiClockUpdateSubsystem* UpdateSubsystem = GEngine->GetEngineSubsystem<UMidiClockUpdateSubsystem>();
62 Вызывает check(UpdateSubsystem)
63 Вызывает UpdateSubsystem->TrackMusicSourceImpl(Source)
```

<a id="sym-659106"></a>

## UMidiClockUpdateSubsystem::StopTrackingMusicSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 66 · function

```
void UMidiClockUpdateSubsystem::StopTrackingMusicSource(UObject * Source)
```

AST · строки 66–75

```
68 Если (GEngine)
70   Если (UMidiClockUpdateSubsystem* UpdateSubsystem = GEngine->GetEngineSubsystem<UMidiClockUpdateSubsystem>())
72     Вызывает UpdateSubsystem->StopTrackingMusicSourceImpl(Source)
```

<a id="sym-659107"></a>

## UMidiClockUpdateSubsystem::TrackMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 77 · function

```
void UMidiClockUpdateSubsystem::TrackMusicClock(UMusicClock * Clock)
```

AST · строки 77–83

```
79 Вызывает check(GEngine)
80 Объявляет — UMidiClockUpdateSubsystem* UpdateSubsystem = GEngine->GetEngineSubsystem<UMidiClockUpdateSubsystem>();
81 Вызывает check(UpdateSubsystem)
82 Вызывает UpdateSubsystem->TrackMusicClockImpl(Clock)
```

<a id="sym-659108"></a>

## UMidiClockUpdateSubsystem::StopTrackingMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 85 · function

```
void UMidiClockUpdateSubsystem::StopTrackingMusicClock(UMusicClock * Clock)
```

AST · строки 85–94

```
87 Если (GEngine)
89   Если (UMidiClockUpdateSubsystem* UpdateSubsystem = GEngine->GetEngineSubsystem<UMidiClockUpdateSubsystem>())
91     Вызывает UpdateSubsystem->StopTrackingMusicClockImpl(Clock)
```

<a id="sym-659109"></a>

## UMidiClockUpdateSubsystem::GetUpdateTimeSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 96 · function

```
double UMidiClockUpdateSubsystem::GetUpdateTimeSeconds()
```

AST · строки 96–99

```
98 Возвращает UpdateTimeSeconds
```

<a id="sym-659110"></a>

## UMidiClockUpdateSubsystem::MakeMidiSongPosAnalyzerAddressHash

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 101 · function

```
uint32 UMidiClockUpdateSubsystem::MakeMidiSongPosAnalyzerAddressHash(const Metasound::Frontend::FAnalyzerAddress & ForAddress)
```

AST · строки 101–110

```
103 Объявляет — uint32 AddressHash = GetTypeHashHelper(ForAddress.AnalyzerMemberName);
104 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(ForAddress.AnalyzerName))
105 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(ForAddress.DataType))
106 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(ForAddress.InstanceID))
107 Записывает в AddressHash значение HashCombineFast(AddressHash, ForAddress.NodeID.A)
108 Записывает в AddressHash значение HashCombineFast(AddressHash, GetTypeHashHelper(ForAddress.OutputName))
109 Возвращает AddressHash
```

<a id="sym-659111"></a>

## UMidiClockUpdateSubsystem::GetOrCreateClockHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 112 · function

```
UMidiClockUpdateSubsystem::FClockHistoryPtr UMidiClockUpdateSubsystem::GetOrCreateClockHistory(const Metasound::Frontend::FAnalyzerAddress & ForAddress)
```

AST · строки 112–140

```
114 Объявляет — FScopeLock Lock(&ClockHistoryMapLocker);
116 Объявляет — uint32 AddressHash = MakeMidiSongPosAnalyzerAddressHash(ForAddress);
118 Если (ClockHistories.Contains(AddressHash))
120   Если (FClockHistoryPtr HistoryPtr = ClockHistories[AddressHash].Pin())
122     Возвращает HistoryPtr
124   Объявляет — FClockHistoryPtr NewHistory = MakeShared<HarmonixMetasound::Analysis::FMidiClockSongPositionHistory>(MidiClockUpdateSubsystem::kClockHistorySize);
125   Записывает в ClockHistories[AddressHash] значение NewHistory
126   Возвращает NewHistory
129 Цикл — for (auto It = ClockHistories.CreateIterator(); It; ++It)
131   Если (!It.Value().IsValid())
133     Вызывает It.RemoveCurrent()
137 Объявляет — FClockHistoryPtr NewHistory = MakeShared<HarmonixMetasound::Analysis::FMidiClockSongPositionHistory>(MidiClockUpdateSubsystem::kClockHistorySize);
138 Вызывает ClockHistories.Add(AddressHash, NewHistory)
139 Возвращает NewHistory
```

<a id="sym-659112"></a>

## UMidiClockUpdateSubsystem::TrackMusicClockComponentImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 142 · function

```
void UMidiClockUpdateSubsystem::TrackMusicClockComponentImpl(UMusicClockComponent * Clock)
```

AST · строки 142–147

```
144 Вызывает TrackedMusicClockComponents.AddUnique(Clock)
146 Вызывает OnTrackMusicClockComponentDelegate.Broadcast(Clock)
```

<a id="sym-659113"></a>

## UMidiClockUpdateSubsystem::StopTrackingMusicClockComponentImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 149 · function

```
void UMidiClockUpdateSubsystem::StopTrackingMusicClockComponentImpl(UMusicClockComponent * Clock)
```

AST · строки 149–154

```
151 Вызывает OnStopTrackingMusicClockComponentDelegate.Broadcast(Clock)
153 Вызывает TrackedMusicClockComponents.Remove(Clock)
```

<a id="sym-659114"></a>

## UMidiClockUpdateSubsystem::TrackMusicSourceImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 156 · function

```
void UMidiClockUpdateSubsystem::TrackMusicSourceImpl(UObject * Source)
```

AST · строки 156–160

```
158 Вызывает check(Source && Source->GetClass()->ImplementsInterface(UMusicSource::StaticClass()))
159 Вызывает TrackedMusicSources.AddUnique(Source)
```

<a id="sym-659115"></a>

## UMidiClockUpdateSubsystem::StopTrackingMusicSourceImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 162 · function

```
void UMidiClockUpdateSubsystem::StopTrackingMusicSourceImpl(UObject * Source)
```

Передаёт управление TrackedMusicSources.Remove с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает TrackedMusicSources.Remove(Source)
```

<a id="sym-659116"></a>

## UMidiClockUpdateSubsystem::TrackMusicClockImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 167 · function

```
void UMidiClockUpdateSubsystem::TrackMusicClockImpl(UMusicClock * Clock)
```

Передаёт управление TrackedMusicClocks.AddUnique с аргументами Clock. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает TrackedMusicClocks.AddUnique(Clock)
```

<a id="sym-659117"></a>

## UMidiClockUpdateSubsystem::StopTrackingMusicClockImpl

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 172 · function

```
void UMidiClockUpdateSubsystem::StopTrackingMusicClockImpl(UMusicClock * Clock)
```

Передаёт управление TrackedMusicClocks.Remove с аргументами Clock. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает TrackedMusicClocks.Remove(Clock)
```

<a id="sym-659118"></a>

## UMidiClockUpdateSubsystem::UpdateMusicSources

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 177 · function

```
void UMidiClockUpdateSubsystem::UpdateMusicSources()
```

AST · строки 177–196

```
179 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateMusicSources)
181 Цикл — for (auto It = TrackedMusicSources.CreateIterator(); It; ++It)
183   Если (UObject* SourceObj = It->Get())
185     Объявляет — IMusicSource* Source = Cast<IMusicSource>(SourceObj);
186     Если (Source)
188       Вызывает Source->Update()
191   Иначе
193     Вызывает It.RemoveCurrentSwap()
```

<a id="sym-659119"></a>

## UMidiClockUpdateSubsystem::UpdateMusicClocks

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 198 · function

```
void UMidiClockUpdateSubsystem::UpdateMusicClocks()
```

AST · строки 198–213

```
200 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateMusicClocks)
202 Цикл — for (auto It = TrackedMusicClocks.CreateIterator(); It; ++It)
204   Если (UMusicClock* Clock = It->Get())
206     Вызывает Clock->UpdateForGameFrame()
208   Иначе
210     Вызывает It.RemoveCurrentSwap()
```

<a id="sym-659120"></a>

## UMidiClockUpdateSubsystem::CoreDelegatesSamplingInput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 215 · function

```
void UMidiClockUpdateSubsystem::CoreDelegatesSamplingInput()
```

AST · строки 215–224

```
221 Вызывает UpdateMusicSources()
222 Вызывает UpdateMusicClocks()
223 Вызывает UpdateUMusicClockComponents()
```

<a id="sym-659121"></a>

## UMidiClockUpdateSubsystem::UpdateUMusicClockComponents

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 226 · function

```
void UMidiClockUpdateSubsystem::UpdateUMusicClockComponents()
```

AST · строки 226–253

```
228 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateUMusicClockComponents)
230 Записывает в UpdateTimeSeconds значение FPlatformTime::Seconds()
231 Операция — using IteratorType = TArray<TWeakObjectPtr<UMusicClockComponent>>::TIterator;
232 Цикл — for (IteratorType ClockIterator = TrackedMusicClockComponents.CreateIterator(); ClockIterator; ++ClockIterator)
234   Если (UMusicClockComponent* MusicClockPtr = ClockIterator->Get())
236     Вызывает MusicClockPtr->UpdateClock()
238   Иначе
240     Вызывает ClockIterator.RemoveCurrentSwap()
244 Вызывает OnMusicClockComponentsUpdatedDelegate.Broadcast(TrackedMusicClockComponents)
246 Цикл — for (auto It = ClockHistories.CreateIterator(); It; ++It)
248   Если (!It.Value().IsValid())
250     Вызывает It.RemoveCurrent()
```

<a id="sym-659122"></a>

## UMidiClockUpdateSubsystem::TickForTesting

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Subsystems/MidiClockUpdateSubsystem.cpp, строка 257 · function

```
void UMidiClockUpdateSubsystem::TickForTesting()
```

AST · строки 257–262

```
259 Вызывает UpdateMusicSources()
260 Вызывает UpdateMusicClocks()
261 Вызывает UpdateUMusicClockComponents()
```

<a id="sym-659123"></a>

## MusicTempometerUtilities::UpdateMaterialParameterCollectionFromClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Utils/MusicTempometerUtilities.cpp, строка 11 · function

```
void MusicTempometerUtilities::UpdateMaterialParameterCollectionFromClock(const UObject * InWorldContextObject,TWeakObjectPtr<UMaterialParameterCollectionInstance> & InOutMaterialParameterCollectionInstance,const TObjectPtr<UMaterialParameterCollection> & InMaterialParameterCollection,const FMusicTempometerMPCParameters & InMCPParameters,const UMusicClockComponent * InClockComponent)
```

AST · строки 11–18

```
13 Если (InClockComponent)
15   Объявляет — const FMidiSongPos MidiSongPos = InClockComponent->GetCurrentVideoRenderSongPos();
16   Вызывает UpdateMaterialParameterCollectionFromSongPos(InWorldContextObject, MidiSongPos, MidiSongPos, InMaterialParameterCollection, InMCPParameters, InOutMaterialParameterCollectionInstance)
```

<a id="sym-659124"></a>

## MusicTempometerUtilities::UpdateMaterialParameterCollectionFromSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Utils/MusicTempometerUtilities.cpp, строка 20 · function

```
void MusicTempometerUtilities::UpdateMaterialParameterCollectionFromSongPos(const UObject * InWorldContextObject,TWeakObjectPtr<UMaterialParameterCollectionInstance> & InOutMaterialParameterCollectionInstance,const TObjectPtr<UMaterialParameterCollection> & InMaterialParameterCollection,const FMusicTempometerMPCParameters & InMCPParameters,const FMidiSongPos & InMidiSongPos)
```

Передаёт управление UpdateMaterialParameterCollectionFromSongPos с аргументами InWorldContextObject, InMidiSongPos, InMidiSongPos, InMaterialParameterCollection, InMCPParameters, InOutMaterialParameterCollectionInstance. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает UpdateMaterialParameterCollectionFromSongPos(InWorldContextObject, InMidiSongPos, InMidiSongPos, InMaterialParameterCollection, InMCPParameters, InOutMaterialParameterCollectionInstance)
```

<a id="sym-659125"></a>

## MusicTempometerUtilities::UpdateMaterialParameterCollectionFromClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Utils/MusicTempometerUtilities.cpp, строка 25 · function

```
FMidiSongPos MusicTempometerUtilities::UpdateMaterialParameterCollectionFromClock(const UMusicClockComponent * InClockComponent,const FMidiSongPos & InPreviousFrameMidiSongPos,const UMaterialParameterCollection * InMaterialParameterCollection,const FMusicTempometerMPCParameters & InMPCParameters,TWeakObjectPtr<UMaterialParameterCollectionInstance> & InOutMaterialParameterCollectionInstance)
```

AST · строки 25–34

```
27 Объявляет — FMidiSongPos MidiSongPos;
28 Если (InClockComponent)
30   Записывает в MidiSongPos значение InClockComponent->GetCurrentVideoRenderSongPos()
31   Вызывает UpdateMaterialParameterCollectionFromSongPos(InClockComponent, MidiSongPos, InPreviousFrameMidiSongPos, InMaterialParameterCollection, InMPCParameters, InOutMaterialParameterCollectionInstance)
33 Возвращает MidiSongPos
```

<a id="sym-659126"></a>

## MusicTempometerUtilities::UpdateMaterialParameterCollectionFromSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Utils/MusicTempometerUtilities.cpp, строка 36 · function

```
void MusicTempometerUtilities::UpdateMaterialParameterCollectionFromSongPos(const UObject * InWorldContextObject,const FMidiSongPos & InCurrentFrameMidiSongPos,const FMidiSongPos & InPreviousFrameMidiSongPos,const UMaterialParameterCollection * InMaterialParameterCollection,const FMusicTempometerMPCParameters & InMPCParameters,TWeakObjectPtr<UMaterialParameterCollectionInstance> & InOutMaterialParameterCollectionInstance)
```

AST · строки 36–82

```
39 Объявляет — UMaterialParameterCollectionInstance* MaterialParameterCollectionInstance = InOutMaterialParameterCollectionInstance.Get();
40 Если (!MaterialParameterCollectionInstance)
42   Если (InMPCParameters.IsValid() && InWorldContextObject)
44     Если (UWorld* World = InWorldContextObject->GetWorld())
46       Записывает в MaterialParameterCollectionInstance значение World->GetParameterCollectionInstance(InMaterialParameterCollection)
47       Записывает в InOutMaterialParameterCollectionInstance значение MaterialParameterCollectionInstance
51   Если (!MaterialParameterCollectionInstance)
53     Завершает вызов без значения
58 Объявляет — TTuple<const FMidiSongPos*, const FMusicTempometerMPCParameterNames*> Frames[] = { { &InCurrentFrameMidiSongPos, &InMPCParameters.CurrentFrameParameterNames }, { &InPreviousFrameMidiSongPos, &InMPCParameters.PreviousFrameParameterNames } };
61 Перебор — for (auto& Frame : Frames)
63   Объявляет — const FMidiSongPos& MidiSongPos = *get<0>(Frame);
64   Объявляет — const FMusicTempometerMPCParameterNames& MPCParameterNames = *get<1>(Frame);
66   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.SecondsIncludingCountInParameterName, MidiSongPos.SecondsIncludingCountIn)
67   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.BarsIncludingCountInParameterName, MidiSongPos.BarsIncludingCountIn)
68   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.BeatsIncludingCountInParameterName, MidiSongPos.BeatsIncludingCountIn)
70   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.SecondsFromBarOneParameterName, MidiSongPos.SecondsFromBarOne)
71   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.TimestampBarParameterName, float(MidiSongPos.Timestamp.Bar))
72   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.TimestampBeatInBarParameterName, MidiSongPos.Timestamp.Beat)
74   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.BarProgressParameterName, FMath::Fractional(MidiSongPos.BarsIncludingCountIn))
75   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.BeatProgressParameterName, FMath::Fractional(MidiSongPos.BeatsIncludingCountIn))
77   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.TimeSignatureNumeratorParameterName, MidiSongPos.TimeSigNumerator)
78   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.TimeSignatureDenominatorParameterName, MidiSongPos.TimeSigDenominator)
79   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.TempoParameterName, MidiSongPos.Tempo)
80   Вызывает MaterialParameterCollectionInstance->SetScalarParameterValue(MPCParameterNames.TimestampValidParameterName, MidiSongPos.IsValid() ? 1.0f : 0.0f)
```

<a id="sym-659127"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasoundModule.cpp, строка 27 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogHarmonixMetasoundModule,Log,Log)
```

Границы Ctags с фрагментами · строки 27–76

```
31 Объявляет — using namespace Metasound;
33 Объявляет — METASOUND_REGISTER_ITEMS_IN_MODULE // Register passthrough analyzers for output watching UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<HarmonixMetasound::FMidiStream>(), HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetAnalyzerName(), HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FOutputs::GetValue().Name);
40 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<HarmonixMetasound::FMidiClock>(), HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetAnalyzerName(), HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FOutputs::GetValue().Name)
44 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<HarmonixMetasound::FMusicTransportEventStream>(), HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetAnalyzerName(), HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FOutputs::GetValue().Name)
48 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<FHarmonixFFTAnalyzerResults>(), HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetAnalyzerName(), HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FOutputs::GetValue().Name)
54 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer)
55 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer)
56 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer)
57 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer)
58 Операция — METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer) // The first redirect for the module TArray<FCoreRedirect> Redirects
62 Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Function, TEXT("MusicClockComponent.CreateMusicClockComponent"), TEXT("MusicClockComponent.CreateMetasoundDrivenMusicClock"))
63 Вызывает FCoreRedirects::AddRedirectList(Redirects, TEXT("HarmonixMetasoundModule"))
67 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddLambda([]() { if (UMusicEnvironmentSubsystem* MusicEnvironment = GEngine->GetEngineSubsystem<UMusicEnvironmentSubsystem>()) { MusicEnvironment->SetMetronomeClass(UHarmonixMusicEnvironmentMetronome::StaticClass()); } })
75 Вызывает HarmonixMetasound::RegisterHarmonixMetasoundMusicInterfaces()
```

<a id="sym-659128"></a>

## DEFINE_LOG_CATEGORY_STATIC::__anon9c63cf9a0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasoundModule.cpp, строка 68 · function

```
DEFINE_LOG_CATEGORY_STATIC::__anon9c63cf9a0102()
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — []
69 Если (UMusicEnvironmentSubsystem* MusicEnvironment = GEngine->GetEngineSubsystem<UMusicEnvironmentSubsystem>())
71   Вызывает MusicEnvironment->SetMetronomeClass(UHarmonixMusicEnvironmentMetronome::StaticClass())
```

<a id="sym-659129"></a>

## FHarmonixMetasoundModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasoundModule.cpp, строка 78 · function

```
void FHarmonixMetasoundModule::ShutdownModule()
```

Текст тела в диапазоне Ctags · строки 78–81

```
80 Строка реализации — METASOUND_UNREGISTER_ITEMS_IN_MODULE
```

<a id="sym-659130"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasoundModule.cpp, строка 84 · prototype

```
METASOUND_IMPLEMENT_MODULE_REGISTRATION_LIST IMPLEMENT_MODULE(FHarmonixMetasoundModule,HarmonixMetasound)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-659131"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.h, строка 17 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0658.md#sym-657455)

<a id="sym-659132"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.h, строка 18 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetDataType()
```

[Разбор связанной реализации](symbols-0658.md#sym-657456)

<a id="sym-659133"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.h, строка 22 · prototype

```
UE_API const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657457)

<a id="sym-659134"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.h, строка 28 · prototype

```
UE_API const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657458)

<a id="sym-659135"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFFTAnalyzerResultVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.h, строка 31 · prototype

```
UE_API HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFFTAnalyzerResultVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0658.md#sym-657459)

<a id="sym-659136"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::~FFFTAnalyzerResultVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.h, строка 32 · prototype

```
HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::~FFFTAnalyzerResultVertexAnalyzer()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659137"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.h, строка 34 · prototype

```
UE_API void HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::Execute()
```

[Разбор связанной реализации](symbols-0658.md#sym-657460)

<a id="sym-659138"></a>

## HarmonixMetasound::Analysis::FSongMapChain::FSongMapChain

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 31 · function

```
HarmonixMetasound::Analysis::FSongMapChain::FSongMapChain()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-659139"></a>

## HarmonixMetasound::Analysis::FSongMapChain::FSongMapChain

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 32 · function

```
HarmonixMetasound::Analysis::FSongMapChain::FSongMapChain(TSharedPtr<const ISongMapEvaluator> & InMaps,int32 InFirstTickInLoop,int32 InLoopLengthTicks)
```

AST · строки 32–36

```
33 Инициализирует — : SongMaps(InMaps) , FirstTickInLoop(InFirstTickInLoop) , LoopLengthTicks(InLoopLengthTicks)
36 Пустое тело функции.
```

<a id="sym-659140"></a>

## HarmonixMetasound::Analysis::FSongMapChain::GetLatest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 42 · function

```
TSharedPtr<FSongMapChain> HarmonixMetasound::Analysis::FSongMapChain::GetLatest()
```

AST · строки 42–50

```
44 Объявляет — FSongMapChain* Latest = this;
45 Цикл с условием — while (Latest->NewSongMapsPtr.load() != nullptr)
47   Записывает в Latest значение Latest->NewSongMapsPtr
49 Возвращает Latest->AsShared()
```

<a id="sym-659141"></a>

## HarmonixMetasound::Analysis::FSongMapChain::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 52 · function

```
void HarmonixMetasound::Analysis::FSongMapChain::Update(TSharedPtr<const ISongMapEvaluator> & InMaps,int32 InFirstTickInLoop,int32 InLoopLengthTicks)
```

AST · строки 52–61

```
54 Объявляет — FSongMapChain* Latest = this;
55 Цикл с условием — while (Latest->NewSongMapsPtr.load() != nullptr)
57   Записывает в Latest значение Latest->NewSongMapsPtr
59 Записывает в Latest->NewSongMaps значение MakeShared<FSongMapChain>(InMaps, InFirstTickInLoop, InLoopLengthTicks)
60 Записывает в Latest->NewSongMapsPtr значение Latest->NewSongMaps.Get()
```

<a id="sym-659142"></a>

## HarmonixMetasound::Analysis::FSongMapChain::IsLatest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 63 · function

```
bool HarmonixMetasound::Analysis::FSongMapChain::IsLatest() const
```

AST · строки 63–66

```
65 Возвращает NewSongMapsPtr.load() == nullptr
```

<a id="sym-659143"></a>

## HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FMidiClockSongPositionHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 84 · function

```
HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FMidiClockSongPositionHistory(int32 NumItems)
```

AST · строки 84–87

```
85 Инициализирует — : Positions(NumItems) , SongMapChain(MakeShared<FSongMapChain>())
87 Пустое тело функции.
```

<a id="sym-659144"></a>

## HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::CreateReadCursor

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 95 · function

```
FReadCursor HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::CreateReadCursor()
```

Возвращает результат FReadCursor с аргументами Positions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FReadCursor(Positions)
```

<a id="sym-659145"></a>

## HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::GetLatestMapsForConsumer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 100 · function

```
TSharedPtr<const FSongMapChain> HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::GetLatestMapsForConsumer()
```

AST · строки 100–104

```
102 Записывает в SongMapChain значение SongMapChain->GetLatest()
103 Возвращает SongMapChain
```

<a id="sym-659146"></a>

## HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::GetLatestMapsForProducer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 106 · function

```
TSharedPtr<const FSongMapChain> HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::GetLatestMapsForProducer() const
```

Возвращает результат SongMapChain->GetLatest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает SongMapChain->GetLatest()
```

<a id="sym-659147"></a>

## HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::UpdateMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockSongPos.h, строка 111 · function

```
void HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::UpdateMaps(TSharedPtr<const ISongMapEvaluator> Maps,int32 InFirstTickInLoop,int32 InLoopLengthTicks)
```

Передаёт управление SongMapChain->Update с аргументами Maps, InFirstTickInLoop, InLoopLengthTicks. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает SongMapChain->Update(Maps, InFirstTickInLoop, InLoopLengthTicks)
```

<a id="sym-659148"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.h, строка 24 · prototype

```
UE_API const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657461)

Комментарий исходника

```
@brief Get the default output for this analyzer
@return The default output
```

<a id="sym-659149"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.h, строка 35 · prototype

```
UE_API const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657462)

<a id="sym-659150"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.h, строка 38 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0658.md#sym-657463)

<a id="sym-659151"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.h, строка 39 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetDataType()
```

[Разбор связанной реализации](symbols-0658.md#sym-657464)

<a id="sym-659152"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FMidiClockVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.h, строка 41 · prototype

```
UE_API HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FMidiClockVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0658.md#sym-657465)

<a id="sym-659153"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.h, строка 43 · prototype

```
UE_API void HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::Execute()
```

[Разбор связанной реализации](symbols-0658.md#sym-657466)

<a id="sym-659154"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 34 · prototype

```
UE_API const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657467)

<a id="sym-659155"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 37 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0658.md#sym-657468)

<a id="sym-659156"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 38 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetDataType()
```

[Разбор связанной реализации](symbols-0658.md#sym-657469)

<a id="sym-659157"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FMidiSongPosVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 40 · prototype

```
UE_API HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FMidiSongPosVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0658.md#sym-657470)

<a id="sym-659158"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::~FMidiSongPosVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 41 · prototype

```
UE_API HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::~FMidiSongPosVertexAnalyzer()
```

[Разбор связанной реализации](symbols-0658.md#sym-657471)

<a id="sym-659159"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 43 · prototype

```
UE_API void HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::Execute()
```

[Разбор связанной реализации](symbols-0658.md#sym-657472)

<a id="sym-659160"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsAdvance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 59 · prototype

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsAdvance(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

Реализация для этой записи пока не установлена.

<a id="sym-659161"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTempoChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 60 · prototype

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTempoChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

[Разбор связанной реализации](symbols-0658.md#sym-657474)

<a id="sym-659162"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTimeSignatureChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 61 · prototype

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTimeSignatureChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

[Разбор связанной реализации](symbols-0658.md#sym-657475)

<a id="sym-659163"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSpeedChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 62 · prototype

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSpeedChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

[Разбор связанной реализации](symbols-0658.md#sym-657476)

<a id="sym-659164"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTransportChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 63 · prototype

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTransportChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

[Разбор связанной реализации](symbols-0658.md#sym-657477)

<a id="sym-659165"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 64 · prototype

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsLoop(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

[Разбор связанной реализации](symbols-0658.md#sym-657478)

<a id="sym-659166"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.h, строка 65 · prototype

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSeek(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

[Разбор связанной реализации](symbols-0658.md#sym-657479)

<a id="sym-659167"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.h, строка 17 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0658.md#sym-657480)

<a id="sym-659168"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.h, строка 18 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetDataType()
```

[Разбор связанной реализации](symbols-0658.md#sym-657481)

<a id="sym-659169"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.h, строка 22 · prototype

```
UE_API const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657482)

<a id="sym-659170"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.h, строка 28 · prototype

```
UE_API const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657483)

<a id="sym-659171"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FMidiStreamVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.h, строка 31 · prototype

```
UE_API HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FMidiStreamVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0658.md#sym-657484)

<a id="sym-659172"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::~FMidiStreamVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.h, строка 32 · prototype

```
HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::~FMidiStreamVertexAnalyzer()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659173"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.h, строка 34 · prototype

```
UE_API void HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::Execute()
```

[Разбор связанной реализации](symbols-0658.md#sym-657485)

<a id="sym-659174"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.h, строка 17 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0658.md#sym-657486)

<a id="sym-659175"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.h, строка 18 · prototype

```
UE_API const FName & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetDataType()
```

[Разбор связанной реализации](symbols-0658.md#sym-657487)

<a id="sym-659176"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.h, строка 26 · prototype

```
UE_API const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657488)

Комментарий исходника

```
@brief Get the default output for this analyzer
@return The default output
```

<a id="sym-659177"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.h, строка 35 · prototype

```
UE_API const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657489)

<a id="sym-659178"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FMusicTransportEventStreamVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.h, строка 41 · prototype

```
UE_API HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FMusicTransportEventStreamVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0658.md#sym-657490)

<a id="sym-659179"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::~FMusicTransportEventStreamVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.h, строка 42 · prototype

```
HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::~FMusicTransportEventStreamVertexAnalyzer()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659180"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.h, строка 44 · prototype

```
UE_API void HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::Execute()
```

[Разбор связанной реализации](symbols-0658.md#sym-657491)

<a id="sym-659181"></a>

## Harmonix::AudioReactivity::PeakTamerPrivate::SmoothValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 36 · prototype

```
float Harmonix::AudioReactivity::PeakTamerPrivate::SmoothValue(float X0,float Y1,float DeltaTime,float SmoothTime)
```

[Разбор связанной реализации](symbols-0658.md#sym-657492)

Комментарий исходника

```
Smooth a value given a delta time, a smoothing time, and the last value.
This is pretty much a one-pole lowpass filter.
```

<a id="sym-659182"></a>

## Harmonix::AudioReactivity::FPeakTamer::Configure

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 45 · prototype

```
UE_API void Harmonix::AudioReactivity::FPeakTamer::Configure(const FHarmonixPeakTamerSettings & InSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657493)

<a id="sym-659183"></a>

## Harmonix::AudioReactivity::FPeakTamer::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 47 · prototype

```
UE_API void Harmonix::AudioReactivity::FPeakTamer::Update(float InputValue,float DeltaTimeSeconds)
```

[Разбор связанной реализации](symbols-0658.md#sym-657494)

<a id="sym-659184"></a>

## Harmonix::AudioReactivity::FPeakTamer::GetPeak

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 49 · function

```
float Harmonix::AudioReactivity::FPeakTamer::GetPeak() const
```

AST · строки 49–49

```
49 Возвращает Peak
```

<a id="sym-659185"></a>

## Harmonix::AudioReactivity::FPeakTamer::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 51 · function

```
float Harmonix::AudioReactivity::FPeakTamer::GetValue() const
```

AST · строки 51–51

```
51 Возвращает Value
```

<a id="sym-659186"></a>

## UHarmonixPeakTamer::CreateHarmonixPeakTamer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 70 · prototype

```
UE_API UHarmonixPeakTamer * UHarmonixPeakTamer::CreateHarmonixPeakTamer()
```

[Разбор связанной реализации](symbols-0658.md#sym-657495)

<a id="sym-659187"></a>

## UHarmonixPeakTamer::Configure

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 73 · prototype

```
UE_API void UHarmonixPeakTamer::Configure(const FHarmonixPeakTamerSettings & Settings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657496)

<a id="sym-659188"></a>

## UHarmonixPeakTamer::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 76 · prototype

```
UE_API void UHarmonixPeakTamer::Update(float InputValue,float DeltaTimeSeconds)
```

[Разбор связанной реализации](symbols-0658.md#sym-657497)

<a id="sym-659189"></a>

## UHarmonixPeakTamer::GetPeak

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 79 · prototype

```
UE_API float UHarmonixPeakTamer::GetPeak() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657498)

<a id="sym-659190"></a>

## UHarmonixPeakTamer::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/PeakTamer.h, строка 82 · prototype

```
UE_API float UHarmonixPeakTamer::GetValue() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657499)

<a id="sym-659191"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::FReadCursor

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 33 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::FReadCursor()
```

AST · строки 33–38

```
34 Инициализирует — : Queue(nullptr) , NextReadIndex(0)
36 Пустое тело функции.
```

<a id="sym-659192"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::FReadCursor

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 40 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::FReadCursor(FSpmcAnalysisResultQueue & InQueue)
```

AST · строки 40–45

```
41 Инициализирует — : Queue(&InQueue) , NextReadIndex(InQueue.GetNextWriteIndex())
43 Пустое тело функции.
```

<a id="sym-659193"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::ConsumeNext

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 47 · function

```
FScopedItemConsumeRef HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::ConsumeNext()
```

AST · строки 47–54

```
49 Если (DataAvailable())
51   Возвращает FScopedItemConsumeRef(Queue->GetEntry(NextReadIndex), this)
53 Возвращает FScopedItemConsumeRef()
```

<a id="sym-659194"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::PeekNext

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 56 · function

```
FScopedItemPeekRef HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::PeekNext()
```

AST · строки 56–64

```
58 Объявляет — const FEntry* TheEntry = nullptr;
59 Если (DataAvailable())
61   Записывает в TheEntry значение Queue->GetEntry(NextReadIndex)
63 Возвращает FScopedItemPeekRef(TheEntry, this)
```

<a id="sym-659195"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::PeekAhead

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 66 · function

```
FScopedItemPeekRef HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::PeekAhead(int32 NumberAhead)
```

AST · строки 66–76

```
68 Объявляет — const FEntry* TheEntry = nullptr;
69 Если (NumDataAvailable() >= (1 + NumberAhead))
71   Объявляет — int32 Index = NextReadIndex;
72   Вызывает Queue->IncrementIndex(Index, NumberAhead)
73   Записывает в TheEntry значение Queue->GetEntry(Index)
75 Возвращает FScopedItemPeekRef(TheEntry, this)
```

<a id="sym-659196"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::PeekAhead

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 78 · function

```
void HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::PeekAhead(int32 NumberAhead,FScopedItemPeekRef & Target)
```

AST · строки 78–89

```
80 Вызывает Target.Release()
81 Если (NumDataAvailable() < (1 + NumberAhead))
83   Завершает вызов без значения
86 Объявляет — int32 Index = NextReadIndex;
87 Вызывает Queue->IncrementIndex(Index, NumberAhead)
88 Вызывает Target.ConnectTo(Queue->GetEntry(Index), this)
```

<a id="sym-659197"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::DataAvailable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 91 · function

```
bool HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::DataAvailable() const
```

AST · строки 91–94

```
93 Возвращает Queue && NextReadIndex != Queue->NextWritePos
```

<a id="sym-659198"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::NumDataAvailable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 96 · function

```
int32 HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FReadCursor::NumDataAvailable() const
```

AST · строки 96–109

```
98 Если (!Queue || NextReadIndex == Queue->NextWritePos)
100   Возвращает 0
103 Если (NextReadIndex > Queue->NextWritePos)
105   Возвращает Queue->NextWritePos + (Queue->Items.Num() - NextReadIndex)
108 Возвращает Queue->NextWritePos - NextReadIndex
```

<a id="sym-659199"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 119 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef()
```

AST · строки 119–123

```
120 Инициализирует — : Entry(nullptr) , ReadCursor(nullptr)
122 Пустое тело функции.
```

<a id="sym-659200"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 125 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef(const FEntry * InEntry,FReadCursor * InReadCursor)
```

AST · строки 125–151

```
126 Инициализирует — : Entry(InEntry) , ReadCursor(InReadCursor)
129 Если (!Entry)
131   Завершает вызов без значения
134 Цикл с условием — while (Entry->Locked.test_and_set())
137 Если (Entry->SerialNumber != InReadCursor->NextExpectedSerialNumber && InReadCursor->NextExpectedSerialNumber != -1)
139   Записывает в DiscontinuityDetectedInLastRead значение true
141 Иначе
143   Записывает в DiscontinuityDetectedInLastRead значение false
145 Записывает в InReadCursor->NextExpectedSerialNumber значение Entry->SerialNumber + 1
146 Если (InReadCursor->NextExpectedSerialNumber < 0)
148   Записывает в InReadCursor->NextExpectedSerialNumber значение 0
150 Вызывает InReadCursor->Queue->IncrementIndex(ReadCursor->NextReadIndex)
```

<a id="sym-659201"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 153 · prototype

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef(const FScopedItemConsumeRef & Other)
```

Явное объявление · строки 153–153

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-659202"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 154 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::FScopedItemConsumeRef(FScopedItemConsumeRef && Other)
```

AST · строки 154–160

```
155 Инициализирует — : DiscontinuityDetectedInLastRead(Other.DiscontinuityDetectedInLastRead) , Entry(Other.Entry) , ReadCursor(Other.ReadCursor)
159 Записывает в Other.Entry значение nullptr
```

<a id="sym-659203"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 161 · prototype

```
FScopedItemConsumeRef & HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator =(const FScopedItemConsumeRef & Other)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-659204"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::~FScopedItemConsumeRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 163 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::~FScopedItemConsumeRef()
```

AST · строки 163–170

```
165 Если (Entry)
167   Вызывает check(Entry->Locked.test_and_set())
168   Вызывает Entry->Locked.clear()
```

<a id="sym-659205"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator ->

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 172 · function

```
const T * HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator ->()
```

AST · строки 172–175

```
174 Возвращает Entry ? &Entry->Item : nullptr
```

<a id="sym-659206"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator *

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 177 · function

```
const T & HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator *()
```

Границы Ctags · строки 177–181

```
179 Вызывает check(Entry)
180 Возвращает (Entry->Item)
```

<a id="sym-659207"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator bool

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 183 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemConsumeRef::operator bool() const
```

Результат определяет оператор != для левого операнда Entry и правого операнда nullptr.

Границы Ctags · строки 183–186

```
185 Возвращает Entry != nullptr
```

<a id="sym-659208"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 196 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef()
```

AST · строки 196–200

```
197 Инициализирует — : Entry(nullptr) , ReadCursor(nullptr)
199 Пустое тело функции.
```

<a id="sym-659209"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 201 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef(const FEntry * InEntry,FReadCursor * InReadCursor)
```

AST · строки 201–222

```
202 Инициализирует — : Entry(InEntry) , ReadCursor(InReadCursor)
205 Если (!Entry)
207   Завершает вызов без значения
210 Цикл с условием — while (Entry->Locked.test_and_set())
214 Если (Entry->SerialNumber != InReadCursor->NextExpectedSerialNumber && InReadCursor->NextExpectedSerialNumber != -1)
216   Записывает в DiscontinuityDetectedInLastRead значение true
218 Иначе
220   Записывает в DiscontinuityDetectedInLastRead значение false
```

<a id="sym-659210"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 223 · prototype

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef(const FScopedItemConsumeRef & Other)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-659211"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 224 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::FScopedItemPeekRef(FScopedItemPeekRef && Other)
```

AST · строки 224–230

```
225 Инициализирует — : DiscontinuityDetectedInLastRead(Other.DiscontinuityDetectedInLastRead) , Entry(Other.Entry) , ReadCursor(Other.ReadCursor)
229 Записывает в Other.Entry значение nullptr
```

<a id="sym-659212"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 231 · prototype

```
FScopedItemPeekRef & HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator =(const FScopedItemConsumeRef & Other)
```

Явное объявление · строки 231–231

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-659213"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 232 · function

```
FScopedItemPeekRef & HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator =(FScopedItemConsumeRef && Other)
```

Границы Ctags · строки 232–238

```
234 Записывает в Entry значение MoveTemp(Other.Entry)
235 Записывает в DiscontinuityDetectedInLastRead значение Other.DiscontinuityDetectedInLastRead
236 Записывает в ReadCursor значение MoveTemp(Other.ReadCursor)
237 Возвращает *this
```

<a id="sym-659214"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::Release

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 240 · function

```
void HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::Release()
```

AST · строки 240–249

```
242 Если (!Entry)
244   Завершает вызов без значения
246 Вызывает check(Entry->Locked.test_and_set())
247 Вызывает Entry->Locked.clear()
248 Записывает в Entry значение nullptr
```

<a id="sym-659215"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::ConnectTo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 251 · function

```
void HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::ConnectTo(const FEntry * InEntry,FReadCursor * InReadCursor)
```

AST · строки 251–269

```
253 Вызывает Release()
254 Записывает в Entry значение InEntry
255 Записывает в ReadCursor значение InReadCursor
257 Цикл с условием — while (Entry->Locked.test_and_set())
261 Если (Entry->SerialNumber != InReadCursor->NextExpectedSerialNumber && InReadCursor->NextExpectedSerialNumber != -1)
263   Записывает в DiscontinuityDetectedInLastRead значение true
265 Иначе
267   Записывает в DiscontinuityDetectedInLastRead значение false
```

<a id="sym-659216"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::~FScopedItemPeekRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 271 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::~FScopedItemPeekRef()
```

AST · строки 271–278

```
273 Если (Entry)
275   Вызывает check(Entry->Locked.test_and_set())
276   Вызывает Entry->Locked.clear()
```

<a id="sym-659217"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator ->

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 280 · function

```
const T * HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator ->()
```

AST · строки 280–283

```
282 Возвращает Entry ? &Entry->Item : nullptr
```

<a id="sym-659218"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator *

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 285 · function

```
const T & HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator *()
```

Границы Ctags · строки 285–289

```
287 Вызывает check(Entry)
288 Возвращает (Entry->Item)
```

<a id="sym-659219"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator bool

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 291 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator bool() const
```

Результат определяет оператор != для левого операнда Entry и правого операнда nullptr.

Границы Ctags · строки 291–294

```
293 Возвращает Entry != nullptr
```

<a id="sym-659220"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 296 · function

```
bool HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator ==(const FEntry & Other)
```

AST · строки 296–299

```
298 Возвращает &Other == Entry
```

<a id="sym-659221"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 301 · function

```
bool HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemPeekRef::operator !=(const FEntry & Other)
```

AST · строки 301–304

```
303 Возвращает &Other != Entry
```

<a id="sym-659222"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::FScopedItemWriteRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 314 · prototype

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::FScopedItemWriteRef()
```

Явное объявление · строки 314–314

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-659223"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::FScopedItemWriteRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 315 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::FScopedItemWriteRef(FEntry & InEntry,FSpmcAnalysisResultQueue & InQueue)
```

AST · строки 315–321

```
316 Инициализирует — : Entry(InEntry) , Queue(InQueue)
319 Цикл с условием — while (Entry.Locked.test_and_set())
```

<a id="sym-659224"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::~FScopedItemWriteRef

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 323 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::~FScopedItemWriteRef()
```

AST · строки 323–329

```
325 Вызывает check(Entry.Locked.test_and_set())
326 Записывает в Entry.SerialNumber значение Queue.NextItemSerialNumber++
327 Вызывает Queue.IncrementIndex(Queue.NextWritePos)
328 Вызывает Entry.Locked.clear()
```

<a id="sym-659225"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::operator ->

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 331 · function

```
T * HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::operator ->()
```

Применяет унарный оператор & к Entry.Item и возвращает результат.

AST · строки 331–334

```
333 Возвращает &Entry.Item
```

<a id="sym-659226"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::operator *

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 336 · function

```
T & HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FScopedItemWriteRef::operator *()
```

Границы Ctags · строки 336–339

```
338 Возвращает Entry.Item
```

<a id="sym-659227"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FSpmcAnalysisResultQueue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 346 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FSpmcAnalysisResultQueue()
```

AST · строки 346–347

```
347 Пустое тело функции.
```

<a id="sym-659228"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FSpmcAnalysisResultQueue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 348 · function

```
HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::FSpmcAnalysisResultQueue(int32 InitialItemCount)
```

Передаёт управление Items.SetNum с аргументами InitialItemCount + 1. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает Items.SetNum(InitialItemCount + 1)
```

<a id="sym-659229"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::SetNumItems

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 353 · function

```
void HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::SetNumItems(int32 NumItems)
```

Передаёт управление Items.SetNum с аргументами NumItems + 1. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает Items.SetNum(NumItems + 1)
```

<a id="sym-659230"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::NumItems

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 357 · function

```
int32 HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::NumItems() const
```

AST · строки 357–357

```
357 Возвращает Items.Num() - 1
```

<a id="sym-659231"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetNextWriteIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 359 · function

```
int32 HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetNextWriteIndex() const
```

AST · строки 359–359

```
359 Возвращает NextWritePos
```

<a id="sym-659232"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetLastWriteIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 360 · function

```
int32 HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetLastWriteIndex() const
```

AST · строки 360–368

```
362 Объявляет — int32 LastWritePos = NextWritePos - 1;
363 Если (LastWritePos < 0)
365   Записывает в LastWritePos значение Items.Num() - 1
367 Возвращает LastWritePos
368 Операция — ;
```

<a id="sym-659233"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetEntry

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 370 · function

```
const FEntry * HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetEntry(int32 Index) const
```

AST · строки 370–374

```
372 Вызывает check(Index < Items.Num() && Index >= 0)
373 Возвращает &Items[Index]
```

<a id="sym-659234"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetAllocatedSize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 376 · function

```
SIZE_T HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetAllocatedSize() const
```

AST · строки 376–379

```
378 Возвращает sizeof(FSpmcAnalysisResultQueue<T>) + Items.GetAllocatedSize()
```

<a id="sym-659235"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetNextAtomicWriteSlot

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 381 · function

```
FScopedItemWriteRef HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::GetNextAtomicWriteSlot()
```

Возвращает результат FScopedItemWriteRef с аргументами Items[NextWritePos], *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает FScopedItemWriteRef(Items[NextWritePos], *this)
```

<a id="sym-659236"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::IncrementIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 386 · function

```
void HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::IncrementIndex(int32 & Index,int32 NumberAhead=1) const
```

AST · строки 386–393

```
388 Обновляет Index операцией += с NumberAhead
389 Цикл с условием — while (Index >= Items.Num())
391   Обновляет Index операцией -= с Items.Num()
```

<a id="sym-659237"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::DecrementIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 395 · function

```
void HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::DecrementIndex(int32 & Index) const
```

AST · строки 395–402

```
397 Если (Index == 0)
399   Записывает в Index значение Items.Num()
401 Операция — Index--
```

<a id="sym-659238"></a>

## HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::operator []

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Analysis/SpmcAnalysisResultQueue.h, строка 404 · function

```
const FEntry & HarmonixMetasound::Analysis::FSpmcAnalysisResultQueue::operator [](int32 Index)
```

Границы Ctags · строки 404–408

```
406 Вызывает check(Items.IsValidIndex(Index))
407 Возвращает Items[Index]
```

<a id="sym-659239"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 73 · prototype

```
Enable HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(MidiStream)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659240"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 111 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(LFOFrequency)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659241"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 112 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(LFOInvert)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659242"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 113 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(LFOShape)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659243"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 114 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(AudioMono)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659244"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 115 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(AudioLeft)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659245"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 116 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(AudioRight)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659246"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 118 · prototype

```
AudioCenter HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(AudioLFE)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659247"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 124 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(ShouldQuantizeTimestamp)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659248"></a>

## HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Common.h, строка 125 · prototype

```
HarmonixMetasound::CommonPinNames::Inputs::DECLARE_METASOUND_PARAM_EXTERN(QuantizationUnit)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659249"></a>

## UMetasoundOfflinePlayerComponent::UMetasoundOfflinePlayerComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 24 · prototype

```
UE_API UMetasoundOfflinePlayerComponent::UMetasoundOfflinePlayerComponent()
```

[Разбор связанной реализации](symbols-0658.md#sym-657566)

<a id="sym-659250"></a>

## UMetasoundOfflinePlayerComponent::CreateGeneratorBasedOnAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 27 · prototype

```
UE_API UMetasoundGeneratorHandle * UMetasoundOfflinePlayerComponent::CreateGeneratorBasedOnAudioComponent(UAudioComponent * AudioComponent,int32 InSampleRate=12000,int32 InBlockSize=256)
```

[Разбор связанной реализации](symbols-0658.md#sym-657567)

Комментарий исходника

```
To deprecate, only required to keep engine-only integrated backends happy
```

<a id="sym-659251"></a>

## UMetasoundOfflinePlayerComponent::CreateSharedGeneratorBasedOnAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 29 · prototype

```
UE_API TSharedPtr<Metasound::FMetasoundGeneratorHandle> UMetasoundOfflinePlayerComponent::CreateSharedGeneratorBasedOnAudioComponent(UAudioComponent * AudioComponent,int32 InSampleRate=12000,int32 InBlockSize=256)
```

[Разбор связанной реализации](symbols-0658.md#sym-657568)

<a id="sym-659252"></a>

## UMetasoundOfflinePlayerComponent::ReleaseGenerator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 30 · prototype

```
UE_API void UMetasoundOfflinePlayerComponent::ReleaseGenerator()
```

[Разбор связанной реализации](symbols-0658.md#sym-657569)

<a id="sym-659253"></a>

## UMetasoundOfflinePlayerComponent::BeginPlay

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 32 · prototype

```
UE_API void UMetasoundOfflinePlayerComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0658.md#sym-657570)

<a id="sym-659254"></a>

## UMetasoundOfflinePlayerComponent::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 33 · prototype

```
UE_API void UMetasoundOfflinePlayerComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0658.md#sym-657571)

<a id="sym-659255"></a>

## UMetasoundOfflinePlayerComponent::GetGenerator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 35 · prototype

```
UE_API TSharedPtr<Metasound::FMetasoundGenerator> UMetasoundOfflinePlayerComponent::GetGenerator()
```

[Разбор связанной реализации](symbols-0658.md#sym-657572)

<a id="sym-659256"></a>

## UMetasoundOfflinePlayerComponent::TickComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.h, строка 38 · prototype

```
UE_API void UMetasoundOfflinePlayerComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0658.md#sym-657573)

<a id="sym-659257"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 42 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FBeatEvent,int,BeatNumber,int,BeatInBar)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FBeatEvent,int,BeatNumber,int,BeatInBar). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-659258"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 43 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FBarEvent,int,BarNumber)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FBarEvent,int,BarNumber). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-659259"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 44 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FSectionEvent,const FString &,SectionName,float,SectionStartMs,float,SectionLengthMs)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FSectionEvent,const FString &,SectionName,float,SectionStartMs,float,SectionLengthMs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-659260"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 45 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPlayStateEvent,EMusicClockState,State)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlayStateEvent,EMusicClockState,State). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-659261"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 46 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMusicTimeDiscontinuityEvent,EMusicTimeDiscontinuityType,Type,FMidiSongPos,PreviousPos,FMidiSongPos,NewPos)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FMusicTimeDiscontinuityEvent,EMusicTimeDiscontinuityType,Type,FMidiSongPos,PreviousPos,FMidiSongPos,NewPos). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-659262"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 48 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMusicClockConnected)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FMusicClockConnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-659263"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 49 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMusicClockDisconnected)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FMusicClockDisconnected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-659264"></a>

## UMusicClockComponent::UMusicClockComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 58 · prototype

```
UE_API UMusicClockComponent::UMusicClockComponent()
```

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-659265"></a>

## UMusicClockComponent::Activate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 66 · prototype

```
UE_API void UMusicClockComponent::Activate(bool bReset)
```

[Разбор связанной реализации](symbols-0658.md#sym-657595)

Комментарий исходника

```
Start this clock ticking and start tracking music time
Same as "Start()"

Setting bReset to true will restart (trigger "Stop" and then "Start") the clock is already Running
```

<a id="sym-659266"></a>

## UMusicClockComponent::Deactivate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 72 · prototype

```
UE_API void UMusicClockComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0658.md#sym-657596)

Комментарий исходника

```
Stop this clock ticking and stop tracking music time
Same as "Stop()"
```

<a id="sym-659267"></a>

## UMusicClockComponent::BeginPlay

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 74 · prototype

```
UE_API void UMusicClockComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0658.md#sym-657597)

<a id="sym-659268"></a>

## UMusicClockComponent::EndPlay

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 75 · prototype

```
UE_API void UMusicClockComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0658.md#sym-657598)

<a id="sym-659269"></a>

## UMusicClockComponent::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 76 · prototype

```
UE_API void UMusicClockComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0658.md#sym-657599)

<a id="sym-659270"></a>

## UMusicClockComponent::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 98 · prototype

```
UE_API void UMusicClockComponent::Start()
```

[Разбор связанной реализации](symbols-0658.md#sym-657612)

Комментарий исходника

```
Start the clock ticking and tracking music time
Same as "Activate"
```

<a id="sym-659271"></a>

## UMusicClockComponent::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 104 · prototype

```
UE_API void UMusicClockComponent::Pause()
```

[Разбор связанной реализации](symbols-0658.md#sym-657613)

Комментарий исходника

```
Pause the clock at the current running time
```

<a id="sym-659272"></a>

## UMusicClockComponent::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 110 · prototype

```
UE_API void UMusicClockComponent::Continue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657614)

Комментарий исходника

```
Continue the clock from paused
```

<a id="sym-659273"></a>

## UMusicClockComponent::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 117 · prototype

```
UE_API void UMusicClockComponent::Stop()
```

[Разбор связанной реализации](symbols-0658.md#sym-657615)

Комментарий исходника

```
Stop this clock ticking and no longer track music time
Same as "Deactivate"
```

<a id="sym-659274"></a>

## UMusicClockComponent::GetCurrentTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 127 · prototype

```
UE_API float UMusicClockComponent::GetCurrentTempo() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657603)

Комментарий исходника

```
Get The Current Tempo of the running clock
0 if the clock is stopped
This is Midi Tempo, which is QuarterNotesPerMinute. 
This does not consider the advance rate,
if you want that, use GetBeats|BarsPerSecond.
```

<a id="sym-659275"></a>

## UMusicClockComponent::GetCurrentBeatsPerMinute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 137 · prototype

```
UE_API float UMusicClockComponent::GetCurrentBeatsPerMinute() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657604)

Комментарий исходника

```
Get The Current BPM of the running clock
0 if the clock is stopped
This is in units of our Beats, not Quarter notes.
This does not consider the advance rate,
if you want that, use GetBeats|BarsPerSecond.
```

<a id="sym-659276"></a>

## UMusicClockComponent::GetCurrentTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 145 · prototype

```
UE_API void UMusicClockComponent::GetCurrentTimeSignature(int & OutNumerator,int & OutDenominator) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657605)

Комментарий исходника

```
Get The Current Time Signature

0 if the clock is stopped
```

<a id="sym-659277"></a>

## UMusicClockComponent::GetCurrentTimeSignatureStruct

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 153 · prototype

```
UE_API FTimeSignature UMusicClockComponent::GetCurrentTimeSignatureStruct() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657606)

Комментарий исходника

```
Get The Current Time Signature

0 if the clock is stopped
```

<a id="sym-659278"></a>

## UMusicClockComponent::GetCurrentBarsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 162 · prototype

```
UE_API float UMusicClockComponent::GetCurrentBarsPerSecond() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657607)

Комментарий исходника

```
Get The Current Bars per Second.
Based on the current tempo, advance rate and time signature

0 if the clock is stopped.
```

<a id="sym-659279"></a>

## UMusicClockComponent::GetCurrentSecondsPerBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 173 · prototype

```
UE_API float UMusicClockComponent::GetCurrentSecondsPerBar() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657608)

Комментарий исходника

```
Get The Current Seconds per Bar
Based on the current tempo, advance rate and time signature

0 if the clock is stopped
Don't use this method, use GetCurrentBarsPerSecond instead if possible because this method
returns zero when the clock is stopped rather than inf, which is what it should be.
```

<a id="sym-659280"></a>

## UMusicClockComponent::GetCurrentBeatsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 182 · prototype

```
UE_API float UMusicClockComponent::GetCurrentBeatsPerSecond() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657609)

Комментарий исходника

```
Get The Current Beats per Second.
Based on the current tempo, advance rate and time signature

0 if the clock is stopped.
```

<a id="sym-659281"></a>

## UMusicClockComponent::GetCurrentSecondsPerBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 193 · prototype

```
UE_API float UMusicClockComponent::GetCurrentSecondsPerBeat() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657610)

Комментарий исходника

```
Get The Current Seconds per Beat
Based on the current tempo, advance rate and time signature

0 if the clock is stopped.
Don't use this method, use GetCurrentBeatsPerSecond instead if possible because this method
returns zero when the clock is stopped rather than inf, which is what it should be.
```

<a id="sym-659282"></a>

## UMusicClockComponent::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 201 · prototype

```
UE_API float UMusicClockComponent::GetCurrentClockAdvanceRate() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657611)

Комментарий исходника

```
Get The Current Clock advance rate

0 if the clock is stopped
```

<a id="sym-659283"></a>

## UMusicClockComponent::GetState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 204 · prototype

```
UE_API EMusicClockState UMusicClockComponent::GetState() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657616)

<a id="sym-659284"></a>

## UMusicClockComponent::SetTempoMapForWallClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 208 · prototype

```
UE_API void UMusicClockComponent::SetTempoMapForWallClock(UMidiFile * InTempoMap)
```

[Разбор связанной реализации](symbols-0658.md#sym-657600)

Комментарий исходника

```
Set the tempo map when running off of wall clock
```

<a id="sym-659285"></a>

## UMusicClockComponent::SetRunPastMusicEnd

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 211 · prototype

```
UE_API void UMusicClockComponent::SetRunPastMusicEnd(bool bRunPastMusicEnd)
```

[Разбор связанной реализации](symbols-0658.md#sym-657601)

<a id="sym-659286"></a>

## UMusicClockComponent::GetRunPastMusicEnd

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 214 · prototype

```
UE_API bool UMusicClockComponent::GetRunPastMusicEnd() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657602)

<a id="sym-659287"></a>

## UMusicClockComponent::GetSecondsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 221 · prototype

```
UE_API float UMusicClockComponent::GetSecondsIncludingCountIn(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657617)

Комментарий исходника

```
Time from the beginning of the authored music content.
NOTE: INCLUDES time for count-in and pickup bars.
```

<a id="sym-659288"></a>

## UMusicClockComponent::GetSecondsFromBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 226 · prototype

```
UE_API float UMusicClockComponent::GetSecondsFromBarOne(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657618)

Комментарий исходника

```
Time from Bar 1 Beat 1. The classic "start of the song".
NOTE: DOES NOT INCLUDE time for count-in and pickup bars.
```

<a id="sym-659289"></a>

## UMusicClockComponent::GetBarsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 231 · prototype

```
UE_API float UMusicClockComponent::GetBarsIncludingCountIn(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657619)

Комментарий исходника

```
Returns the fractional total bars from the beginning of the authored music content.
NOTE: INCLUDES time for count-in and pickup bars.
```

<a id="sym-659290"></a>

## UMusicClockComponent::GetBeatsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 236 · prototype

```
UE_API float UMusicClockComponent::GetBeatsIncludingCountIn(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657620)

Комментарий исходника

```
Returns the fractional total beats from the beginning of the authored music content.
NOTE: INCLUDES time for count-in and pickup bars.
```

<a id="sym-659291"></a>

## UMusicClockComponent::GetTicksFromBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 241 · prototype

```
UE_API float UMusicClockComponent::GetTicksFromBarOne(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657621)

Комментарий исходника

```
NOTE: Working in ticks is a little risky. Midi files have have different numbers of ticks per quarter note,
Ticks change duration with tempo changes, etc. So we don't expose ticks to blueprints and recommend using them
in c++ code. That said, sometimes there is a use for them... so...
```

<a id="sym-659292"></a>

## UMusicClockComponent::GetTicksIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 242 · prototype

```
UE_API float UMusicClockComponent::GetTicksIncludingCountIn(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657622)

<a id="sym-659293"></a>

## UMusicClockComponent::GetCurrentTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 249 · prototype

```
UE_API FMusicTimestamp UMusicClockComponent::GetCurrentTimestamp(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657623)

Комментарий исходника

```
Returns the "classic" musical timestamp in the form Bar (int) & Beat (float). In this form...
- Bar 1, Beat 1.0 is the "beginning of the song" AFTER count-in/pickups
- Bar 0, Beat 1.0 would be one bar BEFORE the "beginning of the song"... eg. a bar of count-in or pickup.
- While Bar can be positive or negative, Beat is always >= 1.0 and is read as "beat in the bar". Again... '1' based!
```

<a id="sym-659294"></a>

## UMusicClockComponent::GetCurrentSectionName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 253 · prototype

```
UE_API FString UMusicClockComponent::GetCurrentSectionName(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657624)

Комментарий исходника

```
Returns the name of the section that we're currently in (intro, chorus, outro)
```

<a id="sym-659295"></a>

## UMusicClockComponent::GetCurrentSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 257 · prototype

```
UE_API int32 UMusicClockComponent::GetCurrentSectionIndex(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657625)

Комментарий исходника

```
Returns the index of the current section for the provided time base. [0, Num-1]
```

<a id="sym-659296"></a>

## UMusicClockComponent::GetSongSections

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 260 · prototype

```
UE_API const TArray<FSongSection> & UMusicClockComponent::GetSongSections() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657636)

<a id="sym-659297"></a>

## UMusicClockComponent::GetCurrentSectionStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 264 · prototype

```
UE_API float UMusicClockComponent::GetCurrentSectionStartMs(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657626)

Комментарий исходника

```
Returns the start time of the current section in milliseconds
```

<a id="sym-659298"></a>

## UMusicClockComponent::GetCurrentSectionLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 268 · prototype

```
UE_API float UMusicClockComponent::GetCurrentSectionLengthMs(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657627)

Комментарий исходника

```
Returns the length of the current section in milliseconds
```

<a id="sym-659299"></a>

## UMusicClockComponent::GetDistanceFromCurrentBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 272 · prototype

```
UE_API float UMusicClockComponent::GetDistanceFromCurrentBeat(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657628)

Комментарий исходника

```
Gets a value expressed in beats between 0-1 that indicates how much progress we made in the current beat
```

<a id="sym-659300"></a>

## UMusicClockComponent::GetDistanceToNextBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 276 · prototype

```
UE_API float UMusicClockComponent::GetDistanceToNextBeat(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657629)

Комментарий исходника

```
Gets a value expressed in beats between 0-1 that indicates how close we are to the next beat.
```

<a id="sym-659301"></a>

## UMusicClockComponent::GetDistanceToClosestBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 280 · prototype

```
UE_API float UMusicClockComponent::GetDistanceToClosestBeat(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657630)

Комментарий исходника

```
Gets a value expressed in beats between 0-1 that indicates how close we are to the closest beat (current beat or next beat).
```

<a id="sym-659302"></a>

## UMusicClockComponent::GetDistanceFromCurrentBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 284 · prototype

```
UE_API float UMusicClockComponent::GetDistanceFromCurrentBar(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657631)

Комментарий исходника

```
Gets a value expressed in bars between 0-1 that indicates how much progress we made towards the current bar to the next one.
```

<a id="sym-659303"></a>

## UMusicClockComponent::GetDistanceToNextBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 288 · prototype

```
UE_API float UMusicClockComponent::GetDistanceToNextBar(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657632)

Комментарий исходника

```
Gets a value expressed in bars between 0-1 that indicates how close we are to the next bar.
```

<a id="sym-659304"></a>

## UMusicClockComponent::GetDistanceToClosestBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 292 · prototype

```
UE_API float UMusicClockComponent::GetDistanceToClosestBar(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657633)

Комментарий исходника

```
Gets value expressed in bars between 0-1 that indicates how close we are to the closest bar (current bar or next bar).
```

<a id="sym-659305"></a>

## UMusicClockComponent::GetDeltaBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 295 · prototype

```
UE_API float UMusicClockComponent::GetDeltaBar(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657634)

<a id="sym-659306"></a>

## UMusicClockComponent::GetDeltaBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 298 · prototype

```
UE_API float UMusicClockComponent::GetDeltaBeat(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657635)

<a id="sym-659307"></a>

## UMusicClockComponent::GetSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 301 · prototype

```
UE_API const FMidiSongPos & UMusicClockComponent::GetSongPos(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657666)

<a id="sym-659308"></a>

## UMusicClockComponent::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 304 · prototype

```
UE_API const FMidiSongPos & UMusicClockComponent::GetPreviousSongPos(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657667)

<a id="sym-659309"></a>

## UMusicClockComponent::GetSongRemainingMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 308 · prototype

```
UE_API float UMusicClockComponent::GetSongRemainingMs(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657654)

Комментарий исходника

```
Returns the remaining time until the end of the MIDI in milliseconds based on the timestamp corresponding to the passed Timebase
```

<a id="sym-659310"></a>

## UMusicClockComponent::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 312 · prototype

```
UE_API bool UMusicClockComponent::SeekedThisFrame(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657655)

Комментарий исходника

```
Returns true if there was a seek in the specified timebase
```

<a id="sym-659311"></a>

## UMusicClockComponent::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 316 · prototype

```
UE_API bool UMusicClockComponent::LoopedThisFrame(ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657656)

Комментарий исходника

```
Returns true if there was a seek in the specified timebase
```

<a id="sym-659312"></a>

## UMusicClockComponent::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 319 · prototype

```
UE_API TOptional<FVector> UMusicClockComponent::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657657)

<a id="sym-659313"></a>

## UMusicClockComponent::GetCountInSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 322 · prototype

```
UE_API float UMusicClockComponent::GetCountInSeconds() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657637)

<a id="sym-659314"></a>

## UMusicClockComponent::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 325 · prototype

```
UE_API float UMusicClockComponent::TickToMs(float Tick) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657638)

<a id="sym-659315"></a>

## UMusicClockComponent::BeatToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 329 · prototype

```
UE_API float UMusicClockComponent::BeatToMs(float Beat) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657639)

Комментарий исходника

```
Convert zero indexed fractional beat to Ms
```

<a id="sym-659316"></a>

## UMusicClockComponent::MsToBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 333 · prototype

```
UE_API float UMusicClockComponent::MsToBeat(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657640)

Комментарий исходника

```
Convert Ms to zero indexed fractional beat
```

<a id="sym-659317"></a>

## UMusicClockComponent::GetMsPerBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 336 · prototype

```
UE_API float UMusicClockComponent::GetMsPerBeatAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657641)

<a id="sym-659318"></a>

## UMusicClockComponent::GetNumBeatsInBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 339 · prototype

```
UE_API float UMusicClockComponent::GetNumBeatsInBarAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657642)

<a id="sym-659319"></a>

## UMusicClockComponent::GetBeatInBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 342 · prototype

```
UE_API float UMusicClockComponent::GetBeatInBarAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657643)

<a id="sym-659320"></a>

## UMusicClockComponent::BarToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 345 · prototype

```
UE_API float UMusicClockComponent::BarToMs(float Bar) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657644)

<a id="sym-659321"></a>

## UMusicClockComponent::GetMsPerBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 348 · prototype

```
UE_API float UMusicClockComponent::GetMsPerBarAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657645)

<a id="sym-659322"></a>

## UMusicClockComponent::GetSectionNameAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 351 · prototype

```
UE_API FString UMusicClockComponent::GetSectionNameAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657646)

<a id="sym-659323"></a>

## UMusicClockComponent::GetSectionLengthMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 354 · prototype

```
UE_API float UMusicClockComponent::GetSectionLengthMsAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657647)

<a id="sym-659324"></a>

## UMusicClockComponent::GetSectionStartMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 357 · prototype

```
UE_API float UMusicClockComponent::GetSectionStartMsAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657648)

<a id="sym-659325"></a>

## UMusicClockComponent::GetSectionEndMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 360 · prototype

```
UE_API float UMusicClockComponent::GetSectionEndMsAtMs(float Ms) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657649)

<a id="sym-659326"></a>

## UMusicClockComponent::GetNumSections

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 363 · prototype

```
UE_API int32 UMusicClockComponent::GetNumSections() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657650)

<a id="sym-659327"></a>

## UMusicClockComponent::GetSongLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 366 · prototype

```
UE_API float UMusicClockComponent::GetSongLengthMs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657651)

<a id="sym-659328"></a>

## UMusicClockComponent::GetSongLengthBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 369 · prototype

```
UE_API float UMusicClockComponent::GetSongLengthBeats() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657652)

<a id="sym-659329"></a>

## UMusicClockComponent::GetSongLengthBars

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 372 · prototype

```
UE_API float UMusicClockComponent::GetSongLengthBars() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657653)

<a id="sym-659330"></a>

## UMusicClockComponent::GetSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 374 · prototype

```
UE_API const ISongMapEvaluator & UMusicClockComponent::GetSongMaps() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657658)

<a id="sym-659331"></a>

## UMusicClockComponent::BP_AddTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 387 · prototype

```
FMusicTimerHandle UMusicClockComponent::BP_AddTimer(const FMusicTimeInterval & TimerInterval,TOptional<FMusicTimestamp> StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FOnMusicalTimerExecute TimerDelegate)
```

[Разбор связанной реализации](symbols-0658.md#sym-657661)

Комментарий исходника

```
Adds a musical timer.

@param TimerInterval  Interval configuration for the timer.
@param StartTime      Optional start time. If unset, the current musical
                      time (floored) is used.
@param Timebase       Timebase used to evaluate the timer.
@param bLooping       Whether the timer should loop.
@param TimerDelegate  Delegate executed when the timer fires.
```

<a id="sym-659332"></a>

## UMusicClockComponent::AddTimerNative

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 399 · prototype

```
UE_API FMusicTimerHandle UMusicClockComponent::AddTimerNative(const FMusicTimeInterval & TimerInterval,TOptional<FMusicTimestamp> StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FSimpleDelegate TimerDelegate)
```

[Разбор связанной реализации](symbols-0658.md#sym-657662)

Комментарий исходника

```
Adds a musical timer.

@param TimerInterval  Interval configuration for the timer.
@param StartTime      Optional start time. If unset, the current musical
                      time (floored) is used.
@param Timebase       Timebase used to evaluate the timer.
@param bLooping       Whether the timer should loop.
@param TimerDelegate  Delegate executed when the timer fires.
```

<a id="sym-659333"></a>

## UMusicClockComponent::RemoveTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 402 · prototype

```
UE_API void UMusicClockComponent::RemoveTimer(const FMusicTimerHandle & Handle)
```

[Разбор связанной реализации](symbols-0658.md#sym-657663)

<a id="sym-659334"></a>

## UMusicClockComponent::PauseTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 405 · prototype

```
UE_API void UMusicClockComponent::PauseTimer(const FMusicTimerHandle & Handle,bool bPause)
```

[Разбор связанной реализации](symbols-0658.md#sym-657664)

<a id="sym-659335"></a>

## UMusicClockComponent::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 408 · prototype

```
FMusicTimestamp UMusicClockComponent::Quantize(const FMusicTimestamp & Time,EMidiClockSubdivisionQuantization QuantizationInterval,EMidiFileQuantizeDirection InDirection) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657665)

<a id="sym-659336"></a>

## UMusicClockComponent::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 412 · prototype

```
UE_API FString UMusicClockComponent::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657659)

Комментарий исходника

```
A short string description of the clock, for debugging, like song name or animation name or whatever is driving it.
```

<a id="sym-659337"></a>

## UMusicClockComponent::SetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 415 · prototype

```
UE_API void UMusicClockComponent::SetDisplayName(FString Name)
```

[Разбор связанной реализации](symbols-0658.md#sym-657660)

Комментарий исходника

```
Sets the DisplayName. Will be used by GetDisplayName if set, otherwise falls back to drivers.
```

<a id="sym-659338"></a>

## UMusicClockComponent::SetDefaultTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 449 · prototype

```
UE_API void UMusicClockComponent::SetDefaultTempo(float TempoBpm)
```

[Разбор связанной реализации](symbols-0658.md#sym-657582)

Комментарий исходника

```
Set the default tempo, only call when there's no tempo map.
```

<a id="sym-659339"></a>

## UMusicClockComponent::SetDefaultTimeSignatureNum

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 451 · prototype

```
UE_API void UMusicClockComponent::SetDefaultTimeSignatureNum(int Num)
```

[Разбор связанной реализации](symbols-0658.md#sym-657583)

Комментарий исходника

```
Set the default time signature numerator, only call when there's no tempo map.
```

<a id="sym-659340"></a>

## UMusicClockComponent::SetDefaultTimeSignatureDenom

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 453 · prototype

```
UE_API void UMusicClockComponent::SetDefaultTimeSignatureDenom(int Denom)
```

[Разбор связанной реализации](symbols-0658.md#sym-657584)

Комментарий исходника

```
Set the default time signature denominator, only call when there's no tempo map.
```

<a id="sym-659341"></a>

## UMusicClockComponent::GetCurrentSmoothedAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 490 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::GetCurrentSmoothedAudioRenderSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657668)

Комментарий исходника

```
Getter functions for the Blueprint properties exposed above...
```

<a id="sym-659342"></a>

## UMusicClockComponent::GetPreviousSmoothedAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 493 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::GetPreviousSmoothedAudioRenderSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657669)

<a id="sym-659343"></a>

## UMusicClockComponent::GetCurrentVideoRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 496 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::GetCurrentVideoRenderSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657670)

<a id="sym-659344"></a>

## UMusicClockComponent::GetPreviousVideoRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 499 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::GetPreviousVideoRenderSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657671)

<a id="sym-659345"></a>

## UMusicClockComponent::GetCurrentPlayerExperiencedSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 502 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::GetCurrentPlayerExperiencedSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657672)

<a id="sym-659346"></a>

## UMusicClockComponent::GetPreviousPlayerExperiencedSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 505 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::GetPreviousPlayerExperiencedSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657673)

<a id="sym-659347"></a>

## UMusicClockComponent::GetCurrentRawAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 508 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::GetCurrentRawAudioRenderSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657674)

<a id="sym-659348"></a>

## UMusicClockComponent::MeasureSpanProgress

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 511 · prototype

```
UE_API float UMusicClockComponent::MeasureSpanProgress(const FMusicalTimeSpan & Span,ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657675)

<a id="sym-659349"></a>

## UMusicClockComponent::CreateMetasoundDrivenMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 514 · prototype

```
UE_API UMusicClockComponent * UMusicClockComponent::CreateMetasoundDrivenMusicClock(UObject * WorldContextObject,UAudioComponent * InAudioComponent,FName MetasoundOuputPinName="MIDI Clock",bool Start=true,bool bPersistAcrossLevelTransition=false)
```

[Разбор связанной реализации](symbols-0658.md#sym-657576)

<a id="sym-659350"></a>

## UMusicClockComponent::CreateWallClockDrivenMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 517 · prototype

```
UE_API UMusicClockComponent * UMusicClockComponent::CreateWallClockDrivenMusicClock(UObject * WorldContextObject,UMidiFile * WithTempoMap,bool Start=true,bool bPersistAcrossLevelTransition=false)
```

[Разбор связанной реализации](symbols-0658.md#sym-657577)

<a id="sym-659351"></a>

## UMusicClockComponent::CreateMusicClockWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 519 · prototype

```
UE_API UMusicClockComponent * UMusicClockComponent::CreateMusicClockWithSettings(UObject * WorldContextObject,TInstancedStruct<FMusicClockSettingsBase> MusicClockSettings,bool Start=true,bool bPersistAcrossLevelTransition=false)
```

[Разбор связанной реализации](symbols-0658.md#sym-657578)

<a id="sym-659352"></a>

## UMusicClockComponent::CreateMusicClockWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 522 · function

```
UMusicClockComponent * UMusicClockComponent::CreateMusicClockWithSettings(UObject * WorldContextObject,const MusicClockSettingsType & InMusicClockSettings,bool Start=true,bool bPersistAcrossLevelTransition=false)
```

AST · строки 522–525

```
524 Возвращает CreateMusicClockWithSettings(WorldContextObject, TInstancedStruct<FMusicClockSettingsBase>::Make(InMusicClockSettings), Start, bPersistAcrossLevelTransition)
```

<a id="sym-659353"></a>

## UMusicClockComponent::ConnectToMetasoundOnAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 528 · prototype

```
UE_API bool UMusicClockComponent::ConnectToMetasoundOnAudioComponent(UAudioComponent * InAudioComponent)
```

[Разбор связанной реализации](symbols-0658.md#sym-657579)

<a id="sym-659354"></a>

## UMusicClockComponent::ConnectToWallClockForMidi

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 531 · prototype

```
UE_API void UMusicClockComponent::ConnectToWallClockForMidi(UMidiFile * InTempoMap)
```

[Разбор связанной реализации](symbols-0658.md#sym-657580)

<a id="sym-659355"></a>

## UMusicClockComponent::ConnectToCustomClockWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 534 · prototype

```
UE_API void UMusicClockComponent::ConnectToCustomClockWithSettings(TInstancedStruct<FMusicClockSettingsBase> InMusicClockSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657581)

<a id="sym-659356"></a>

## UMusicClockComponent::ConnectToCustomClockWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 537 · function

```
void UMusicClockComponent::ConnectToCustomClockWithSettings(const MusicClockSettingsType & InMusicClockSettings)
```

AST · строки 537–540

```
539 Вызывает ConnectToCustomClockWithSettings(TInstancedStruct<FMusicClockSettingsBase>::Make(InMusicClockSettings))
```

<a id="sym-659357"></a>

## UMusicClockComponent::CalculateSongPosWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 542 · prototype

```
UE_API FMidiSongPos UMusicClockComponent::CalculateSongPosWithOffset(float MsOffset,ECalibratedMusicTimebase Timebase=ECalibratedMusicTimebase::VideoRenderTime) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657593)

<a id="sym-659358"></a>

## UMusicClockComponent::GetRawUnsmoothedAudioRenderPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 544 · prototype

```
UE_API const FMidiSongPos & UMusicClockComponent::GetRawUnsmoothedAudioRenderPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657594)

<a id="sym-659359"></a>

## UMusicClockComponent::GetPositionSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 547 · prototype

```
UE_API float UMusicClockComponent::GetPositionSeconds() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657682)

Комментарий исходника

```
vvv BEGIN  IMusicEnvironmentClockSource Implementation vvv
```

<a id="sym-659360"></a>

## UMusicClockComponent::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 548 · prototype

```
UE_API FMusicalTime UMusicClockComponent::GetPositionMusicalTime() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657683)

<a id="sym-659361"></a>

## UMusicClockComponent::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 549 · prototype

```
UE_API FMusicalTime UMusicClockComponent::GetPositionMusicalTime(const FMusicalTime & SourceSpaceOOffset) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657685)

<a id="sym-659362"></a>

## UMusicClockComponent::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 550 · prototype

```
UE_API int32 UMusicClockComponent::GetPositionAbsoluteTick() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657684)

<a id="sym-659363"></a>

## UMusicClockComponent::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 551 · prototype

```
UE_API int32 UMusicClockComponent::GetPositionAbsoluteTick(const FMusicalTime & SourceSpaceOffset) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657686)

<a id="sym-659364"></a>

## UMusicClockComponent::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 552 · prototype

```
UE_API FMusicalTime UMusicClockComponent::Quantize(const FMusicalTime & MusicalTime,int32 QuantizationInterval,UFrameBasedMusicMap::EQuantizeDirection Direction=UFrameBasedMusicMap::EQuantizeDirection::Nearest) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657687)

<a id="sym-659365"></a>

## UMusicClockComponent::CanAuditionInEditor

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 553 · function

```
bool UMusicClockComponent::CanAuditionInEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 553–553

```
553 Возвращает false
```

<a id="sym-659366"></a>

## UMusicClockComponent::HasValidClockDriver

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 556 · function

```
bool UMusicClockComponent::HasValidClockDriver() const
```

Возвращает результат ClockDriver.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает ClockDriver.IsValid()
```

<a id="sym-659367"></a>

## UMusicClockComponent::CreateMusicClockShared

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 576 · prototype

```
TNotNull<UMusicClockComponent * > UMusicClockComponent::CreateMusicClockShared(UObject * WorldContextObject,bool bPersistAcrossLevelTransition)
```

[Разбор связанной реализации](symbols-0658.md#sym-657575)

<a id="sym-659368"></a>

## UMusicClockComponent::CreateClockDriver

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 578 · prototype

```
UE_API void UMusicClockComponent::CreateClockDriver()
```

[Разбор связанной реализации](symbols-0658.md#sym-657586)

<a id="sym-659369"></a>

## UMusicClockComponent::BroadcastSongPosChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 579 · prototype

```
UE_API void UMusicClockComponent::BroadcastSongPosChanges(ECalibratedMusicTimebase Timebase)
```

[Разбор связанной реализации](symbols-0658.md#sym-657676)

<a id="sym-659370"></a>

## UMusicClockComponent::BroadcastSeekLoopDetections

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 580 · prototype

```
UE_API void UMusicClockComponent::BroadcastSeekLoopDetections(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657678)

<a id="sym-659371"></a>

## UMusicClockComponent::GetMusicTimeDiscontinuityEventInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 581 · prototype

```
UE_API const FMusicTimeDiscontinuityEvent * UMusicClockComponent::GetMusicTimeDiscontinuityEventInternal(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657677)

<a id="sym-659372"></a>

## UMusicClockComponent::MakeDefaultSongMap

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 582 · prototype

```
UE_API void UMusicClockComponent::MakeDefaultSongMap()
```

[Разбор связанной реализации](symbols-0658.md#sym-657679)

<a id="sym-659373"></a>

## UMusicClockComponent::ConnectToMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 583 · prototype

```
UE_API bool UMusicClockComponent::ConnectToMetasound()
```

[Разбор связанной реализации](symbols-0658.md#sym-657587)

<a id="sym-659374"></a>

## UMusicClockComponent::ConnectToWallClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 584 · prototype

```
UE_API void UMusicClockComponent::ConnectToWallClock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657590)

<a id="sym-659375"></a>

## UMusicClockComponent::ConnectToCustomClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 585 · prototype

```
UE_API void UMusicClockComponent::ConnectToCustomClock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657591)

<a id="sym-659376"></a>

## UMusicClockComponent::DisconnectFromClockDriver

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 586 · prototype

```
UE_API void UMusicClockComponent::DisconnectFromClockDriver()
```

[Разбор связанной реализации](symbols-0658.md#sym-657592)

<a id="sym-659377"></a>

## UMusicClockComponent::UpdateClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 588 · prototype

```
UE_API void UMusicClockComponent::UpdateClock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657585)

<a id="sym-659378"></a>

## UMusicClockComponent::GetCurrentSongPosInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 589 · prototype

```
UE_API const FMidiSongPos & UMusicClockComponent::GetCurrentSongPosInternal(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657680)

<a id="sym-659379"></a>

## UMusicClockComponent::GetPreviousSongPosInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockComponent.h, строка 590 · prototype

```
UE_API const FMidiSongPos & UMusicClockComponent::GetPreviousSongPosInternal(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657681)

<a id="sym-659380"></a>

## FMusicClockDriverBase::FMusicClockDriverBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 18 · prototype

```
UE_API FMusicClockDriverBase::FMusicClockDriverBase(UObject * WorldContextObject,const FMusicClockSettingsBase & Settings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657690)

<a id="sym-659381"></a>

## FMusicClockDriverBase::~FMusicClockDriverBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 19 · prototype

```
UE_API FMusicClockDriverBase::~FMusicClockDriverBase()
```

[Разбор связанной реализации](symbols-0658.md#sym-657691)

<a id="sym-659382"></a>

## FMusicClockDriverBase::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 21 · prototype

```
TOptional<FVector> FMusicClockDriverBase::TryGetAudioSourceLocation() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659383"></a>

## FMusicClockDriverBase::UpdateClockForGameFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 23 · prototype

```
UE_API void FMusicClockDriverBase::UpdateClockForGameFrame()
```

[Разбор связанной реализации](symbols-0658.md#sym-657704)

<a id="sym-659384"></a>

## FMusicClockDriverBase::CalculateSongPosWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 25 · prototype

```
UE_API bool FMusicClockDriverBase::CalculateSongPosWithOffset(float MsOffset,ECalibratedMusicTimebase Timebase,FMidiSongPos & OutResult) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657692)

<a id="sym-659385"></a>

## FMusicClockDriverBase::GetWallClockTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 27 · prototype

```
UE_API double FMusicClockDriverBase::GetWallClockTime() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657693)

<a id="sym-659386"></a>

## FMusicClockDriverBase::GetState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 29 · function

```
EMusicClockState FMusicClockDriverBase::GetState() const
```

AST · строки 29–29

```
29 Возвращает MusicClockState
```

<a id="sym-659387"></a>

## FMusicClockDriverBase::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 30 · prototype

```
UE_API const FMidiSongPos & FMusicClockDriverBase::GetCurrentSongPos(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657694)

<a id="sym-659388"></a>

## FMusicClockDriverBase::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 31 · prototype

```
UE_API const FMidiSongPos & FMusicClockDriverBase::GetPreviousSongPos(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657695)

<a id="sym-659389"></a>

## FMusicClockDriverBase::GetDeltaBarF

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 32 · prototype

```
UE_API float FMusicClockDriverBase::GetDeltaBarF(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657696)

<a id="sym-659390"></a>

## FMusicClockDriverBase::GetDeltaBeatF

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 33 · prototype

```
UE_API float FMusicClockDriverBase::GetDeltaBeatF(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657697)

<a id="sym-659391"></a>

## FMusicClockDriverBase::GetCurrentSmoothedAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 35 · function

```
const FMidiSongPos & FMusicClockDriverBase::GetCurrentSmoothedAudioRenderSongPos() const
```

Границы Ctags · строки 35–35

```
35 Возвращает CurrentSongPos[(int32)ECalibratedMusicTimebase::AudioRenderTime]
```

<a id="sym-659392"></a>

## FMusicClockDriverBase::GetCurrentPlayerExperiencedSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 36 · function

```
const FMidiSongPos & FMusicClockDriverBase::GetCurrentPlayerExperiencedSongPos() const
```

Границы Ctags · строки 36–36

```
36 Возвращает CurrentSongPos[(int32)ECalibratedMusicTimebase::ExperiencedTime]
```

<a id="sym-659393"></a>

## FMusicClockDriverBase::GetCurrentVideoRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 37 · function

```
const FMidiSongPos & FMusicClockDriverBase::GetCurrentVideoRenderSongPos() const
```

Границы Ctags · строки 37–37

```
37 Возвращает CurrentSongPos[(int32)ECalibratedMusicTimebase::VideoRenderTime]
```

<a id="sym-659394"></a>

## FMusicClockDriverBase::GetCurrentRawAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 38 · function

```
const FMidiSongPos & FMusicClockDriverBase::GetCurrentRawAudioRenderSongPos() const
```

Границы Ctags · строки 38–38

```
38 Возвращает CurrentSongPos[(int32)ECalibratedMusicTimebase::RawAudioRenderTime]
```

<a id="sym-659395"></a>

## FMusicClockDriverBase::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 40 · prototype

```
UE_API void FMusicClockDriverBase::Start()
```

[Разбор связанной реализации](symbols-0658.md#sym-657698)

<a id="sym-659396"></a>

## FMusicClockDriverBase::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 41 · prototype

```
UE_API void FMusicClockDriverBase::Pause()
```

[Разбор связанной реализации](symbols-0658.md#sym-657700)

<a id="sym-659397"></a>

## FMusicClockDriverBase::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 42 · prototype

```
UE_API void FMusicClockDriverBase::Continue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657699)

<a id="sym-659398"></a>

## FMusicClockDriverBase::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 43 · prototype

```
UE_API void FMusicClockDriverBase::Stop()
```

[Разбор связанной реализации](symbols-0658.md#sym-657701)

<a id="sym-659399"></a>

## FMusicClockDriverBase::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 45 · prototype

```
const ISongMapEvaluator * FMusicClockDriverBase::GetCurrentSongMapEvaluator() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659400"></a>

## FMusicClockDriverBase::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 47 · prototype

```
bool FMusicClockDriverBase::LoopedThisFrame(ECalibratedMusicTimebase Timebase) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659401"></a>

## FMusicClockDriverBase::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 48 · prototype

```
bool FMusicClockDriverBase::SeekedThisFrame(ECalibratedMusicTimebase Timebase) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659402"></a>

## FMusicClockDriverBase::Disconnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 50 · prototype

```
void FMusicClockDriverBase::Disconnect()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659403"></a>

## FMusicClockDriverBase::UpdateMusicPlaybackRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 52 · prototype

```
UE_API void FMusicClockDriverBase::UpdateMusicPlaybackRate(float InTempo,float InClockAdvanceRate,int32 InTimeSigNum,int32 InTimeSigDenom)
```

[Разбор связанной реализации](symbols-0658.md#sym-657702)

<a id="sym-659404"></a>

## FMusicClockDriverBase::GetBeatsPerMinute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 55 · prototype

```
UE_API float FMusicClockDriverBase::GetBeatsPerMinute() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657703)

Комментарий исходника

```
This returns our BeatsPerMinute which is our true beats, not quarter notes.
```

<a id="sym-659405"></a>

## FMusicClockDriverBase::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 59 · prototype

```
FString FMusicClockDriverBase::GetDisplayName() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659406"></a>

## FMusicClockDriverBase::OnStart

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 82 · prototype

```
void FMusicClockDriverBase::OnStart()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659407"></a>

## FMusicClockDriverBase::OnPause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 83 · prototype

```
void FMusicClockDriverBase::OnPause()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659408"></a>

## FMusicClockDriverBase::OnContinue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 84 · prototype

```
void FMusicClockDriverBase::OnContinue()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659409"></a>

## FMusicClockDriverBase::OnStop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 85 · prototype

```
void FMusicClockDriverBase::OnStop()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659410"></a>

## FMusicClockDriverBase::GetArrayIndexForTimebase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 87 · prototype

```
UE_API int32 FMusicClockDriverBase::GetArrayIndexForTimebase(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657705)

<a id="sym-659411"></a>

## FMusicClockDriverBase::SetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 89 · prototype

```
UE_API void FMusicClockDriverBase::SetCurrentSongPos(ECalibratedMusicTimebase Timebase,const FMidiSongPos & InSongPos)
```

[Разбор связанной реализации](symbols-0658.md#sym-657706)

<a id="sym-659412"></a>

## FMusicClockDriverBase::SetCurrentSongPosByTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 90 · prototype

```
UE_API void FMusicClockDriverBase::SetCurrentSongPosByTime(ECalibratedMusicTimebase Timebase,float InElapsedMs,const ISongMapEvaluator & Map)
```

[Разбор связанной реализации](symbols-0658.md#sym-657707)

<a id="sym-659413"></a>

## FMusicClockDriverBase::SetCurrentSongPosByTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 91 · prototype

```
UE_API void FMusicClockDriverBase::SetCurrentSongPosByTick(ECalibratedMusicTimebase Timebase,float InTick,const ISongMapEvaluator & Map)
```

[Разбор связанной реализации](symbols-0658.md#sym-657708)

<a id="sym-659414"></a>

## FMusicClockDriverBase::ResetDefaultSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 95 · prototype

```
UE_API void FMusicClockDriverBase::ResetDefaultSongMaps(float DefaultTempo,int32 DefaultTimeSigNum,int32 DefaultTimeSigDenom)
```

[Разбор связанной реализации](symbols-0658.md#sym-657688)

<a id="sym-659415"></a>

## FMusicClockDriverBase::RefreshCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 96 · prototype

```
bool FMusicClockDriverBase::RefreshCurrentSongPos()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659416"></a>

## FMusicClockDriverBase::UpdateBeatsAndBarsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockDriverBase.h, строка 97 · prototype

```
UE_API void FMusicClockDriverBase::UpdateBeatsAndBarsPerSecond()
```

[Разбор связанной реализации](symbols-0658.md#sym-657689)

<a id="sym-659417"></a>

## FMusicClockSettingsBase::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockTypes.h, строка 26 · function

```
TSharedPtr<FMusicClockDriverBase> FMusicClockSettingsBase::MakeInstance(UObject * WorldContextObj) const
```

AST · строки 26–30

```
28 Вызывает unimplemented()
29 Возвращает nullptr
```

<a id="sym-659418"></a>

## FMusicClockSettingsBase::~FMusicClockSettingsBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockTypes.h, строка 32 · prototype

```
FMusicClockSettingsBase::~FMusicClockSettingsBase()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659419"></a>

## FWallClockMusicClockSettings::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockTypes.h, строка 43 · prototype

```
TSharedPtr<FMusicClockDriverBase> FWallClockMusicClockSettings::MakeInstance(UObject * WorldContextObj) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657709)

<a id="sym-659420"></a>

## FMetasoundMusicClockSettings::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicClockTypes.h, строка 57 · prototype

```
TSharedPtr<FMusicClockDriverBase> FMetasoundMusicClockSettings::MakeInstance(UObject * WorldContextObj) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657710)

<a id="sym-659421"></a>

## UMusicTempometerComponent::UMusicTempometerComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 26 · prototype

```
UE_API UMusicTempometerComponent::UMusicTempometerComponent()
```

[Разбор связанной реализации](symbols-0658.md#sym-657711)

<a id="sym-659422"></a>

## UMusicTempometerComponent::GetSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 104 · function

```
const FMidiSongPos & UMusicTempometerComponent::GetSongPos() const
```

Границы Ctags · строки 104–108

```
106 Вызывает UpdateCachedSongPosIfNeeded()
107 Возвращает SongPos
```

<a id="sym-659423"></a>

## UMusicTempometerComponent::GetPreviousFrameSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 114 · function

```
const FMidiSongPos & UMusicTempometerComponent::GetPreviousFrameSongPos() const
```

Границы Ctags · строки 114–118

```
116 Вызывает UpdateCachedSongPosIfNeeded()
117 Возвращает PreviousFrameSongPos
```

<a id="sym-659424"></a>

## UMusicTempometerComponent::GetSecondsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 126 · function

```
float UMusicTempometerComponent::GetSecondsIncludingCountIn() const
```

AST · строки 126–130

```
128 Вызывает UpdateCachedSongPosIfNeeded()
129 Возвращает SongPos.SecondsIncludingCountIn
```

<a id="sym-659425"></a>

## UMusicTempometerComponent::GetBarsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 138 · function

```
float UMusicTempometerComponent::GetBarsIncludingCountIn() const
```

AST · строки 138–142

```
140 Вызывает UpdateCachedSongPosIfNeeded()
141 Возвращает SongPos.BarsIncludingCountIn
```

<a id="sym-659426"></a>

## UMusicTempometerComponent::GetBeatsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 150 · function

```
float UMusicTempometerComponent::GetBeatsIncludingCountIn() const
```

AST · строки 150–154

```
152 Вызывает UpdateCachedSongPosIfNeeded()
153 Возвращает SongPos.BeatsIncludingCountIn
```

<a id="sym-659427"></a>

## UMusicTempometerComponent::GetSecondsFromBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 161 · function

```
float UMusicTempometerComponent::GetSecondsFromBarOne() const
```

AST · строки 161–165

```
163 Вызывает UpdateCachedSongPosIfNeeded()
164 Возвращает SongPos.SecondsFromBarOne
```

<a id="sym-659428"></a>

## UMusicTempometerComponent::GetTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 174 · function

```
FMusicTimestamp UMusicTempometerComponent::GetTimestamp() const
```

AST · строки 174–178

```
176 Вызывает UpdateCachedSongPosIfNeeded()
177 Возвращает SongPos.Timestamp
```

<a id="sym-659429"></a>

## UMusicTempometerComponent::GetBarProgress

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 184 · function

```
float UMusicTempometerComponent::GetBarProgress() const
```

AST · строки 184–188

```
186 Вызывает UpdateCachedSongPosIfNeeded()
187 Возвращает FMath::Fractional(SongPos.BarsIncludingCountIn)
```

<a id="sym-659430"></a>

## UMusicTempometerComponent::GetBeatProgress

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 194 · function

```
float UMusicTempometerComponent::GetBeatProgress() const
```

AST · строки 194–198

```
196 Вызывает UpdateCachedSongPosIfNeeded()
197 Возвращает FMath::Fractional(SongPos.BeatsIncludingCountIn)
```

<a id="sym-659431"></a>

## UMusicTempometerComponent::GetTimeSignatureNumerator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 204 · function

```
float UMusicTempometerComponent::GetTimeSignatureNumerator() const
```

AST · строки 204–208

```
206 Вызывает UpdateCachedSongPosIfNeeded()
207 Возвращает SongPos.TimeSigNumerator
```

<a id="sym-659432"></a>

## UMusicTempometerComponent::GetTimeSignatureDenominator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 214 · function

```
float UMusicTempometerComponent::GetTimeSignatureDenominator() const
```

AST · строки 214–218

```
216 Вызывает UpdateCachedSongPosIfNeeded()
217 Возвращает SongPos.TimeSigDenominator
```

<a id="sym-659433"></a>

## UMusicTempometerComponent::GetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 224 · function

```
float UMusicTempometerComponent::GetTempo() const
```

AST · строки 224–228

```
226 Вызывает UpdateCachedSongPosIfNeeded()
227 Возвращает SongPos.Tempo
```

<a id="sym-659434"></a>

## UMusicTempometerComponent::SetMaterialParameterCollection

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 235 · function

```
void UMusicTempometerComponent::SetMaterialParameterCollection(UMaterialParameterCollection * InMaterialParameterCollection)
```

AST · строки 235–240

```
237 Объявляет — FScopeLock lock(&SongPosUpdateMutex);
238 Записывает в MaterialParameterCollection значение InMaterialParameterCollection
239 Вызывает SetComponentTickEnabledAsync(MaterialParameterCollection != nullptr)
```

<a id="sym-659435"></a>

## UMusicTempometerComponent::GetMaterialParameterCollection

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 243 · function

```
UMaterialParameterCollection * UMusicTempometerComponent::GetMaterialParameterCollection() const
```

AST · строки 243–247

```
245 Объявляет — FScopeLock lock(&SongPosUpdateMutex);
246 Возвращает MaterialParameterCollection
```

<a id="sym-659436"></a>

## UMusicTempometerComponent::SetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 253 · function

```
void UMusicTempometerComponent::SetClock(UMusicClockComponent * InClockComponent)
```

AST · строки 253–257

```
255 Объявляет — FScopeLock lock(&SongPosUpdateMutex);
256 Записывает в MusicClock значение MoveTemp(InClockComponent)
```

<a id="sym-659437"></a>

## UMusicTempometerComponent::SetClockFromActor

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 264 · function

```
void UMusicTempometerComponent::SetClockFromActor(AActor * Actor)
```

AST · строки 264–268

```
266 Объявляет — FScopeLock lock(&SongPosUpdateMutex);
267 Записывает в MusicClock значение FindClock(Actor)
```

<a id="sym-659438"></a>

## UMusicTempometerComponent::GetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 271 · function

```
const UMusicClockComponent * UMusicTempometerComponent::GetClock() const
```

AST · строки 271–275

```
273 Объявляет — FScopeLock lock(&SongPosUpdateMutex);
274 Возвращает GetClockNoMutex()
```

<a id="sym-659439"></a>

## UMusicTempometerComponent::PostLoad

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 278 · prototype

```
UE_API void UMusicTempometerComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0658.md#sym-657712)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-659440"></a>

## UMusicTempometerComponent::TickComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 279 · prototype

```
UE_API void UMusicTempometerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0658.md#sym-657713)

<a id="sym-659441"></a>

## UMusicTempometerComponent::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 281 · prototype

```
UE_API void UMusicTempometerComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0658.md#sym-657714)

<a id="sym-659442"></a>

## UMusicTempometerComponent::FindClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 286 · prototype

```
UE_API UMusicClockComponent * UMusicTempometerComponent::FindClock(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657717)

<a id="sym-659443"></a>

## UMusicTempometerComponent::SetOwnerClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 287 · prototype

```
UE_API void UMusicTempometerComponent::SetOwnerClock() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657718)

<a id="sym-659444"></a>

## UMusicTempometerComponent::GetClockNoMutex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 290 · function

```
const UMusicClockComponent * UMusicTempometerComponent::GetClockNoMutex() const
```

AST · строки 290–297

```
292 Если (!IsValid(MusicClock.Get()))
294   Вызывает SetOwnerClock()
296 Возвращает MusicClock
```

<a id="sym-659445"></a>

## UMusicTempometerComponent::GetMutableClockNoMutex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 299 · function

```
UMusicClockComponent * UMusicTempometerComponent::GetMutableClockNoMutex() const
```

AST · строки 299–306

```
301 Если (!IsValid(MusicClock.Get()))
303   Вызывает SetOwnerClock()
305 Возвращает MusicClock
```

<a id="sym-659446"></a>

## UMusicTempometerComponent::UpdateCachedSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 308 · prototype

```
UE_API void UMusicTempometerComponent::UpdateCachedSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657715)

<a id="sym-659447"></a>

## UMusicTempometerComponent::UpdateCachedSongPosIfNeeded

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTempometerComponent.h, строка 309 · prototype

```
UE_API void UMusicTempometerComponent::UpdateCachedSongPosIfNeeded() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657716)

<a id="sym-659448"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMusicTimer,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-659449"></a>

## FMusicTimer::FMusicTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 17 · prototype

```
UE_API FMusicTimer::FMusicTimer(uint64 InUniqueIdentifier,const FMusicTimeInterval & InTimeInterval,const FMusicTimestamp & InStartTime,ECalibratedMusicTimebase InTimebase,bool InbLooping,FSimpleDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0658.md#sym-657720)

<a id="sym-659450"></a>

## FMusicTimer::GetTimebase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 19 · function

```
ECalibratedMusicTimebase FMusicTimer::GetTimebase() const
```

AST · строки 19–19

```
19 Возвращает Timebase
```

<a id="sym-659451"></a>

## FMusicTimer::GetUniqueIdentifier

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 20 · prototype

```
uint64 FMusicTimer::GetUniqueIdentifier() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657721)

<a id="sym-659452"></a>

## FMusicTimer::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 22 · function

```
bool FMusicTimer::IsLooping() const
```

AST · строки 22–22

```
22 Возвращает bLooping
```

<a id="sym-659453"></a>

## FMusicTimer::IsPaused

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 23 · function

```
bool FMusicTimer::IsPaused() const
```

Возвращает результат PausedTime.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает PausedTime.IsSet()
```

<a id="sym-659454"></a>

## FMusicTimer::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 26 · prototype

```
bool FMusicTimer::Update(const FMusicTimestamp & CurrentMusicalTimestamp,const FTimeSignature & TimeSignature)
```

[Разбор связанной реализации](symbols-0658.md#sym-657723)

Комментарий исходника

```
Returns whether or not the timer is finished
```

<a id="sym-659455"></a>

## FMusicTimer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimer.h, строка 27 · prototype

```
void FMusicTimer::Reset()
```

[Разбор связанной реализации](symbols-0658.md#sym-657722)

<a id="sym-659456"></a>

## FMusicTimerHandle::FMusicTimerHandle

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerHandle.h, строка 18 · prototype

```
UE_API FMusicTimerHandle::FMusicTimerHandle(uint64 InHandle=0)
```

[Разбор связанной реализации](symbols-0658.md#sym-657724)

<a id="sym-659457"></a>

## FMusicTimerHandle::IsValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerHandle.h, строка 20 · prototype

```
UE_API bool FMusicTimerHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657725)

<a id="sym-659458"></a>

## FMusicTimerHandle::Invalidate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerHandle.h, строка 21 · prototype

```
UE_API void FMusicTimerHandle::Invalidate()
```

[Разбор связанной реализации](symbols-0658.md#sym-657726)

<a id="sym-659459"></a>

## FMusicTimerHandle::ToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerHandle.h, строка 23 · prototype

```
UE_API FString FMusicTimerHandle::ToString() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657729)

<a id="sym-659460"></a>

## FMusicTimerHandle::GetUniqueIdentifier

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerHandle.h, строка 24 · prototype

```
UE_API uint64 FMusicTimerHandle::GetUniqueIdentifier() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657730)

<a id="sym-659461"></a>

## FMusicTimerHandle::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerHandle.h, строка 27 · prototype

```
bool FMusicTimerHandle::operator ==(const FMusicTimerHandle & Other) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657727)

<a id="sym-659462"></a>

## FMusicTimerHandle::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerHandle.h, строка 28 · prototype

```
bool FMusicTimerHandle::operator !=(const FMusicTimerHandle & Other) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657728)

<a id="sym-659463"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMusicTimerManager,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-659464"></a>

## DECLARE_DYNAMIC_DELEGATE

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 13 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FOnMusicalTimerExecute)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMusicalTimerExecute). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-659465"></a>

## UMusicTimerManager::UpdateForGameFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 29 · prototype

```
void UMusicTimerManager::UpdateForGameFrame(const TStaticArray<FMidiSongPos,(int32)ECalibratedMusicTimebase::Count> & CurrentSongPositions)
```

[Разбор связанной реализации](symbols-0658.md#sym-657736)

Комментарий исходника

```
We need the MidiSongPosition in each calibrated time, because each timer can be operating on their own timebase.
```

<a id="sym-659466"></a>

## UMusicTimerManager::BP_AddTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 41 · prototype

```
FMusicTimerHandle UMusicTimerManager::BP_AddTimer(const FMusicTimeInterval & TimerInterval,FMusicTimestamp StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FOnMusicalTimerExecute TimerDelegate)
```

[Разбор связанной реализации](symbols-0658.md#sym-657733)

Комментарий исходника

```
Adds a musical timer.

@param TimerInterval  Interval configuration for the timer.
@param StartTime      Start time. You can use the Quantize function below to snap to interval boundaries.
@param Timebase       Timebase used to evaluate the timer.
@param bLooping       Whether the timer should loop.
@param TimerDelegate  Delegate executed when the timer fires.
```

<a id="sym-659467"></a>

## UMusicTimerManager::AddTimerNative

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 52 · prototype

```
UE_API FMusicTimerHandle UMusicTimerManager::AddTimerNative(const FMusicTimeInterval & TimerInterval,FMusicTimestamp StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FSimpleDelegate TimerDelegate)
```

[Разбор связанной реализации](symbols-0658.md#sym-657735)

Комментарий исходника

```
Adds a musical timer.

@param TimerInterval  Interval configuration for the timer.
@param StartTime      Start time. You can use the Quantize function below to snap to interval boundaries.
@param Timebase       Timebase used to evaluate the timer.
@param bLooping       Whether the timer should loop.
@param TimerDelegate  Delegate executed when the timer fires.
```

<a id="sym-659468"></a>

## UMusicTimerManager::RemoveTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 55 · prototype

```
UE_API void UMusicTimerManager::RemoveTimer(const FMusicTimerHandle & Handle)
```

[Разбор связанной реализации](symbols-0658.md#sym-657737)

<a id="sym-659469"></a>

## UMusicTimerManager::PauseTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 58 · prototype

```
UE_API void UMusicTimerManager::PauseTimer(const FMusicTimerHandle & Handle,bool bPause)
```

[Разбор связанной реализации](symbols-0658.md#sym-657739)

<a id="sym-659470"></a>

## UMusicTimerManager::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 61 · prototype

```
FMusicTimestamp UMusicTimerManager::Quantize(const UMusicClockComponent * MusicClock,const FMusicTimestamp & Time,EMidiClockSubdivisionQuantization QuantizationInterval,EMidiFileQuantizeDirection InDirection) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657741)

<a id="sym-659471"></a>

## UMusicTimerManager::GetUniqueTimerId

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Components/MusicTimerManager.h, строка 63 · function

```
uint64 UMusicTimerManager::GetUniqueTimerId()
```

AST · строки 63–63

```
63 Возвращает ++NextTimerId
```

<a id="sym-659472"></a>

## UHarmonixMetasoundMusicAsset::AssetIsMissingHarmoixMusicInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMetasoundMusicAsset.h, строка 38 · prototype

```
UE_API bool UHarmonixMetasoundMusicAsset::AssetIsMissingHarmoixMusicInterface(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0658.md#sym-657768)

<a id="sym-659473"></a>

## UHarmonixMetasoundMusicAsset::GetMetaSoundSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMetasoundMusicAsset.h, строка 41 · function

```
UMetaSoundSource * UHarmonixMetasoundMusicAsset::GetMetaSoundSource()
```

AST · строки 41–41

```
41 Возвращает MetaSoundSource
```

<a id="sym-659474"></a>

## UHarmonixMusicAsset::GetMetaSoundSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicAsset.h, строка 36 · function

```
UMetaSoundSource * UHarmonixMusicAsset::GetMetaSoundSource()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-659475"></a>

## UHarmonixMusicAsset::CreateFrameBasedMusicMap

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicAsset.h, строка 40 · prototype

```
UE_API void UHarmonixMusicAsset::CreateFrameBasedMusicMap(UFrameBasedMusicMap * Map) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657769)

<a id="sym-659476"></a>

## UHarmonixMusicAsset::GatherMarkers

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicAsset.h, строка 41 · prototype

```
UE_API FMarkerProviderResults UHarmonixMusicAsset::GatherMarkers(const UFrameBasedMusicMap * Map) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657770)

<a id="sym-659477"></a>

## UHarmonixMusicAsset::PrepareToPlay_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicAsset.h, строка 43 · prototype

```
UE_API FMusicHandle UHarmonixMusicAsset::PrepareToPlay_Internal(UObject * PlaybackContext,UAudioComponent * OnComponennt=nullptr,float FromSeconds=0.0f,bool IsAudition=false)
```

[Разбор связанной реализации](symbols-0658.md#sym-657771)

<a id="sym-659478"></a>

## UHarmonixMusicAsset::Play_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicAsset.h, строка 44 · prototype

```
UE_API FMusicHandle UHarmonixMusicAsset::Play_Internal(UObject * PlaybackContext,UAudioComponent * OnComponennt=nullptr,float FromSeconds=0.0f,bool IsAudition=false)
```

[Разбор связанной реализации](symbols-0658.md#sym-657772)

<a id="sym-659479"></a>

## UHarmonixMusicHandle::Instantiate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 36 · prototype

```
UE_API UHarmonixMusicHandle * UHarmonixMusicHandle::Instantiate(UHarmonixMusicAsset * Asset,UObject * PlaybackContext,UAudioComponent * OnComponent,float FromSeconds=0.0f,bool bIsAudition=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-659480"></a>

## UHarmonixMusicHandle::IsValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 38 · prototype

```
UE_API bool UHarmonixMusicHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657774)

<a id="sym-659481"></a>

## UHarmonixMusicHandle::Tick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 39 · prototype

```
UE_API void UHarmonixMusicHandle::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0658.md#sym-657776)

<a id="sym-659482"></a>

## UHarmonixMusicHandle::Play

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 42 · prototype

```
UE_API bool UHarmonixMusicHandle::Play(float FromSeconds=0.0f)
```

[Разбор связанной реализации](symbols-0658.md#sym-657775)

Комментарий исходника

```
** Transport
```

<a id="sym-659483"></a>

## UHarmonixMusicHandle::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 43 · prototype

```
UE_API void UHarmonixMusicHandle::Pause()
```

[Разбор связанной реализации](symbols-0658.md#sym-657777)

<a id="sym-659484"></a>

## UHarmonixMusicHandle::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 44 · prototype

```
UE_API void UHarmonixMusicHandle::Continue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657778)

<a id="sym-659485"></a>

## UHarmonixMusicHandle::Stop_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 46 · prototype

```
UE_API void UHarmonixMusicHandle::Stop_Internal()
```

[Разбор связанной реализации](symbols-0658.md#sym-657779)

<a id="sym-659486"></a>

## UHarmonixMusicHandle::Kill_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 47 · prototype

```
UE_API void UHarmonixMusicHandle::Kill_Internal()
```

[Разбор связанной реализации](symbols-0658.md#sym-657780)

<a id="sym-659487"></a>

## UHarmonixMusicHandle::IsUsingAsset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 50 · prototype

```
UE_API bool UHarmonixMusicHandle::IsUsingAsset(const UObject * Asset) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657781)

<a id="sym-659488"></a>

## UHarmonixMusicHandle::GetMusicClockSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixMusicHandle.h, строка 52 · prototype

```
UE_API TScriptInterface<IMusicEnvironmentClockSource> UHarmonixMusicHandle::GetMusicClockSource()
```

[Разбор связанной реализации](symbols-0658.md#sym-657782)

<a id="sym-659489"></a>

## UHarmonixWaveMusicAsset::GetSongLengthSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.h, строка 33 · prototype

```
UE_API float UHarmonixWaveMusicAsset::GetSongLengthSeconds() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657790)

<a id="sym-659490"></a>

## UHarmonixWaveMusicAsset::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.h, строка 36 · prototype

```
UE_API void UHarmonixWaveMusicAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0658.md#sym-657791)

<a id="sym-659491"></a>

## UHarmonixWaveMusicAsset::GetMetaSoundSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.h, строка 40 · prototype

```
UE_API UMetaSoundSource * UHarmonixWaveMusicAsset::GetMetaSoundSource()
```

[Разбор связанной реализации](symbols-0658.md#sym-657792)

<a id="sym-659492"></a>

## HarmonixMetasound::FMidiAsset::FMidiAsset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 21 · prototype

```
HarmonixMetasound::FMidiAsset::FMidiAsset()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659493"></a>

## HarmonixMetasound::FMidiAsset::FMidiAsset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 22 · prototype

```
HarmonixMetasound::FMidiAsset::FMidiAsset(const FMidiAsset &)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659494"></a>

## HarmonixMetasound::FMidiAsset::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 23 · prototype

```
FMidiAsset & HarmonixMetasound::FMidiAsset::operator =(const FMidiAsset & Other)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-659495"></a>

## HarmonixMetasound::FMidiAsset::FMidiAsset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 25 · prototype

```
UE_API HarmonixMetasound::FMidiAsset::FMidiAsset(const TSharedPtr<Audio::IProxyData> & InInitData)
```

[Разбор связанной реализации](symbols-0658.md#sym-657793)

<a id="sym-659496"></a>

## HarmonixMetasound::FMidiAsset::IsMidiValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 27 · prototype

```
UE_API bool HarmonixMetasound::FMidiAsset::IsMidiValid() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657794)

<a id="sym-659497"></a>

## HarmonixMetasound::FMidiAsset::GetMidiProxy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 29 · function

```
const FMidiFileProxyPtr & HarmonixMetasound::FMidiAsset::GetMidiProxy() const
```

Границы Ctags · строки 29–32

```
31 Возвращает MidiFileProxy
```

<a id="sym-659498"></a>

## HarmonixMetasound::FMidiAsset::operator ->

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 34 · function

```
const FMidiFileProxy * HarmonixMetasound::FMidiAsset::operator ->() const
```

Возвращает результат MidiFileProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MidiFileProxy.Get()
```

<a id="sym-659499"></a>

## HarmonixMetasound::FMidiAsset::operator ->

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiAsset.h, строка 39 · function

```
FMidiFileProxy * HarmonixMetasound::FMidiAsset::operator ->()
```

Возвращает результат MidiFileProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MidiFileProxy.Get()
```

<a id="sym-659500"></a>

## HarmonixMetasound::FMidiClock::FMidiClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 46 · prototype

```
UE_API HarmonixMetasound::FMidiClock::FMidiClock(const Metasound::FOperatorSettings & InSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-659501"></a>

## HarmonixMetasound::FMidiClock::FMidiClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 47 · prototype

```
UE_API HarmonixMetasound::FMidiClock::FMidiClock(const FMidiClock & Other)
```

[Разбор связанной реализации](symbols-0658.md#sym-657797)

<a id="sym-659502"></a>

## HarmonixMetasound::FMidiClock::~FMidiClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 48 · prototype

```
UE_API HarmonixMetasound::FMidiClock::~FMidiClock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657798)

<a id="sym-659503"></a>

## HarmonixMetasound::FMidiClock::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 49 · prototype

```
UE_API FMidiClock & HarmonixMetasound::FMidiClock::operator =(const FMidiClock & Other)
```

[Разбор связанной реализации](symbols-0658.md#sym-657799)

<a id="sym-659504"></a>

## HarmonixMetasound::FMidiClock::AttachToSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 51 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AttachToSongMapEvaluator(TSharedPtr<ISongMapEvaluator> SongMaps,bool ResetToStart=true)
```

[Разбор связанной реализации](symbols-0658.md#sym-657800)

<a id="sym-659505"></a>

## HarmonixMetasound::FMidiClock::SongMapsChanged

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 52 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SongMapsChanged()
```

[Разбор связанной реализации](symbols-0658.md#sym-657801)

<a id="sym-659506"></a>

## HarmonixMetasound::FMidiClock::DetachFromSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 53 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::DetachFromSongMaps()
```

[Разбор связанной реализации](symbols-0658.md#sym-657802)

<a id="sym-659507"></a>

## HarmonixMetasound::FMidiClock::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 54 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::Reset(const Metasound::FOperatorSettings & InSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-659508"></a>

## HarmonixMetasound::FMidiClock::GetSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 56 · function

```
const ISongMapEvaluator & HarmonixMetasound::FMidiClock::GetSongMapEvaluator() const
```

Границы Ctags · строки 56–56

```
56 Возвращает *SongMapEvaluator
```

<a id="sym-659509"></a>

## HarmonixMetasound::FMidiClock::SetDrivingClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 58 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SetDrivingClock(FConstSharedMidiClockPtr NewExternalClockDriver)
```

[Разбор связанной реализации](symbols-0658.md#sym-657804)

<a id="sym-659510"></a>

## HarmonixMetasound::FMidiClock::GetDrivingClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 59 · function

```
FConstSharedMidiClockPtr HarmonixMetasound::FMidiClock::GetDrivingClock() const
```

AST · строки 59–59

```
59 Возвращает ExternalClockDriver
```

<a id="sym-659511"></a>

## HarmonixMetasound::FMidiClock::PrepareBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 61 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::PrepareBlock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657805)

<a id="sym-659512"></a>

## HarmonixMetasound::FMidiClock::SetTransportState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 63 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SetTransportState(int32 BlockFrameIndex,EMusicPlayerTransportState TransportState)
```

[Разбор связанной реализации](symbols-0658.md#sym-657806)

<a id="sym-659513"></a>

## HarmonixMetasound::FMidiClock::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 64 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SetSpeed(int32 BlockFrameIndex,float Speed)
```

[Разбор связанной реализации](symbols-0658.md#sym-657807)

<a id="sym-659514"></a>

## HarmonixMetasound::FMidiClock::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 65 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SetTempo(int32 BlockFrameIndex,int32 Tick,float Bpm,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657808)

<a id="sym-659515"></a>

## HarmonixMetasound::FMidiClock::SetTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 66 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SetTimeSignature(int32 BlockFrameIndex,int32 Tick,const FTimeSignature & TimeSignature,int32 TempoMapTick)
```

Реализация для этой записи пока не установлена.

<a id="sym-659516"></a>

## HarmonixMetasound::FMidiClock::SeekTo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 69 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SeekTo(int32 BlockFrameIndex,const FMusicSeekTarget & InTarget)
```

[Разбор связанной реализации](symbols-0658.md#sym-657810)

Комментарий исходника

```
directly seek this clock with a musical seek target or a specific tick
```

<a id="sym-659517"></a>

## HarmonixMetasound::FMidiClock::SeekTo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 70 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SeekTo(int32 BlockFrameIndex,int32 Tick,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657811)

<a id="sym-659518"></a>

## HarmonixMetasound::FMidiClock::AddTransientLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 76 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddTransientLoop(int32 BlockFrameIndex,int32 NewFirstTiokInLoop,int32 NewLoopLengthTicks)
```

[Разбор связанной реализации](symbols-0658.md#sym-657812)

Комментарий исходника

```
This will add a loop event to the clock event stream WITHOUT having
to set this clock to looping. This is used when this clock is being
driven by an external clock and THAT clock's looping setup causes this
clock to loop.
```

<a id="sym-659519"></a>

## HarmonixMetasound::FMidiClock::SetupPersistentLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 77 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::SetupPersistentLoop(int32 NewFirstTickInLoop,int32 NewLoopLengthTicks)
```

[Разбор связанной реализации](symbols-0658.md#sym-657813)

<a id="sym-659520"></a>

## HarmonixMetasound::FMidiClock::ClearPersistentLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 78 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::ClearPersistentLoop()
```

[Разбор связанной реализации](symbols-0658.md#sym-657814)

<a id="sym-659521"></a>

## HarmonixMetasound::FMidiClock::HasPersistentLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 79 · prototype

```
UE_API bool HarmonixMetasound::FMidiClock::HasPersistentLoop() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657815)

<a id="sym-659522"></a>

## HarmonixMetasound::FMidiClock::GetFirstTickInLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 80 · function

```
int32 HarmonixMetasound::FMidiClock::GetFirstTickInLoop() const
```

AST · строки 80–80

```
80 Возвращает FirstTickInLoop
```

<a id="sym-659523"></a>

## HarmonixMetasound::FMidiClock::GetLoopLengthTicks

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 81 · function

```
int32 HarmonixMetasound::FMidiClock::GetLoopLengthTicks() const
```

AST · строки 81–81

```
81 Возвращает LoopLengthTicks
```

<a id="sym-659524"></a>

## HarmonixMetasound::FMidiClock::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 82 · prototype

```
UE_API float HarmonixMetasound::FMidiClock::GetLoopStartMs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657816)

<a id="sym-659525"></a>

## HarmonixMetasound::FMidiClock::GetLoopEndMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 83 · prototype

```
UE_API float HarmonixMetasound::FMidiClock::GetLoopEndMs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657817)

<a id="sym-659526"></a>

## HarmonixMetasound::FMidiClock::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 84 · prototype

```
UE_API float HarmonixMetasound::FMidiClock::GetLoopLengthMs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657818)

<a id="sym-659527"></a>

## HarmonixMetasound::FMidiClock::Advance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 88 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::Advance(const FMidiClock & DrivingClock,int32 StartFrame,int32 NumFrames)
```

[Разбор связанной реализации](symbols-0658.md#sym-657819)

Комментарий исходника

```
process and advance the clock based on the driving clock given sample frames
will handle the driving clock events based on the frame range
```

<a id="sym-659528"></a>

## HarmonixMetasound::FMidiClock::Advance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 91 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::Advance(int32 StartFrame,int32 NumFrames)
```

[Разбор связанной реализации](symbols-0658.md#sym-657820)

Комментарий исходника

```
process and advance the clock normally based on the given sample frames
```

<a id="sym-659529"></a>

## HarmonixMetasound::FMidiClock::AdvanceToTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 93 · prototype

```
UE_API bool HarmonixMetasound::FMidiClock::AdvanceToTick(int32 BlockFrameIndex,int32 UpToTick,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657821)

<a id="sym-659530"></a>

## HarmonixMetasound::FMidiClock::AdvanceToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 94 · prototype

```
UE_API bool HarmonixMetasound::FMidiClock::AdvanceToMs(int32 BlockFrameIndex,float Ms)
```

[Разбор связанной реализации](symbols-0658.md#sym-657822)

<a id="sym-659531"></a>

## HarmonixMetasound::FMidiClock::HasTransportStateChangesInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 96 · function

```
bool HarmonixMetasound::FMidiClock::HasTransportStateChangesInBlock() const
```

Результат определяет оператор > для левого операнда NumTransportChangeInBlock и правого операнда 0.

AST · строки 96–96

```
96 Возвращает NumTransportChangeInBlock > 0
```

<a id="sym-659532"></a>

## HarmonixMetasound::FMidiClock::GetNumTransportStateChangesInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 97 · function

```
int32 HarmonixMetasound::FMidiClock::GetNumTransportStateChangesInBlock() const
```

AST · строки 97–97

```
97 Возвращает NumTransportChangeInBlock
```

<a id="sym-659533"></a>

## HarmonixMetasound::FMidiClock::HasSpeedChangesInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 98 · function

```
bool HarmonixMetasound::FMidiClock::HasSpeedChangesInBlock() const
```

Результат определяет оператор > для левого операнда NumSpeedChangeInBlock и правого операнда 0.

AST · строки 98–98

```
98 Возвращает NumSpeedChangeInBlock > 0
```

<a id="sym-659534"></a>

## HarmonixMetasound::FMidiClock::GetNumSpeedChangesInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 99 · function

```
int32 HarmonixMetasound::FMidiClock::GetNumSpeedChangesInBlock() const
```

AST · строки 99–99

```
99 Возвращает NumSpeedChangeInBlock
```

<a id="sym-659535"></a>

## HarmonixMetasound::FMidiClock::HasTempoChangesInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 100 · function

```
bool HarmonixMetasound::FMidiClock::HasTempoChangesInBlock() const
```

Результат определяет оператор > для левого операнда NumTempoChangeInBlock и правого операнда 0.

AST · строки 100–100

```
100 Возвращает NumTempoChangeInBlock > 0
```

<a id="sym-659536"></a>

## HarmonixMetasound::FMidiClock::GetNumTempoChangesInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 101 · function

```
int32 HarmonixMetasound::FMidiClock::GetNumTempoChangesInBlock() const
```

AST · строки 101–101

```
101 Возвращает NumTempoChangeInBlock
```

<a id="sym-659537"></a>

## HarmonixMetasound::FMidiClock::GetMidiClockEventsInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 103 · function

```
const FMidiClockEvents & HarmonixMetasound::FMidiClock::GetMidiClockEventsInBlock() const
```

Границы Ctags · строки 103–103

```
103 Возвращает MidiClockEventsInBlock
```

<a id="sym-659538"></a>

## HarmonixMetasound::FMidiClock::GetTransportStateAtStartOfBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 105 · function

```
EMusicPlayerTransportState HarmonixMetasound::FMidiClock::GetTransportStateAtStartOfBlock() const
```

AST · строки 105–105

```
105 Возвращает TransportAtBlockStart
```

<a id="sym-659539"></a>

## HarmonixMetasound::FMidiClock::GetTransportStateAtEndOfBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 106 · function

```
EMusicPlayerTransportState HarmonixMetasound::FMidiClock::GetTransportStateAtEndOfBlock() const
```

AST · строки 106–106

```
106 Возвращает TransportAtBlockEnd
```

<a id="sym-659540"></a>

## HarmonixMetasound::FMidiClock::GetSpeedAtStartOfBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 108 · function

```
float HarmonixMetasound::FMidiClock::GetSpeedAtStartOfBlock() const
```

AST · строки 108–108

```
108 Возвращает SpeedAtBlockStart
```

<a id="sym-659541"></a>

## HarmonixMetasound::FMidiClock::GetSpeedAtBlockSampleFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 109 · prototype

```
UE_API float HarmonixMetasound::FMidiClock::GetSpeedAtBlockSampleFrame(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657823)

<a id="sym-659542"></a>

## HarmonixMetasound::FMidiClock::GetSpeedAtEndOfBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 110 · function

```
float HarmonixMetasound::FMidiClock::GetSpeedAtEndOfBlock() const
```

AST · строки 110–110

```
110 Возвращает SpeedAtBlockEnd
```

<a id="sym-659543"></a>

## HarmonixMetasound::FMidiClock::GetTempoAtStartOfBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 112 · function

```
float HarmonixMetasound::FMidiClock::GetTempoAtStartOfBlock() const
```

AST · строки 112–112

```
112 Возвращает ExternalClockDriver ? ExternalClockDriver->GetTempoAtStartOfBlock() : TempoAtBlockStart
```

<a id="sym-659544"></a>

## HarmonixMetasound::FMidiClock::GetTempoAtBlockSampleFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 113 · prototype

```
UE_API float HarmonixMetasound::FMidiClock::GetTempoAtBlockSampleFrame(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657824)

<a id="sym-659545"></a>

## HarmonixMetasound::FMidiClock::GetTempoAtEndOfBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 114 · function

```
float HarmonixMetasound::FMidiClock::GetTempoAtEndOfBlock() const
```

AST · строки 114–114

```
114 Возвращает ExternalClockDriver ? ExternalClockDriver->GetTempoAtEndOfBlock() : TempoAtBlockEnd
```

<a id="sym-659546"></a>

## HarmonixMetasound::FMidiClock::GetLastProcessedMidiTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 116 · function

```
int32 HarmonixMetasound::FMidiClock::GetLastProcessedMidiTick() const
```

AST · строки 116–116

```
116 Возвращает LastProcessedMidiTick
```

<a id="sym-659547"></a>

## HarmonixMetasound::FMidiClock::GetNextMidiTickToProcess

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 117 · function

```
int32 HarmonixMetasound::FMidiClock::GetNextMidiTickToProcess() const
```

AST · строки 117–117

```
117 Возвращает NextMidiTickToProcess
```

<a id="sym-659548"></a>

## HarmonixMetasound::FMidiClock::GetCurrentSongPosMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 119 · prototype

```
UE_API float HarmonixMetasound::FMidiClock::GetCurrentSongPosMs() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657825)

<a id="sym-659549"></a>

## HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockEnd

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 125 · prototype

```
UE_API FMusicTimestamp HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockEnd() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657826)

Комментарий исходника

```
@brief Get the timestamp after the most recent clock update
@return The current timestamp
```

<a id="sym-659550"></a>

## HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 132 · prototype

```
UE_API FMusicTimestamp HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockOffset(int32 Offset) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657827)

Комментарий исходника

```
@brief Get the music timestamp at a given frame offset from the last processed audio block.
@param Offset - The frame index from the beginning of the last processed audio block
@return The music timestamp
```

<a id="sym-659551"></a>

## HarmonixMetasound::FMidiClock::GetSongPosMsAtBlockOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 142 · prototype

```
UE_API float HarmonixMetasound::FMidiClock::GetSongPosMsAtBlockOffset(int32 Offset) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657828)

Комментарий исходника

```
@brief Get the absolute "music time" in ms for a frame within the last audio block. This is the 
time in the musical content that the clock has advanced "up to". Note: This time will not be sample
accurate as midi processing advances by ticks, and the time is calculated by turning the "current tick"
at the offset provided into a time in ms.
@param Offset - The frame index from the beginning of the last processed audio block
@return The absolute time in ms
```

<a id="sym-659552"></a>

## HarmonixMetasound::FMidiClock::WrapTickIfLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 167 · prototype

```
UE_API int32 HarmonixMetasound::FMidiClock::WrapTickIfLooping(int32 Tick) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657829)

Комментарий исходника

```
Given an input tick, outputs a looped tick if the input tick is > the StartTick of the Loop Region
If the clock is not looping, or loop region length is 0, then the output will be unchanged.

The output tick will be in range [Min(Tick, LoopStartTick), LoopEndTick).
Example:
LoopRegion: (0, 100):
10 -> 10
100 -> 0
110 -> 10
-10 -> 90

LoopRegion: (40, 100):
0 -> 0
10 -> 10
-10 -> -10
99  -> 99
100 -> 40
110 -> 50

@param		Tick - Absolute Tick
@return		Looped Tick if Tick > LoopEnd: LoopedTick = LoopStart + (Tick - LoopStart) % (LoopEnd - LoopStart)
```

<a id="sym-659553"></a>

## HarmonixMetasound::FMidiClock::GetSongMapsChangedInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 169 · function

```
bool HarmonixMetasound::FMidiClock::GetSongMapsChangedInBlock() const
```

AST · строки 169–169

```
169 Возвращает MidiDataChangedInBlock
```

<a id="sym-659554"></a>

## HarmonixMetasound::FMidiClock::GetNextTickToProcessAtBlockFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 171 · prototype

```
UE_API int32 HarmonixMetasound::FMidiClock::GetNextTickToProcessAtBlockFrame(int32 BlockFrame) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657830)

<a id="sym-659555"></a>

## HarmonixMetasound::FMidiClock::AddEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 174 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddEvent(const FMidiClockEvent & InEvent,bool bRequireSequential=true)
```

[Разбор связанной реализации](symbols-0658.md#sym-657831)

<a id="sym-659556"></a>

## HarmonixMetasound::FMidiClock::HandleClockEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 175 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::HandleClockEvent(const FMidiClock & DrivingClock,const FMidiClockEvent & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657832)

<a id="sym-659557"></a>

## HarmonixMetasound::FMidiClock::PostTempoOrTimeSignatureEventsIfNeeded

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 176 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::PostTempoOrTimeSignatureEventsIfNeeded()
```

[Разбор связанной реализации](symbols-0658.md#sym-657833)

<a id="sym-659558"></a>

## HarmonixMetasound::FMidiClock::LookForEventOnMidiTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 179 · prototype

```
MSGTYPE * HarmonixMetasound::FMidiClock::LookForEventOnMidiTick(int32 Tick)
```

Реализация для этой записи пока не установлена.

<a id="sym-659559"></a>

## HarmonixMetasound::FMidiClock::LookForEventOnBlockFrameIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 181 · prototype

```
MSGTYPE * HarmonixMetasound::FMidiClock::LookForEventOnBlockFrameIndex(int32 BlockFrameIndex)
```

[Разбор связанной реализации](symbols-0660.md#sym-659569)

<a id="sym-659560"></a>

## HarmonixMetasound::FMidiClock::AddTransportStateChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 183 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddTransportStateChangeToBlock(int32 BlockFrameIndex,EMusicPlayerTransportState TransportState)
```

[Разбор связанной реализации](symbols-0658.md#sym-657834)

<a id="sym-659561"></a>

## HarmonixMetasound::FMidiClock::AddTimeSignatureChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 184 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddTimeSignatureChangeToBlock(int32 BlockFrameIndex,int32 Tick,const FTimeSignature & TimeSignature,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657835)

<a id="sym-659562"></a>

## HarmonixMetasound::FMidiClock::AddTempoChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 185 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddTempoChangeToBlock(int32 BlockFrameIndex,int32 Tick,float Tempo,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657836)

<a id="sym-659563"></a>

## HarmonixMetasound::FMidiClock::AddSpeedChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 186 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddSpeedChangeToBlock(int32 BlockFrameIndex,float Speed,bool bIsNewLocalSpeed)
```

[Разбор связанной реализации](symbols-0658.md#sym-657837)

<a id="sym-659564"></a>

## HarmonixMetasound::FMidiClock::AddLoopToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 187 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddLoopToBlock(int32 BlockFrameIndex,int32 FirstTick,int32 LoopLength,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657838)

<a id="sym-659565"></a>

## HarmonixMetasound::FMidiClock::AddSeekToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 188 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddSeekToBlock(int32 BlockFrameIndex,int32 ToTick,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657839)

<a id="sym-659566"></a>

## HarmonixMetasound::FMidiClock::AddAdvanceToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 189 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::AddAdvanceToBlock(int32 BlockFrameIndex,int32 FirstTick,int32 NumTicks,int32 TempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657840)

<a id="sym-659567"></a>

## HarmonixMetasound::FMidiClock::RebuildSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 190 · prototype

```
UE_API void HarmonixMetasound::FMidiClock::RebuildSongMapEvaluator(const TSharedPtr<const ISongMapEvaluator> & MidiWithTempo,const TSharedPtr<const ISongMapEvaluator> & MidiWithOtherMaps)
```

[Разбор связанной реализации](symbols-0658.md#sym-657841)

<a id="sym-659568"></a>

## HarmonixMetasound::DECLARE_METASOUND_DATA_REFERENCE_ALIAS_TYPES

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 237 · function

```
HarmonixMetasound::DECLARE_METASOUND_DATA_REFERENCE_ALIAS_TYPES(FMidiClock,FMidiClockTypeInfo,FMidiClockReadRef,FMidiClockWriteRef)
```

Границы Ctags · строки 237–254

```
242 Цикл — for (auto It = MidiClockEventsInBlock.rbegin(); It != MidiClockEventsInBlock.rend(); ++It)
244   Объявляет — FMidiClockEvent& AsClockEvent = *It;
245   Если (MSGTYPE* AsDesiredMsgType = AsClockEvent.TryGet<MSGTYPE>())
247     Если (AsDesiredMsgType->ContainsTick(Tick))
249       Возвращает AsDesiredMsgType
253 Возвращает nullptr
```

<a id="sym-659569"></a>

## HarmonixMetasound::FMidiClock::LookForEventOnBlockFrameIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClock.h, строка 257 · function

```
MSGTYPE * HarmonixMetasound::FMidiClock::LookForEventOnBlockFrameIndex(int32 BlockFrameIndex)
```

AST · строки 257–276

```
259 Цикл — for (auto It = MidiClockEventsInBlock.rbegin(); It != MidiClockEventsInBlock.rend(); ++It)
261   Объявляет — FMidiClockEvent& AsClockEvent = *It;
262   Если (AsClockEvent.BlockFrameIndex > BlockFrameIndex)
264     Переходит к следующей итерации — continue;
266   Если (AsClockEvent.BlockFrameIndex < BlockFrameIndex)
268     Возвращает nullptr
270   Если (MSGTYPE* AsDesiredMsgType = AsClockEvent.TryGet<MSGTYPE>())
272     Возвращает AsDesiredMsgType
275 Возвращает nullptr
```

<a id="sym-659570"></a>

## HarmonixMetasound::MidiClockMessageTypes::FLoop::FLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 16 · function

```
HarmonixMetasound::MidiClockMessageTypes::FLoop::FLoop(const int32 FirstTickInLoop,const int32 LengthInTicks,const int32 TempoMapTick)
```

AST · строки 16–20

```
17 Инициализирует — : FirstTickInLoop(FirstTickInLoop) , LengthInTicks(LengthInTicks) , TempoMapTick(TempoMapTick)
20 Пустое тело функции.
```

<a id="sym-659571"></a>

## HarmonixMetasound::MidiClockMessageTypes::FSeek::FSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 29 · function

```
HarmonixMetasound::MidiClockMessageTypes::FSeek::FSeek(const int32 LastTickProcessedBeforeSeek,const int32 NewNextTick,const int32 TempoMapTick)
```

AST · строки 29–33

```
30 Инициализирует — : LastTickProcessedBeforeSeek(LastTickProcessedBeforeSeek) , NewNextTick(NewNextTick) , TempoMapTick(TempoMapTick)
33 Пустое тело функции.
```

<a id="sym-659572"></a>

## HarmonixMetasound::MidiClockMessageTypes::FAdvance::FAdvance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 42 · function

```
HarmonixMetasound::MidiClockMessageTypes::FAdvance::FAdvance(const int32 FirstTickToProcess,const int32 NumberOfTicksToProcess,const int32 TempoMapTick)
```

AST · строки 42–46

```
43 Инициализирует — : FirstTickToProcess(FirstTickToProcess) , NumberOfTicksToProcess(NumberOfTicksToProcess) , TempoMapTick(TempoMapTick)
46 Пустое тело функции.
```

<a id="sym-659573"></a>

## HarmonixMetasound::MidiClockMessageTypes::FAdvance::LastTickToProcess

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 48 · function

```
int32 HarmonixMetasound::MidiClockMessageTypes::FAdvance::LastTickToProcess() const
```

AST · строки 48–48

```
48 Возвращает FirstTickToProcess + NumberOfTicksToProcess - 1
```

<a id="sym-659574"></a>

## HarmonixMetasound::MidiClockMessageTypes::FAdvance::ContainsTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 50 · function

```
bool HarmonixMetasound::MidiClockMessageTypes::FAdvance::ContainsTick(int32 InTick) const
```

AST · строки 50–50

```
50 Возвращает InTick >= FirstTickToProcess && InTick < (FirstTickToProcess + NumberOfTicksToProcess)
```

<a id="sym-659575"></a>

## HarmonixMetasound::MidiClockMessageTypes::FTempoChange::FTempoChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 59 · function

```
HarmonixMetasound::MidiClockMessageTypes::FTempoChange::FTempoChange(const int32 Tick,const float Tempo,const int32 TempoMapTick)
```

AST · строки 59–63

```
60 Инициализирует — : Tick(Tick) , Tempo(Tempo) , TempoMapTick(TempoMapTick)
63 Пустое тело функции.
```

<a id="sym-659576"></a>

## HarmonixMetasound::MidiClockMessageTypes::FTempoChange::ContainsTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 65 · function

```
bool HarmonixMetasound::MidiClockMessageTypes::FTempoChange::ContainsTick(int32 InTick) const
```

Результат определяет оператор == для левого операнда InTick и правого операнда Tick.

AST · строки 65–65

```
65 Возвращает InTick == Tick
```

<a id="sym-659577"></a>

## HarmonixMetasound::MidiClockMessageTypes::FTimeSignatureChange::FTimeSignatureChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 74 · function

```
HarmonixMetasound::MidiClockMessageTypes::FTimeSignatureChange::FTimeSignatureChange(const int32 Tick,FTimeSignature && TimeSignature,const int32 TempoMapTick)
```

AST · строки 74–78

```
75 Инициализирует — : Tick(Tick) , TimeSignature(MoveTemp(TimeSignature)) , TempoMapTick(TempoMapTick)
78 Пустое тело функции.
```

<a id="sym-659578"></a>

## HarmonixMetasound::MidiClockMessageTypes::FTimeSignatureChange::ContainsTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 80 · function

```
bool HarmonixMetasound::MidiClockMessageTypes::FTimeSignatureChange::ContainsTick(int32 InTick) const
```

Результат определяет оператор == для левого операнда InTick и правого операнда Tick.

AST · строки 80–80

```
80 Возвращает InTick == Tick
```

<a id="sym-659579"></a>

## HarmonixMetasound::MidiClockMessageTypes::FTransportChange::FTransportChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 87 · function

```
HarmonixMetasound::MidiClockMessageTypes::FTransportChange::FTransportChange(EMusicPlayerTransportState NewTransportState)
```

AST · строки 87–89

```
88 Инициализирует — : TransportState(NewTransportState)
89 Пустое тело функции.
```

<a id="sym-659580"></a>

## HarmonixMetasound::MidiClockMessageTypes::FSpeedChange::FSpeedChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 96 · function

```
HarmonixMetasound::MidiClockMessageTypes::FSpeedChange::FSpeedChange(float NewSpeed)
```

AST · строки 96–98

```
97 Инициализирует — : Speed(NewSpeed)
98 Пустое тело функции.
```

<a id="sym-659581"></a>

## HarmonixMetasound::FMidiClockEvent::FMidiClockEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 118 · function

```
HarmonixMetasound::FMidiClockEvent::FMidiClockEvent(const int32 InBlockFrameIndex,T && Msg)
```

AST · строки 118–122

```
119 Инициализирует — : BlockFrameIndex(InBlockFrameIndex) , Msg(TInPlaceType<T>(), MoveTemp(Msg))
121 Пустое тело функции.
```

<a id="sym-659582"></a>

## HarmonixMetasound::FMidiClockEvent::IsType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 125 · function

```
bool HarmonixMetasound::FMidiClockEvent::IsType() const
```

AST · строки 125–125

```
125 Возвращает Msg.IsType<T>()
```

<a id="sym-659583"></a>

## HarmonixMetasound::FMidiClockEvent::TryGet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 128 · function

```
const T * HarmonixMetasound::FMidiClockEvent::TryGet() const
```

AST · строки 128–128

```
128 Возвращает Msg.TryGet<T>()
```

<a id="sym-659584"></a>

## HarmonixMetasound::FMidiClockEvent::TryGet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiClockEvent.h, строка 131 · function

```
T * HarmonixMetasound::FMidiClockEvent::TryGet()
```

AST · строки 131–131

```
131 Возвращает Msg.TryGet<T>()
```

<a id="sym-659585"></a>

## FMidiEventInfo::GetChannel

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 27 · prototype

```
UE_API uint8 FMidiEventInfo::GetChannel() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657842)

<a id="sym-659586"></a>

## FMidiEventInfo::IsNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 29 · prototype

```
UE_API bool FMidiEventInfo::IsNote() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657843)

<a id="sym-659587"></a>

## FMidiEventInfo::IsNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 30 · prototype

```
UE_API bool FMidiEventInfo::IsNoteOn() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657844)

<a id="sym-659588"></a>

## FMidiEventInfo::IsNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 31 · prototype

```
UE_API bool FMidiEventInfo::IsNoteOff() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657845)

<a id="sym-659589"></a>

## FMidiEventInfo::GetNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 32 · prototype

```
UE_API uint8 FMidiEventInfo::GetNoteNumber() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657846)

<a id="sym-659590"></a>

## FMidiEventInfo::GetVelocity

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 33 · prototype

```
UE_API uint8 FMidiEventInfo::GetVelocity() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657847)

<a id="sym-659591"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 35 · function

```
uint32 GetTypeHash(const FMidiEventInfo & InMidiEventInfo)
```

AST · строки 35–40

```
37 Возвращает HashCombineFast( HashCombineFast(GetTypeHash(InMidiEventInfo.Timestamp), GetTypeHash(InMidiEventInfo.TrackIndex)), GetTypeHash(InMidiEventInfo.MidiMessage))
```

<a id="sym-659592"></a>

## UMidiEventInfoBlueprintLibrary::IsMidiEventInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 49 · prototype

```
bool UMidiEventInfoBlueprintLibrary::IsMidiEventInfo(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657848)

<a id="sym-659593"></a>

## UMidiEventInfoBlueprintLibrary::GetMidiEventInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 52 · prototype

```
FMidiEventInfo UMidiEventInfoBlueprintLibrary::GetMidiEventInfo(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0658.md#sym-657849)

<a id="sym-659594"></a>

## UMidiEventInfoBlueprintLibrary::GetChannel

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 55 · prototype

```
int32 UMidiEventInfoBlueprintLibrary::GetChannel(const FMidiEventInfo & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657850)

<a id="sym-659595"></a>

## UMidiEventInfoBlueprintLibrary::IsNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 58 · prototype

```
bool UMidiEventInfoBlueprintLibrary::IsNote(const FMidiEventInfo & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657851)

<a id="sym-659596"></a>

## UMidiEventInfoBlueprintLibrary::IsNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 61 · prototype

```
bool UMidiEventInfoBlueprintLibrary::IsNoteOn(const FMidiEventInfo & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657852)

<a id="sym-659597"></a>

## UMidiEventInfoBlueprintLibrary::IsNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 64 · prototype

```
bool UMidiEventInfoBlueprintLibrary::IsNoteOff(const FMidiEventInfo & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657853)

<a id="sym-659598"></a>

## UMidiEventInfoBlueprintLibrary::GetNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 67 · prototype

```
int32 UMidiEventInfoBlueprintLibrary::GetNoteNumber(const FMidiEventInfo & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657854)

<a id="sym-659599"></a>

## UMidiEventInfoBlueprintLibrary::GetVelocity

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiEventInfo.h, строка 70 · prototype

```
int32 UMidiEventInfoBlueprintLibrary::GetVelocity(const FMidiEventInfo & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657855)

<a id="sym-659600"></a>

## FStepSequenceCell::FStepSequenceCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 25 · prototype

```
FStepSequenceCell::FStepSequenceCell()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659601"></a>

## FStepSequenceCell::FStepSequenceCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 26 · prototype

```
FStepSequenceCell::FStepSequenceCell(const FStepSequenceCell &)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659602"></a>

## FStepSequenceCell::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 27 · prototype

```
FStepSequenceCell & FStepSequenceCell::operator =(const FStepSequenceCell &)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-659603"></a>

## FStepSequenceCell::FStepSequenceCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 28 · prototype

```
FStepSequenceCell::FStepSequenceCell(FStepSequenceCell &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659604"></a>

## FStepSequenceCell::FStepSequenceCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 29 · function

```
FStepSequenceCell::FStepSequenceCell(bool bEnabled,bool bContinuation)
```

AST · строки 29–32

```
30 Инициализирует — : bEnabled(bEnabled) , bContinuation(bContinuation)
32 Пустое тело функции.
```

<a id="sym-659605"></a>

## FStepSequenceRow::FStepSequenceRow

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 47 · prototype

```
FStepSequenceRow::FStepSequenceRow()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659606"></a>

## FStepSequenceRow::FStepSequenceRow

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 48 · prototype

```
FStepSequenceRow::FStepSequenceRow(const FStepSequenceRow &)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659607"></a>

## FStepSequenceRow::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 49 · prototype

```
FStepSequenceRow & FStepSequenceRow::operator =(const FStepSequenceRow &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-659608"></a>

## FStepSequenceRow::FStepSequenceRow

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 50 · prototype

```
FStepSequenceRow::FStepSequenceRow(FStepSequenceRow &&)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659609"></a>

## FStepSequenceNote::FStepSequenceNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 66 · prototype

```
FStepSequenceNote::FStepSequenceNote()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659610"></a>

## FStepSequenceNote::FStepSequenceNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 67 · prototype

```
FStepSequenceNote::FStepSequenceNote(const FStepSequenceNote &)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659611"></a>

## FStepSequenceNote::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 68 · prototype

```
FStepSequenceNote & FStepSequenceNote::operator =(const FStepSequenceNote &)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-659612"></a>

## FStepSequenceNote::FStepSequenceNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 69 · prototype

```
FStepSequenceNote::FStepSequenceNote(FStepSequenceNote &&)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659613"></a>

## operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 77 · function

```
bool operator ==(const FStepSequenceNote & A,const FStepSequenceNote & B)
```

AST · строки 77–80

```
79 Возвращает A.NoteNumber == B.NoteNumber && A.Velocity == B.Velocity
```

<a id="sym-659614"></a>

## FStepSequenceNote::NetSerialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 83 · prototype

```
bool FStepSequenceNote::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0658.md#sym-657885)

Комментарий исходника

```
if additional fields are added to this struct, we need to handle versioning in NetSerialize
```

<a id="sym-659615"></a>

## FStepSequencePage::FStepSequencePage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 101 · function

```
FStepSequencePage::FStepSequencePage()
```

AST · строки 101–103

```
102 Инициализирует — : Rows()
103 Пустое тело функции.
```

<a id="sym-659616"></a>

## FStepSequencePage::FStepSequencePage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 105 · function

```
FStepSequencePage::FStepSequencePage(const FStepSequencePage & Other)
```

AST · строки 105–107

```
106 Инициализирует — : Rows(Other.Rows)
107 Пустое тело функции.
```

<a id="sym-659617"></a>

## FStepSequencePage::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 108 · function

```
FStepSequencePage & FStepSequencePage::operator =(const FStepSequencePage & Other)
```

Границы Ctags · строки 108–112

```
110 Записывает в Rows значение Other.Rows
111 Возвращает *this
```

<a id="sym-659618"></a>

## FStepSequencePage::FStepSequencePage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 113 · function

```
FStepSequencePage::FStepSequencePage(FStepSequencePage && Other)
```

AST · строки 113–115

```
114 Инициализирует — : Rows(MoveTemp(Other.Rows))
115 Пустое тело функции.
```

<a id="sym-659619"></a>

## FStepSequencePage::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 116 · function

```
FStepSequencePage & FStepSequencePage::operator =(FStepSequencePage && Other)
```

Границы Ctags · строки 116–120

```
118 Записывает в Rows значение MoveTemp(Other.Rows)
119 Возвращает *this
```

<a id="sym-659620"></a>

## FStepSequencePage::~FStepSequencePage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 121 · prototype

```
FStepSequencePage::~FStepSequencePage()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659621"></a>

## FStepSequenceTable::FStepSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 139 · function

```
FStepSequenceTable FStepSequenceTable::FStepSequenceTable()
```

AST · строки 139–142

```
140 Инициализирует — : Pages() , Notes()
142 Пустое тело функции.
```

<a id="sym-659622"></a>

## FStepSequenceTable::FStepSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 143 · function

```
FStepSequenceTable::FStepSequenceTable(const FStepSequenceTable & Other)
```

AST · строки 143–147

```
144 Инициализирует — : Pages(Other.Pages) , Notes(Other.Notes) , StepSkipIndex(Other.StepSkipIndex)
147 Пустое тело функции.
```

<a id="sym-659623"></a>

## FStepSequenceTable::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 148 · function

```
FStepSequenceTable & FStepSequenceTable::operator =(const FStepSequenceTable & Other)
```

Границы Ctags · строки 148–154

```
150 Записывает в Pages значение Other.Pages
151 Записывает в Notes значение Other.Notes
152 Записывает в StepSkipIndex значение Other.StepSkipIndex
153 Возвращает *this
```

<a id="sym-659624"></a>

## FStepSequenceTable::FStepSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 155 · function

```
FStepSequenceTable::FStepSequenceTable(FStepSequenceTable && Other)
```

AST · строки 155–159

```
156 Инициализирует — : Pages(MoveTemp(Other.Pages)) , Notes(MoveTemp(Other.Notes)) , StepSkipIndex(Other.StepSkipIndex)
159 Пустое тело функции.
```

<a id="sym-659625"></a>

## FStepSequenceTable::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 160 · function

```
FStepSequenceTable & FStepSequenceTable::operator =(FStepSequenceTable && Other)
```

Границы Ctags · строки 160–166

```
162 Записывает в Pages значение MoveTemp(Other.Pages)
163 Записывает в Notes значение MoveTemp(Other.Notes)
164 Записывает в StepSkipIndex значение Other.StepSkipIndex
165 Возвращает *this
```

<a id="sym-659626"></a>

## FStepSequenceTable::~FStepSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 167 · prototype

```
FStepSequenceTable::~FStepSequenceTable()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659627"></a>

## FStepSequenceTable::IsPageBlank

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 169 · prototype

```
bool FStepSequenceTable::IsPageBlank(int32 PageIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-659628"></a>

## FStepSequenceTable::GetFirstValidPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 171 · prototype

```
int32 FStepSequenceTable::GetFirstValidPage(bool bPlayBlankPages) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657858)

<a id="sym-659629"></a>

## FStepSequenceTable::CalculateNumValidPages

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 172 · prototype

```
int32 FStepSequenceTable::CalculateNumValidPages(bool bPlayBlankPages) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657860)

<a id="sym-659630"></a>

## FStepSequenceTable::CalculateAutoPageIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 174 · prototype

```
int32 FStepSequenceTable::CalculateAutoPageIndex(int32 TotalPagesProgressed,bool bPlayBlankPages,bool bLoop) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657861)

<a id="sym-659631"></a>

## FStepSequenceTable::GetUnusedPages

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 187 · prototype

```
void FStepSequenceTable::GetUnusedPages(bool bPlayBlankPages,TBitArray<FDefaultBitArrayAllocator> & OutBlankPages) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657859)

<a id="sym-659632"></a>

## UMidiStepSequence::UMidiStepSequence

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 233 · prototype

```
UE_API UMidiStepSequence::UMidiStepSequence(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0658.md#sym-657862)

<a id="sym-659633"></a>

## UMidiStepSequence::PostReinitProperties

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 235 · prototype

```
UE_API void UMidiStepSequence::PostReinitProperties()
```

[Разбор связанной реализации](symbols-0658.md#sym-657863)

<a id="sym-659634"></a>

## UMidiStepSequence::SetNumPages

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 238 · prototype

```
UE_API void UMidiStepSequence::SetNumPages(int32 Count)
```

[Разбор связанной реализации](symbols-0658.md#sym-657864)

<a id="sym-659635"></a>

## UMidiStepSequence::SetNumColumns

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 241 · prototype

```
UE_API void UMidiStepSequence::SetNumColumns(int32 Count)
```

[Разбор связанной реализации](symbols-0658.md#sym-657867)

<a id="sym-659636"></a>

## UMidiStepSequence::SetNumRows

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 244 · prototype

```
UE_API void UMidiStepSequence::SetNumRows(int32 Count)
```

[Разбор связанной реализации](symbols-0658.md#sym-657865)

<a id="sym-659637"></a>

## UMidiStepSequence::DisableRowsAbove

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 247 · prototype

```
UE_API void UMidiStepSequence::DisableRowsAbove(int32 FirstDisabledRow)
```

[Разбор связанной реализации](symbols-0658.md#sym-657866)

<a id="sym-659638"></a>

## UMidiStepSequence::SetRowNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 250 · prototype

```
UE_API bool UMidiStepSequence::SetRowNoteNumber(int32 RowIndex,int32 MidiNoteNumber)
```

[Разбор связанной реализации](symbols-0658.md#sym-657868)

<a id="sym-659639"></a>

## UMidiStepSequence::SetRowVelocity

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 253 · prototype

```
UE_API bool UMidiStepSequence::SetRowVelocity(int32 RowIndex,int32 MidiVelocoty)
```

[Разбор связанной реализации](symbols-0658.md#sym-657869)

<a id="sym-659640"></a>

## UMidiStepSequence::SetStepSkipIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 256 · prototype

```
UE_API bool UMidiStepSequence::SetStepSkipIndex(int32 StepIndex)
```

[Разбор связанной реализации](symbols-0658.md#sym-657870)

<a id="sym-659641"></a>

## UMidiStepSequence::SetCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 259 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::SetCell(int32 Row,int32 Column,bool State)
```

[Разбор связанной реализации](symbols-0658.md#sym-657871)

<a id="sym-659642"></a>

## UMidiStepSequence::SetCellOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 262 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::SetCellOnPage(int32 Page,int32 Row,int32 Column,bool State)
```

[Разбор связанной реализации](symbols-0658.md#sym-657872)

<a id="sym-659643"></a>

## UMidiStepSequence::SetCellContinuation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 265 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::SetCellContinuation(int32 Row,int32 Column,bool bState)
```

[Разбор связанной реализации](symbols-0658.md#sym-657873)

<a id="sym-659644"></a>

## UMidiStepSequence::SetCellContinuationOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 268 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::SetCellContinuationOnPage(int32 Page,int32 Row,int32 Column,bool bState)
```

[Разбор связанной реализации](symbols-0658.md#sym-657874)

<a id="sym-659645"></a>

## UMidiStepSequence::GetCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 271 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::GetCell(int32 Row,int32 Column)
```

[Разбор связанной реализации](symbols-0658.md#sym-657875)

<a id="sym-659646"></a>

## UMidiStepSequence::GetCellOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 274 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::GetCellOnPage(int32 Page,int32 Row,int32 Column)
```

[Разбор связанной реализации](symbols-0658.md#sym-657876)

<a id="sym-659647"></a>

## UMidiStepSequence::ToggleCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 277 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::ToggleCell(int32 Row,int32 Column)
```

[Разбор связанной реализации](symbols-0658.md#sym-657877)

<a id="sym-659648"></a>

## UMidiStepSequence::ToggleCellOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 280 · prototype

```
UE_API FStepSequenceCell UMidiStepSequence::ToggleCellOnPage(int32 Page,int32 Row,int32 Column)
```

[Разбор связанной реализации](symbols-0658.md#sym-657878)

<a id="sym-659649"></a>

## UMidiStepSequence::SetStepTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 283 · prototype

```
UE_API void UMidiStepSequence::SetStepTable(const FStepSequenceTable & NewStepTable)
```

[Разбор связанной реализации](symbols-0658.md#sym-657879)

<a id="sym-659650"></a>

## UMidiStepSequence::GetStepTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 286 · function

```
const FStepSequenceTable & UMidiStepSequence::GetStepTable() const
```

Границы Ctags · строки 286–286

```
286 Возвращает StepTable
```

<a id="sym-659651"></a>

## UMidiStepSequence::PostEditChangeChainProperty

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 289 · prototype

```
UE_API void UMidiStepSequence::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0658.md#sym-657880)

<a id="sym-659652"></a>

## UMidiStepSequence::CreateProxyData

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 292 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UMidiStepSequence::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0658.md#sym-657881)

<a id="sym-659653"></a>

## UMidiStepSequence::GetClampedCurrentPageNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 297 · prototype

```
UE_API const int32 UMidiStepSequence::GetClampedCurrentPageNumber()
```

[Разбор связанной реализации](symbols-0658.md#sym-657882)

<a id="sym-659654"></a>

## UMidiStepSequence::SetClampedCurrentPageNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 298 · prototype

```
UE_API void UMidiStepSequence::SetClampedCurrentPageNumber(int32 InPageNumber)
```

[Разбор связанной реализации](symbols-0658.md#sym-657883)

<a id="sym-659655"></a>

## UMidiStepSequence::UpdateRenderableForNonTrivialChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStepSequence.h, строка 315 · prototype

```
UE_API void UMidiStepSequence::UpdateRenderableForNonTrivialChange()
```

[Разбор связанной реализации](symbols-0658.md#sym-657884)

<a id="sym-659656"></a>

## HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 28 · prototype

```
UE_API HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent(const FMidiVoiceGeneratorBase * Owner,const FMidiMsg & Message)
```

[Разбор связанной реализации](symbols-0658.md#sym-657887)

<a id="sym-659657"></a>

## HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 30 · prototype

```
UE_API HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent(const uint32 OwnerId,const FMidiMsg & Message)
```

[Разбор связанной реализации](symbols-0658.md#sym-657888)

<a id="sym-659658"></a>

## HarmonixMetasound::FMidiStreamEvent::GetVoiceId

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 32 · function

```
FMidiVoiceId HarmonixMetasound::FMidiStreamEvent::GetVoiceId() const
```

AST · строки 32–32

```
32 Возвращает VoiceId
```

<a id="sym-659659"></a>

## HarmonixMetasound::FMidiStream::SetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 43 · prototype

```
void HarmonixMetasound::FMidiStream::SetClock(const FMidiClock & InClock)
```

[Разбор связанной реализации](symbols-0658.md#sym-657889)

<a id="sym-659660"></a>

## HarmonixMetasound::FMidiStream::ResetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 44 · prototype

```
void HarmonixMetasound::FMidiStream::ResetClock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657890)

<a id="sym-659661"></a>

## HarmonixMetasound::FMidiStream::GetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 45 · prototype

```
TSharedPtr<const FMidiClock,ESPMode::NotThreadSafe> HarmonixMetasound::FMidiStream::GetClock() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657891)

<a id="sym-659662"></a>

## HarmonixMetasound::FMidiStream::PrepareBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 47 · prototype

```
void HarmonixMetasound::FMidiStream::PrepareBlock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657892)

<a id="sym-659663"></a>

## HarmonixMetasound::FMidiStream::AddMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 49 · prototype

```
void HarmonixMetasound::FMidiStream::AddMidiEvent(const FMidiStreamEvent & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657893)

<a id="sym-659664"></a>

## HarmonixMetasound::FMidiStream::InsertMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 50 · prototype

```
void HarmonixMetasound::FMidiStream::InsertMidiEvent(const FMidiStreamEvent & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657894)

<a id="sym-659665"></a>

## HarmonixMetasound::FMidiStream::AddNoteOffEventOrCancelPendingNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 51 · prototype

```
void HarmonixMetasound::FMidiStream::AddNoteOffEventOrCancelPendingNoteOn(const FMidiStreamEvent & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657896)

<a id="sym-659666"></a>

## HarmonixMetasound::FMidiStream::InsertNoteOffEventOrCancelPendingNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 52 · prototype

```
void HarmonixMetasound::FMidiStream::InsertNoteOffEventOrCancelPendingNoteOn(const FMidiStreamEvent & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657898)

<a id="sym-659667"></a>

## HarmonixMetasound::FMidiStream::SetMidiFile

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 54 · function

```
void HarmonixMetasound::FMidiStream::SetMidiFile(const FMidiFileProxyPtr & MidiFile)
```

Выполняет присваивание MidiFileSourceOfEvents из MidiFile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в MidiFileSourceOfEvents значение MidiFile
```

<a id="sym-659668"></a>

## HarmonixMetasound::FMidiStream::GetMidiTrackText

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 55 · prototype

```
const FString * HarmonixMetasound::FMidiStream::GetMidiTrackText(int32 TrackNumber,int32 TextIndex) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657900)

<a id="sym-659669"></a>

## HarmonixMetasound::FMidiStream::GetEventsInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 58 · function

```
const TArray<FMidiStreamEvent> & HarmonixMetasound::FMidiStream::GetEventsInBlock() const
```

Границы Ctags · строки 58–61

```
60 Возвращает EventsInBlock
```

<a id="sym-659670"></a>

## HarmonixMetasound::FMidiStream::GetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 63 · function

```
int32 HarmonixMetasound::FMidiStream::GetTicksPerQuarterNote() const
```

AST · строки 63–63

```
63 Возвращает TicksPerQuarterNote
```

<a id="sym-659671"></a>

## HarmonixMetasound::FMidiStream::SetTicksPerQuarterNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 64 · function

```
void HarmonixMetasound::FMidiStream::SetTicksPerQuarterNote(int32 InTicksPerQuarterNote)
```

Выполняет присваивание TicksPerQuarterNote из InTicksPerQuarterNote. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в TicksPerQuarterNote значение InTicksPerQuarterNote
```

<a id="sym-659672"></a>

## HarmonixMetasound::FMidiStream::__anon254ffa790102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 67 · function

```
HarmonixMetasound::FMidiStream::__anon254ffa790102(const FMidiStreamEvent&)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает true
```

<a id="sym-659673"></a>

## HarmonixMetasound::FMidiStream::__anon254ffa790202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 70 · function

```
HarmonixMetasound::FMidiStream::__anon254ffa790202(const FMidiStreamEvent& Event)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — []
70 Возвращает Event
```

<a id="sym-659674"></a>

## HarmonixMetasound::FMidiStream::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 72 · prototype

```
void HarmonixMetasound::FMidiStream::Copy(const FMidiStream & From,FMidiStream & To,const FEventFilter & Filter=NoOpFilter,const FEventTransformer & Transformer=NoOpTransformer)
```

[Разбор связанной реализации](symbols-0658.md#sym-657901)

<a id="sym-659675"></a>

## HarmonixMetasound::FMidiStream::Merge

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 78 · prototype

```
void HarmonixMetasound::FMidiStream::Merge(const FMidiStream & From,FMidiStream & To,const FEventFilter & Filter=NoOpFilter,const FEventTransformer & Transformer=NoOpTransformer)
```

[Разбор связанной реализации](symbols-0658.md#sym-657902)

<a id="sym-659676"></a>

## HarmonixMetasound::FMidiStream::Merge

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 84 · prototype

```
void HarmonixMetasound::FMidiStream::Merge(const FMidiStream & FromA,const FMidiStream & FromB,FMidiStream & To,const FEventFilter & Filter=NoOpFilter,const FEventTransformer & Transformer=NoOpTransformer)
```

[Разбор связанной реализации](symbols-0658.md#sym-657904)

<a id="sym-659677"></a>

## HarmonixMetasound::FMidiStream::NoteIsActive

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 91 · prototype

```
bool HarmonixMetasound::FMidiStream::NoteIsActive(const FMidiStreamEvent & Event) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657906)

<a id="sym-659678"></a>

## HarmonixMetasound::FMidiStream::TrackNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStream.h, строка 104 · prototype

```
void HarmonixMetasound::FMidiStream::TrackNote(const FMidiStreamEvent & Event)
```

[Разбор связанной реализации](symbols-0658.md#sym-657908)

<a id="sym-659679"></a>

## FStutterSequenceEntry::FStutterSequenceEntry

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 22 · prototype

```
FStutterSequenceEntry::FStutterSequenceEntry()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659680"></a>

## FStutterSequenceEntry::FStutterSequenceEntry

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 23 · prototype

```
FStutterSequenceEntry::FStutterSequenceEntry(const FStutterSequenceEntry &)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659681"></a>

## FStutterSequenceEntry::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 24 · prototype

```
FStutterSequenceEntry & FStutterSequenceEntry::operator =(const FStutterSequenceEntry &)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-659682"></a>

## FStutterSequenceEntry::FStutterSequenceEntry

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 25 · prototype

```
FStutterSequenceEntry::FStutterSequenceEntry(FStutterSequenceEntry &&)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659683"></a>

## FStutterSequenceEntry::FStutterSequenceEntry

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 26 · function

```
FStutterSequenceEntry::FStutterSequenceEntry(EMusicTimeSpanLengthUnits Spacing,EMusicTimeSpanLengthUnits AudibleDuration,bool Reverse,int32 Count)
```

AST · строки 26–32

```
28 Инициализирует — : Spacing(Spacing) , AudibleDuration(AudibleDuration) , Reverse(Reverse) , Count(Count)
32 Пустое тело функции.
```

<a id="sym-659684"></a>

## FStutterSequenceTable::FStutterSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 63 · function

```
FStutterSequenceTable FStutterSequenceTable::FStutterSequenceTable()
```

AST · строки 63–65

```
64 Инициализирует — : Stutters()
65 Пустое тело функции.
```

<a id="sym-659685"></a>

## FStutterSequenceTable::FStutterSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 66 · function

```
FStutterSequenceTable::FStutterSequenceTable(const FStutterSequenceTable & Other)
```

AST · строки 66–70

```
67 Инициализирует — : CaptureDuration(Other.CaptureDuration) , ResetOnCompletion(Other.ResetOnCompletion) , Stutters(Other.Stutters)
70 Пустое тело функции.
```

<a id="sym-659686"></a>

## FStutterSequenceTable::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 71 · function

```
FStutterSequenceTable & FStutterSequenceTable::operator =(const FStutterSequenceTable & Other)
```

Границы Ctags · строки 71–77

```
73 Записывает в CaptureDuration значение Other.CaptureDuration
74 Записывает в ResetOnCompletion значение Other.ResetOnCompletion
75 Записывает в Stutters значение Other.Stutters
76 Возвращает *this
```

<a id="sym-659687"></a>

## FStutterSequenceTable::FStutterSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 78 · function

```
FStutterSequenceTable::FStutterSequenceTable(FStutterSequenceTable && Other)
```

AST · строки 78–82

```
79 Инициализирует — : CaptureDuration(Other.CaptureDuration) , ResetOnCompletion(Other.ResetOnCompletion) , Stutters(MoveTemp(Other.Stutters))
82 Пустое тело функции.
```

<a id="sym-659688"></a>

## FStutterSequenceTable::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 84 · function

```
FStutterSequenceTable & FStutterSequenceTable::operator =(FStutterSequenceTable && Other)
```

Границы Ctags · строки 84–90

```
86 Записывает в CaptureDuration значение Other.CaptureDuration
87 Записывает в ResetOnCompletion значение Other.ResetOnCompletion
88 Записывает в Stutters значение MoveTemp(Other.Stutters)
89 Возвращает *this
```

<a id="sym-659689"></a>

## FStutterSequenceTable::~FStutterSequenceTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 91 · prototype

```
FStutterSequenceTable::~FStutterSequenceTable()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659690"></a>

## UMidiStutterSequence::PostEditChangeChainProperty

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 132 · prototype

```
UE_API void UMidiStutterSequence::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-659691"></a>

## UMidiStutterSequence::CreateProxyData

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 135 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UMidiStutterSequence::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0658.md#sym-657913)

<a id="sym-659692"></a>

## UMidiStutterSequence::UpdateRenderableForNonTrivialChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MidiStutterSequence.h, строка 153 · prototype

```
UE_API void UMidiStutterSequence::UpdateRenderableForNonTrivialChange()
```

[Разбор связанной реализации](symbols-0658.md#sym-657914)

<a id="sym-659693"></a>

## FMusicLoopConfiguration::FMusicLoopConfiguration

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicLoopConfiguration.h, строка 29 · prototype

```
FMusicLoopConfiguration::FMusicLoopConfiguration()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659694"></a>

## FMusicLoopConfiguration::FMusicLoopConfiguration

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicLoopConfiguration.h, строка 30 · function

```
FMusicLoopConfiguration::FMusicLoopConfiguration(const Metasound::FOperatorSettings & InSettings,bool InEnabled=false,const FMusicTimestamp & InRegionStart=FMusicTimestamp (),const FMusicTimestamp & InRegionEnd=FMusicTimestamp ())
```

AST · строки 30–32

```
31 Инициализирует — : FMusicLoopConfiguration(InEnabled, InRegionStart, InRegionEnd)
32 Пустое тело функции.
```

<a id="sym-659695"></a>

## FMusicLoopConfiguration::FMusicLoopConfiguration

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicLoopConfiguration.h, строка 33 · function

```
FMusicLoopConfiguration::FMusicLoopConfiguration(bool InEnabled,const FMusicTimestamp & InRegionStart,const FMusicTimestamp & InRegionEnd)
```

AST · строки 33–37

```
34 Инициализирует — : Enabled(InEnabled) , RegionStart(InRegionStart) , RegionEnd(InRegionEnd)
37 Пустое тело функции.
```

<a id="sym-659696"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicLoopConfiguration.h, строка 39 · function

```
uint32 GetTypeHash(const FMusicLoopConfiguration & InConfiguration)
```

AST · строки 39–42

```
41 Возвращает HashCombineFast(HashCombineFast(GetTypeHash(InConfiguration.RegionStart), GetTypeHash(InConfiguration.RegionEnd)), InConfiguration.Enabled)
```

<a id="sym-659697"></a>

## UMusicParameterBlueprintLibrary::SetMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 26 · prototype

```
void UMusicParameterBlueprintLibrary::SetMusicTimestamp(UMetasoundParameterPack * Target,FName ParameterName,FMusicTimestamp & Value,ESetParamResult & Result,bool OnlyIfExists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-659698"></a>

## UMusicParameterBlueprintLibrary::GetMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 29 · prototype

```
FMusicTimestamp UMusicParameterBlueprintLibrary::GetMusicTimestamp(UMetasoundParameterPack * Target,FName ParameterName,ESetParamResult & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-659699"></a>

## UMusicParameterBlueprintLibrary::HasMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 32 · prototype

```
bool UMusicParameterBlueprintLibrary::HasMusicTimestamp(UMetasoundParameterPack * Target,FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-659700"></a>

## UMusicParameterBlueprintLibrary::SetMusicLoopConfiguration

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 38 · prototype

```
void UMusicParameterBlueprintLibrary::SetMusicLoopConfiguration(UMetasoundParameterPack * Target,FName ParameterName,FMusicLoopConfiguration & Value,ESetParamResult & Result,bool OnlyIfExists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-659701"></a>

## UMusicParameterBlueprintLibrary::GetMusicLoopConfiguration

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 41 · prototype

```
FMusicLoopConfiguration UMusicParameterBlueprintLibrary::GetMusicLoopConfiguration(UMetasoundParameterPack * Target,FName ParameterName,ESetParamResult & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-659702"></a>

## UMusicParameterBlueprintLibrary::HasMusicLoopConfiguration

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 44 · prototype

```
bool UMusicParameterBlueprintLibrary::HasMusicLoopConfiguration(UMetasoundParameterPack * Target,FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-659703"></a>

## UMusicParameterBlueprintLibrary::SetMusicSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 50 · prototype

```
void UMusicParameterBlueprintLibrary::SetMusicSeekRequest(UMetasoundParameterPack * Target,FName ParameterName,FMusicSeekRequest & Value,ESetParamResult & Result,bool OnlyIfExists=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-659704"></a>

## UMusicParameterBlueprintLibrary::GetMusicSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 53 · prototype

```
FMusicSeekRequest UMusicParameterBlueprintLibrary::GetMusicSeekRequest(UMetasoundParameterPack * Target,FName ParameterName,ESetParamResult & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-659705"></a>

## UMusicParameterBlueprintLibrary::HasMusicSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicParameterBlueprintLibrary.h, строка 56 · prototype

```
bool UMusicParameterBlueprintLibrary::HasMusicSeekRequest(UMetasoundParameterPack * Target,FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-659706"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicSeekRequest.h, строка 34 · function

```
uint32 GetTypeHash(const FMusicSeekTarget & InSeekTarget)
```

AST · строки 34–37

```
36 Возвращает HashCombineFast(HashCombineFast(GetTypeHash(InSeekTarget.Ms), GetTypeHash(InSeekTarget.BarBeat)), GetTypeHash(InSeekTarget.Type))
```

<a id="sym-659707"></a>

## FMusicSeekRequest::FMusicSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicSeekRequest.h, строка 55 · prototype

```
FMusicSeekRequest::FMusicSeekRequest()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659708"></a>

## FMusicSeekRequest::FMusicSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicSeekRequest.h, строка 56 · function

```
FMusicSeekRequest::FMusicSeekRequest(const Metasound::FOperatorSettings & InSettings,bool InEmmediateIfPastFromPoint=true,const FMusicTimestamp & InFromPoint=FMusicTimestamp (),const FMusicTimestamp & InToPoint=FMusicTimestamp ())
```

AST · строки 56–58

```
57 Инициализирует — : FMusicSeekRequest(InEmmediateIfPastFromPoint, InFromPoint, InToPoint)
58 Пустое тело функции.
```

<a id="sym-659709"></a>

## FMusicSeekRequest::FMusicSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicSeekRequest.h, строка 59 · function

```
FMusicSeekRequest::FMusicSeekRequest(bool InEmmediateIfPastFromPoint,const FMusicTimestamp & InFromPoint,const FMusicTimestamp & InToPoint)
```

AST · строки 59–63

```
60 Инициализирует — : EmmediateIfPastFromPoint(InEmmediateIfPastFromPoint) , FromPoint(InFromPoint) , ToPoint(InToPoint)
63 Пустое тело функции.
```

<a id="sym-659710"></a>

## FMusicSeekRequest::OneshotSubmitted

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicSeekRequest.h, строка 65 · function

```
void FMusicSeekRequest::OneshotSubmitted()
```

AST · строки 65–69

```
67 Записывает в EmmediateIfPastFromPoint значение false
68 Записывает в FromPoint значение ToPoint = FMusicTimestamp()
```

<a id="sym-659711"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicSeekRequest.h, строка 71 · function

```
uint32 GetTypeHash(const FMusicSeekRequest & InSeekRequest)
```

AST · строки 71–74

```
73 Возвращает HashCombineFast(HashCombineFast(GetTypeHash(InSeekRequest.FromPoint), GetTypeHash(InSeekRequest.ToPoint)), InSeekRequest.EmmediateIfPastFromPoint)
```

<a id="sym-659712"></a>

## FMusicTimeInterval::FMusicTimeInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimeInterval.h, строка 15 · prototype

```
UE_API FMusicTimeInterval::FMusicTimeInterval()
```

[Разбор связанной реализации](symbols-0658.md#sym-657915)

<a id="sym-659713"></a>

## FMusicTimeInterval::FMusicTimeInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimeInterval.h, строка 16 · prototype

```
UE_API FMusicTimeInterval::FMusicTimeInterval(EMidiClockSubdivisionQuantization InInterval,EMidiClockSubdivisionQuantization InOffset,int32 InIntervalMultiplier,int32 InOffsetMultiplier)
```

[Разбор связанной реализации](symbols-0658.md#sym-657916)

<a id="sym-659714"></a>

## FMusicTimeInterval::GetIntervalBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimeInterval.h, строка 30 · prototype

```
UE_API float FMusicTimeInterval::GetIntervalBeats(const FTimeSignature & TimeSignature) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657917)

<a id="sym-659715"></a>

## FMusicTimeInterval::GetOffsetBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimeInterval.h, строка 31 · prototype

```
UE_API float FMusicTimeInterval::GetOffsetBeats(const FTimeSignature & TimeSignature) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657918)

<a id="sym-659716"></a>

## Harmonix::IncrementTimestampByInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimeInterval.h, строка 36 · prototype

```
void Harmonix::IncrementTimestampByInterval(FMusicTimestamp & Timestamp,const FMusicTimeInterval & Interval,const FTimeSignature & TimeSignature)
```

[Разбор связанной реализации](symbols-0658.md#sym-657920)

<a id="sym-659717"></a>

## Harmonix::IncrementTimestampByOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimeInterval.h, строка 41 · prototype

```
void Harmonix::IncrementTimestampByOffset(FMusicTimestamp & Timestamp,const FMusicTimeInterval & Interval,const FTimeSignature & TimeSignature)
```

[Разбор связанной реализации](symbols-0658.md#sym-657921)

<a id="sym-659718"></a>

## Harmonix::IncrementTimestampByBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimeInterval.h, строка 46 · prototype

```
void Harmonix::IncrementTimestampByBeats(FMusicTimestamp & Timestamp,float Beats,const FTimeSignature & TimeSignature)
```

[Разбор связанной реализации](symbols-0658.md#sym-657919)

<a id="sym-659719"></a>

## UMusicTimestampBlueprintLibrary::IsMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimestamp.h, строка 21 · prototype

```
bool UMusicTimestampBlueprintLibrary::IsMusicTimestamp(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657922)

<a id="sym-659720"></a>

## UMusicTimestampBlueprintLibrary::GetMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTimestamp.h, строка 24 · prototype

```
FMusicTimestamp UMusicTimestampBlueprintLibrary::GetMusicTimestamp(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0658.md#sym-657923)

<a id="sym-659721"></a>

## HarmonixMetasound::FMusicTransportEventStream::FMusicTransportEventStream

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 42 · prototype

```
UE_API HarmonixMetasound::FMusicTransportEventStream::FMusicTransportEventStream(const Metasound::FOperatorSettings & InSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-659722"></a>

## HarmonixMetasound::FMusicTransportEventStream::AddTransportRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 44 · prototype

```
UE_API void HarmonixMetasound::FMusicTransportEventStream::AddTransportRequest(EMusicPlayerTransportRequest InRequest,int32 AtSampleIndex)
```

[Разбор связанной реализации](symbols-0658.md#sym-657925)

<a id="sym-659723"></a>

## HarmonixMetasound::FMusicTransportEventStream::AddSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 45 · prototype

```
UE_API void HarmonixMetasound::FMusicTransportEventStream::AddSeekRequest(int32 AtSampleIndex,const FMusicSeekTarget & Target)
```

[Разбор связанной реализации](symbols-0658.md#sym-657927)

<a id="sym-659724"></a>

## HarmonixMetasound::FMusicTransportEventStream::AdvanceBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 48 · prototype

```
UE_API void HarmonixMetasound::FMusicTransportEventStream::AdvanceBlock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657929)

Комментарий исходника

```
Advance internal frame counters by block size.
```

<a id="sym-659725"></a>

## HarmonixMetasound::FMusicTransportEventStream::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 50 · prototype

```
UE_API void HarmonixMetasound::FMusicTransportEventStream::Reset()
```

[Разбор связанной реализации](symbols-0658.md#sym-657930)

<a id="sym-659726"></a>

## HarmonixMetasound::FMusicTransportEventStream::FRequestEvent::operator <

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 56 · function

```
bool HarmonixMetasound::FMusicTransportEventStream::FRequestEvent::operator <(const FRequestEvent & other)
```

Результат определяет оператор < для левого операнда SampleIndex и правого операнда other.SampleIndex.

AST · строки 56–56

```
56 Возвращает SampleIndex < other.SampleIndex
```

<a id="sym-659727"></a>

## HarmonixMetasound::FMusicTransportEventStream::GetTransportEventsInBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 60 · function

```
const FEventList & HarmonixMetasound::FMusicTransportEventStream::GetTransportEventsInBlock() const
```

Границы Ctags · строки 60–60

```
60 Возвращает TransportEventsThisBlock
```

<a id="sym-659728"></a>

## HarmonixMetasound::FMusicTransportEventStream::GetNextSeekDestination

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 62 · function

```
const FMusicSeekTarget & HarmonixMetasound::FMusicTransportEventStream::GetNextSeekDestination() const
```

Границы Ctags · строки 62–62

```
62 Возвращает NextSeekDestination
```

<a id="sym-659729"></a>

## HarmonixMetasound::FMusicTransportEventStream::GetLastTransportStateRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 66 · function

```
EMusicPlayerTransportRequest HarmonixMetasound::FMusicTransportEventStream::GetLastTransportStateRequest() const
```

AST · строки 66–66

```
66 Возвращает LastTransportStateRequest
```

<a id="sym-659730"></a>

## HarmonixMetasound::MusicPlayerTransportStateToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 95 · prototype

```
FString HarmonixMetasound::MusicPlayerTransportStateToString(EMusicPlayerTransportState State)
```

[Разбор связанной реализации](symbols-0658.md#sym-657940)

<a id="sym-659731"></a>

## HarmonixMetasound::FMusicTransportControllable::FMusicTransportControllable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 100 · prototype

```
UE_API HarmonixMetasound::FMusicTransportControllable::FMusicTransportControllable(EMusicPlayerTransportState InitialState)
```

[Разбор связанной реализации](symbols-0658.md#sym-657931)

<a id="sym-659732"></a>

## HarmonixMetasound::FMusicTransportControllable::Init

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 103 · prototype

```
UE_API void HarmonixMetasound::FMusicTransportControllable::Init(const FMusicTransportEventStream & TransportEventStream,FTransportInitFn && InitFn)
```

[Разбор связанной реализации](symbols-0658.md#sym-657932)

<a id="sym-659733"></a>

## HarmonixMetasound::FMusicTransportControllable::GetTransportState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 105 · function

```
EMusicPlayerTransportState HarmonixMetasound::FMusicTransportControllable::GetTransportState() const
```

AST · строки 105–105

```
105 Возвращает TransportState
```

<a id="sym-659734"></a>

## HarmonixMetasound::FMusicTransportControllable::SetTransportState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 106 · function

```
void HarmonixMetasound::FMusicTransportControllable::SetTransportState(EMusicPlayerTransportState NewState)
```

Выполняет присваивание TransportState из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в TransportState значение NewState
```

<a id="sym-659735"></a>

## HarmonixMetasound::FMusicTransportControllable::GetNextTransportState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 107 · prototype

```
UE_API EMusicPlayerTransportState HarmonixMetasound::FMusicTransportControllable::GetNextTransportState(EMusicPlayerTransportState DesiredState) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657933)

<a id="sym-659736"></a>

## HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 112 · prototype

```
UE_API void HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans(FMusicTransportEventStreamReadRef & InTransportPin,int32 InBlockSize,TransportSpanProcessor & Callback)
```

[Разбор связанной реализации](symbols-0658.md#sym-657934)

<a id="sym-659737"></a>

## HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 113 · prototype

```
UE_API void HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans(FMusicTransportEventStreamReadRef & InTransportPin,int32 InBlockSize,TransportSpanProcessor & Callback,TransportSpanPostProcessor & PostProcessor)
```

[Разбор связанной реализации](symbols-0658.md#sym-657936)

<a id="sym-659738"></a>

## HarmonixMetasound::FMusicTransportControllable::StateToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 115 · prototype

```
UE_API FString HarmonixMetasound::FMusicTransportControllable::StateToString(EMusicPlayerTransportState S)
```

[Разбор связанной реализации](symbols-0658.md#sym-657937)

<a id="sym-659739"></a>

## HarmonixMetasound::FMusicTransportControllable::GetDesiredState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 118 · prototype

```
UE_API EMusicPlayerTransportState HarmonixMetasound::FMusicTransportControllable::GetDesiredState(EMusicPlayerTransportRequest Request) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657938)

<a id="sym-659740"></a>

## HarmonixMetasound::FMusicTransportControllable::IsEffectivelyStopped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 120 · prototype

```
UE_API bool HarmonixMetasound::FMusicTransportControllable::IsEffectivelyStopped() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657939)

<a id="sym-659741"></a>

## HarmonixMetasound::FMusicTransportControllable::ReceivedSeekWhileStopped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/MusicTransport.h, строка 122 · function

```
bool HarmonixMetasound::FMusicTransportControllable::ReceivedSeekWhileStopped() const
```

AST · строки 122–122

```
122 Возвращает bReceivedSeekWhileStopped
```

<a id="sym-659742"></a>

## UTimeSignatureBlueprintLibrary::IsTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/TimeSignature.h, строка 20 · prototype

```
bool UTimeSignatureBlueprintLibrary::IsTimeSignature(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657941)

<a id="sym-659743"></a>

## UTimeSignatureBlueprintLibrary::GetTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/DataTypes/TimeSignature.h, строка 23 · prototype

```
FTimeSignature UTimeSignatureBlueprintLibrary::GetTimeSignature(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0658.md#sym-657942)

<a id="sym-659744"></a>

## Harmonix::Midi::Ops::FMidiChannelFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiChannelFilter.h, строка 25 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiChannelFilter::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream)
```

[Разбор связанной реализации](symbols-0658.md#sym-657950)

Комментарий исходника

```
Pass the filtered events from the input stream to the output stream
@param InStream The MIDI stream to filter
@param OutStream The filtered MIDI stream
```

<a id="sym-659745"></a>

## Harmonix::Midi::Ops::FMidiChannelFilter::SetChannelEnabled

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiChannelFilter.h, строка 32 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiChannelFilter::SetChannelEnabled(uint8 Channel,bool Enabled)
```

[Разбор связанной реализации](symbols-0658.md#sym-657952)

Комментарий исходника

```
Enable or disable a channel (or all channels)
@param Channel The MIDI channel (1-16, 0 is all channels)
@param Enabled Whether the channel(s) should be enabled
```

<a id="sym-659746"></a>

## Harmonix::Midi::Ops::FMidiChannelFilter::GetChannelEnabled

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiChannelFilter.h, строка 39 · prototype

```
UE_API bool Harmonix::Midi::Ops::FMidiChannelFilter::GetChannelEnabled(uint8 Channel) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657953)

Комментарий исходника

```
Find out if a channel is enabled
@param Channel The MIDI channel (1-16, 0 is all channels)
@return true if the channel is (or all channels are) enabled
```

<a id="sym-659747"></a>

## Harmonix::Midi::Ops::FMidiNoteFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiNoteFilter.h, строка 26 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiNoteFilter::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream)
```

[Разбор связанной реализации](symbols-0658.md#sym-657954)

Комментарий исходника

```
Pass the filtered events from the input stream to the output stream
@param InStream The MIDI stream to filter
@param OutStream The filtered MIDI stream
```

<a id="sym-659748"></a>

## Harmonix::Midi::Ops::MidiChannelToBitmask

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiOps.h, строка 21 · prototype

```
uint16 Harmonix::Midi::Ops::MidiChannelToBitmask(uint8 MidiChannel)
```

[Разбор связанной реализации](symbols-0658.md#sym-657956)

Комментарий исходника

```
Get a bitmask from a MIDI channel number (e.g. for use when creating a bitfield for disabling/enabling channels)
@param MidiChannel The MIDI channel (1-16, or 0 for all)
@return The bitmask for the channel(s)
```

<a id="sym-659749"></a>

## Harmonix::Midi::Ops::FMidiStreamWriter::FMidiStreamWriter

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiStreamWriter.h, строка 24 · prototype

```
UE_API Harmonix::Midi::Ops::FMidiStreamWriter::FMidiStreamWriter(TUniquePtr<FArchive> && Archive)
```

[Разбор связанной реализации](symbols-0658.md#sym-657957)

<a id="sym-659750"></a>

## Harmonix::Midi::Ops::FMidiStreamWriter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiStreamWriter.h, строка 32 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiStreamWriter::Process(const HarmonixMetasound::FMidiStream & InStream)
```

Комментарий исходника

```
Writes the midi events in the midi stream
Midi events are appended to the existing midi events

@param InStream The MIDI stream to read from
```

<a id="sym-659751"></a>

## Harmonix::Midi::Ops::FMidiStreamWriter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiStreamWriter.h, строка 40 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiStreamWriter::Process(const HarmonixMetasound::FMidiStream & InStream,int32 FirstTickToProcess,int32 LastTickToProcess)
```

Комментарий исходника

```
Writes the midi events in the midi stream
Midi events are appended to the existing midi events

@param InStream The MIDI stream to read from
```

<a id="sym-659752"></a>

## Harmonix::Midi::Ops::FMidiTrackFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiTrackFilter.h, строка 24 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiTrackFilter::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream)
```

[Разбор связанной реализации](symbols-0658.md#sym-657960)

Комментарий исходника

```
Pass the filtered events from the input stream to the output stream
@param InStream The MIDI stream to filter
@param OutStream The filtered MIDI stream
```

<a id="sym-659753"></a>

## Harmonix::Midi::Ops::FMidiTrackFilter::SetTrackRange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/MidiTrackFilter.h, строка 33 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiTrackFilter::SetTrackRange(uint16 InMinTrackIdx,uint16 InMaxTrackIdx,bool InIncludeConductorTrack)
```

[Разбор связанной реализации](symbols-0658.md#sym-657962)

Комментарий исходника

```
Set the range of tracks to include. Track 0 is reserved as the "conductor" track, which only contains timing information.
The first track with notes and other messages on it will be track 1. 
@param InMinTrackIdx The first track to include in the range of tracks (inclusive).
@param InMaxTrackIdx The last track to include in th range of tracks (inclusive).
@param InIncludeConductorTrack Whether or not to include the conductor track (track 0)
```

<a id="sym-659754"></a>

## Harmonix::Midi::Ops::FPulseGenerator::~FPulseGenerator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 20 · prototype

```
Harmonix::Midi::Ops::FPulseGenerator::~FPulseGenerator()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659755"></a>

## Harmonix::Midi::Ops::FPulseGenerator::Enable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 22 · prototype

```
UE_API void Harmonix::Midi::Ops::FPulseGenerator::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-0658.md#sym-657963)

<a id="sym-659756"></a>

## Harmonix::Midi::Ops::FPulseGenerator::SetInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 27 · prototype

```
UE_API void Harmonix::Midi::Ops::FPulseGenerator::SetInterval(const FMusicTimeInterval & NewInterval)
```

[Разбор связанной реализации](symbols-0658.md#sym-657964)

Комментарий исходника

```
Set the interval for each pulse in Musical Time.
```

<a id="sym-659757"></a>

## Harmonix::Midi::Ops::FPulseGenerator::GetInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 28 · function

```
FMusicTimeInterval Harmonix::Midi::Ops::FPulseGenerator::GetInterval() const
```

AST · строки 28–28

```
28 Возвращает Interval
```

<a id="sym-659758"></a>

## Harmonix::Midi::Ops::FPulseGenerator::SetDutyCycle

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 39 · prototype

```
UE_API void Harmonix::Midi::Ops::FPulseGenerator::SetDutyCycle(float InDutyCycle)
```

[Разбор связанной реализации](symbols-0658.md#sym-657965)

Комментарий исходника

```
Set the Duty Cycle of the pulse

The Duty Cycle defines the duration of the pulse as a percentage of the Interval.

for example:
- Duty Cycle = 1.0: pulse will span the entire length of the interval
- Duty Cycle = 0.5: pulse will span half the length of the interval
```

<a id="sym-659759"></a>

## Harmonix::Midi::Ops::FPulseGenerator::GetDutyCycle

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 40 · function

```
float Harmonix::Midi::Ops::FPulseGenerator::GetDutyCycle() const
```

AST · строки 40–40

```
40 Возвращает DutyCycle
```

<a id="sym-659760"></a>

## Harmonix::Midi::Ops::FPulseGenerator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 42 · prototype

```
UE_API void Harmonix::Midi::Ops::FPulseGenerator::Reset()
```

[Разбор связанной реализации](symbols-0658.md#sym-657966)

<a id="sym-659761"></a>

## Harmonix::Midi::Ops::FPulseGenerator::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 50 · prototype

```
UE_API void Harmonix::Midi::Ops::FPulseGenerator::Process(const HarmonixMetasound::FMidiClock & MidiClock,const TFunctionRef<void (const FPulseInfo &)> & TriggerPulseOn,const TFunctionRef<void (const FPulseInfo &)> & TriggerPulseOff)
```

[Разбор связанной реализации](symbols-0658.md#sym-657967)

<a id="sym-659762"></a>

## Harmonix::Midi::Ops::FPulseGenerator::FPulse::On

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 78 · function

```
FPulse Harmonix::Midi::Ops::FPulseGenerator::FPulse::On(const FMusicTimestamp & Timestamp)
```

AST · строки 78–81

```
80 Возвращает FPulse{ Timestamp, EType::On }
```

<a id="sym-659763"></a>

## Harmonix::Midi::Ops::FPulseGenerator::FPulse::Off

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 83 · function

```
FPulse Harmonix::Midi::Ops::FPulseGenerator::FPulse::Off(const FMusicTimestamp & Timestamp)
```

AST · строки 83–86

```
85 Возвращает FPulse{ Timestamp, EType::Off }
```

<a id="sym-659764"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::~FMidiPulseGenerator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 95 · prototype

```
Harmonix::Midi::Ops::FMidiPulseGenerator::~FMidiPulseGenerator()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659765"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 105 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiPulseGenerator::Reset()
```

[Разбор связанной реализации](symbols-0658.md#sym-657968)

<a id="sym-659766"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 107 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiPulseGenerator::Process(const HarmonixMetasound::FMidiClock & MidiClock,HarmonixMetasound::FMidiStream & OutStream)
```

[Разбор связанной реализации](symbols-0658.md#sym-657969)

<a id="sym-659767"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 110 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOn(const int32 BlockFrameIndex,const int32 PulseTick,HarmonixMetasound::FMidiStream & OutStream)
```

[Разбор связанной реализации](symbols-0658.md#sym-657972)

<a id="sym-659768"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/PulseGenerator.h, строка 111 · prototype

```
UE_API void Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOff(const int32 BlockFrameIndex,const int32 PulseTick,HarmonixMetasound::FMidiStream & OutStream)
```

[Разбор связанной реализации](symbols-0658.md#sym-657973)

<a id="sym-659769"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/StuckNoteGuard.h, строка 25 · prototype

```
UE_API void Harmonix::Midi::Ops::FStuckNoteGuard::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream,const FIncludeNotePredicate & Predicate)
```

[Разбор связанной реализации](symbols-0658.md#sym-657974)

Комментарий исходника

```
Track incoming note messages and send note offs for notes that would have become "stuck" because the caller's filter changed.
@param InStream The input MIDI stream
@param OutStream The output MIDI stream
@param Predicate The predicate which indicates whether an event is still included in the caller's filter
```

<a id="sym-659770"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::UnstickNotes

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/StuckNoteGuard.h, строка 34 · prototype

```
UE_API void Harmonix::Midi::Ops::FStuckNoteGuard::UnstickNotes(const HarmonixMetasound::FMidiStream & StreamToCompare,const FUnstickNoteFn & UnstickNoteFn)
```

[Разбор связанной реализации](symbols-0658.md#sym-657975)

Комментарий исходника

```
If any active notes we're tracking are no longer present in the input stream, trigger a function so the caller can turn them off.
@param StreamToCompare The stream to use to check whether an active note has disappeared
@param UnstickNoteFn The function to call when an active note has disappeared from the incoming stream
```

<a id="sym-659771"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MidiOps/StuckNoteGuard.h, строка 37 · prototype

```
void Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes(const HarmonixMetasound::FMidiStream & InStream,const FIncludeNotePredicate & Predicate)
```

[Разбор связанной реализации](symbols-0658.md#sym-657977)

<a id="sym-659772"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMusicClockBeatEvent,int,BeatNumber,int,BeatInBar)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FMusicClockBeatEvent,int,BeatNumber,int,BeatInBar). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-659773"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMusicClockBarEvent,int,BarNumber)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FMusicClockBarEvent,int,BarNumber). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-659774"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMusicClockSectionEvent,const FString &,SectionName,float,SectionStartMs,float,SectionLengthMs)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FMusicClockSectionEvent,const FString &,SectionName,float,SectionStartMs,float,SectionLengthMs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-659775"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMusicClockPlayStateEvent,EMusicClockState,State)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FMusicClockPlayStateEvent,EMusicClockState,State). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-659776"></a>

## UMusicClock::UMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 38 · prototype

```
UE_API UMusicClock::UMusicClock()
```

Реализация для этой записи пока не установлена.

<a id="sym-659777"></a>

## UMusicClock::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 39 · prototype

```
UE_API void UMusicClock::BeginDestroy()
```

[Разбор связанной реализации](symbols-0658.md#sym-657981)

<a id="sym-659778"></a>

## UMusicClock::SetSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 43 · prototype

```
UE_API void UMusicClock::SetSource(const TScriptInterface<IMusicSource> & InSource)
```

[Разбор связанной реализации](symbols-0658.md#sym-657982)

Комментарий исходника

```
Bind this clock to a music source. The clock becomes a read-only view into that source.
```

<a id="sym-659779"></a>

## UMusicClock::GetSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 47 · prototype

```
UE_API TScriptInterface<IMusicSource> UMusicClock::GetSource() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657983)

Комментарий исходника

```
Get the source this clock is bound to.
```

<a id="sym-659780"></a>

## UMusicClock::UpdateForGameFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 54 · prototype

```
UE_API void UMusicClock::UpdateForGameFrame()
```

[Разбор связанной реализации](symbols-0658.md#sym-657985)

Комментарий исходника

```
Update the clock for the current game frame.
Called by the update subsystem. Pulls position from the source,
computes deltas, and broadcasts events.
```

<a id="sym-659781"></a>

## UMusicClock::GetState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 60 · prototype

```
UE_API EMusicClockState UMusicClock::GetState() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657986)

Комментарий исходника

```
Get the current clock state (Stopped, Paused, Running).
```

<a id="sym-659782"></a>

## UMusicClock::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 66 · prototype

```
UE_API const FMidiSongPos & UMusicClock::GetCurrentSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657987)

Комментарий исходника

```
Get the current musical position for this frame.
```

<a id="sym-659783"></a>

## UMusicClock::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 70 · prototype

```
UE_API const FMidiSongPos & UMusicClock::GetPreviousSongPos() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657988)

Комментарий исходника

```
Get the previous frame's musical position.
```

<a id="sym-659784"></a>

## UMusicClock::GetSecondsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 74 · prototype

```
UE_API float UMusicClock::GetSecondsIncludingCountIn() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657989)

Комментарий исходника

```
Time from the beginning of the authored music content, including count-in/pickup bars.
```

<a id="sym-659785"></a>

## UMusicClock::GetSecondsFromBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 78 · prototype

```
UE_API float UMusicClock::GetSecondsFromBarOne() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657990)

Комментарий исходника

```
Time from Bar 1 Beat 1 (the classic "start of the song"), excluding count-in/pickup.
```

<a id="sym-659786"></a>

## UMusicClock::GetBarsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 82 · prototype

```
UE_API float UMusicClock::GetBarsIncludingCountIn() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657991)

Комментарий исходника

```
Fractional total bars from the beginning, including count-in.
```

<a id="sym-659787"></a>

## UMusicClock::GetBeatsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 86 · prototype

```
UE_API float UMusicClock::GetBeatsIncludingCountIn() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657992)

Комментарий исходника

```
Fractional total beats from the beginning, including count-in.
```

<a id="sym-659788"></a>

## UMusicClock::GetCurrentTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 93 · prototype

```
UE_API FMusicTimestamp UMusicClock::GetCurrentTimestamp() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657993)

Комментарий исходника

```
Get the current musical timestamp (Bar + Beat).
Bar 1, Beat 1.0 is the beginning of the song after count-in.
```

<a id="sym-659789"></a>

## UMusicClock::GetCurrentTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 99 · prototype

```
UE_API float UMusicClock::GetCurrentTempo() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657994)

Комментарий исходника

```
Current tempo in MIDI quarter notes per minute.
```

<a id="sym-659790"></a>

## UMusicClock::GetCurrentBeatsPerMinute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 103 · prototype

```
UE_API float UMusicClock::GetCurrentBeatsPerMinute() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657995)

Комментарий исходника

```
Current BPM in true beats (not quarter notes).
```

<a id="sym-659791"></a>

## UMusicClock::GetCurrentBeatsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 107 · prototype

```
UE_API float UMusicClock::GetCurrentBeatsPerSecond() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657996)

Комментарий исходника

```
Current beats per second, accounting for tempo, time signature, and speed.
```

<a id="sym-659792"></a>

## UMusicClock::GetCurrentBarsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 111 · prototype

```
UE_API float UMusicClock::GetCurrentBarsPerSecond() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657997)

Комментарий исходника

```
Current bars per second, accounting for tempo, time signature, and speed.
```

<a id="sym-659793"></a>

## UMusicClock::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 115 · prototype

```
UE_API float UMusicClock::GetCurrentClockAdvanceRate() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657998)

Комментарий исходника

```
Current playback speed multiplier from the source.
```

<a id="sym-659794"></a>

## UMusicClock::GetCurrentTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 119 · prototype

```
UE_API void UMusicClock::GetCurrentTimeSignature(int & OutNumerator,int & OutDenominator) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657999)

Комментарий исходника

```
Get the current time signature as numerator and denominator.
```

<a id="sym-659795"></a>

## UMusicClock::GetCurrentSectionName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 125 · prototype

```
UE_API FString UMusicClock::GetCurrentSectionName() const
```

[Разбор связанной реализации](symbols-0658.md#sym-658000)

Комментарий исходника

```
Name of the current song section (from MIDI section markers).
```

<a id="sym-659796"></a>

## UMusicClock::GetCurrentSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 129 · prototype

```
UE_API int32 UMusicClock::GetCurrentSectionIndex() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658001)

Комментарий исходника

```
Index of the current section in the section map.
```

<a id="sym-659797"></a>

## UMusicClock::GetCurrentSectionStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 133 · prototype

```
UE_API float UMusicClock::GetCurrentSectionStartMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658002)

Комментарий исходника

```
Start time of the current section in milliseconds.
```

<a id="sym-659798"></a>

## UMusicClock::GetCurrentSectionLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 137 · prototype

```
UE_API float UMusicClock::GetCurrentSectionLengthMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658003)

Комментарий исходника

```
Length of the current section in milliseconds.
```

<a id="sym-659799"></a>

## UMusicClock::GetDistanceFromCurrentBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 144 · prototype

```
UE_API float UMusicClock::GetDistanceFromCurrentBeat() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658004)

Комментарий исходника

```
Fractional distance past the most recent beat (0.0 = exactly on beat).
```

<a id="sym-659800"></a>

## UMusicClock::GetDistanceToNextBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 148 · prototype

```
UE_API float UMusicClock::GetDistanceToNextBeat() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658005)

Комментарий исходника

```
Fractional distance until the next beat (0.0 = exactly on next beat).
```

<a id="sym-659801"></a>

## UMusicClock::GetDistanceToClosestBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 152 · prototype

```
UE_API float UMusicClock::GetDistanceToClosestBeat() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658006)

Комментарий исходника

```
Fractional distance to the closest beat (past or future), always <= 0.5.
```

<a id="sym-659802"></a>

## UMusicClock::GetDistanceFromCurrentBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 156 · prototype

```
UE_API float UMusicClock::GetDistanceFromCurrentBar() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658007)

Комментарий исходника

```
Fractional distance past the most recent bar (0.0 = exactly on bar).
```

<a id="sym-659803"></a>

## UMusicClock::GetDistanceToNextBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 160 · prototype

```
UE_API float UMusicClock::GetDistanceToNextBar() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658008)

Комментарий исходника

```
Fractional distance until the next bar.
```

<a id="sym-659804"></a>

## UMusicClock::GetDistanceToClosestBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 164 · prototype

```
UE_API float UMusicClock::GetDistanceToClosestBar() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658009)

Комментарий исходника

```
Fractional distance to the closest bar (past or future), always <= 0.5.
```

<a id="sym-659805"></a>

## UMusicClock::GetDeltaBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 170 · prototype

```
UE_API float UMusicClock::GetDeltaBar() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658010)

Комментарий исходника

```
Fractional bars advanced this frame.
```

<a id="sym-659806"></a>

## UMusicClock::GetDeltaBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 174 · prototype

```
UE_API float UMusicClock::GetDeltaBeat() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658011)

Комментарий исходника

```
Fractional beats advanced this frame.
```

<a id="sym-659807"></a>

## UMusicClock::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 180 · prototype

```
UE_API bool UMusicClock::LoopedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658012)

Комментарий исходника

```
Whether the source crossed a loop boundary this frame.
```

<a id="sym-659808"></a>

## UMusicClock::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 184 · prototype

```
UE_API bool UMusicClock::SeekedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658013)

Комментарий исходника

```
Whether the source performed a non-contiguous time jump this frame.
```

<a id="sym-659809"></a>

## UMusicClock::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 190 · prototype

```
UE_API bool UMusicClock::IsLooping() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658014)

Комментарий исходника

```
Whether the source is looping.
```

<a id="sym-659810"></a>

## UMusicClock::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 194 · prototype

```
UE_API float UMusicClock::GetLoopStartMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658015)

Комментарий исходника

```
Start of loop region in ms. Only meaningful if IsLooping().
```

<a id="sym-659811"></a>

## UMusicClock::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 198 · prototype

```
UE_API float UMusicClock::GetLoopLengthMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658016)

Комментарий исходника

```
Length of loop region in ms. Only meaningful if IsLooping().
```

<a id="sym-659812"></a>

## UMusicClock::GetSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 203 · prototype

```
UE_API const ISongMapEvaluator * UMusicClock::GetSongMaps() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658017)

Комментарий исходника

```
Get the song maps from the bound source, for time<->beat conversions.
```

<a id="sym-659813"></a>

## UMusicClock::GetSongLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 209 · prototype

```
UE_API float UMusicClock::GetSongLengthMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658018)

Комментарий исходника

```
Total length of the song in milliseconds.
```

<a id="sym-659814"></a>

## UMusicClock::GetSongRemainingMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 213 · prototype

```
UE_API float UMusicClock::GetSongRemainingMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658019)

Комментарий исходника

```
Remaining time until the end of the song in milliseconds.
```

<a id="sym-659815"></a>

## UMusicClock::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 219 · prototype

```
UE_API TOptional<FVector> UMusicClock::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658020)

Комментарий исходника

```
Get the world-space location of the audio source, if available.
```

<a id="sym-659816"></a>

## UMusicClock::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 236 · prototype

```
UE_API FString UMusicClock::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658021)

<a id="sym-659817"></a>

## UMusicClock::GetValidSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 248 · prototype

```
IMusicSource * UMusicClock::GetValidSource() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657984)

Комментарий исходника

```
Get the source if still alive, or nullptr.
```

<a id="sym-659818"></a>

## UMusicClock::UpdatePlaybackRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 277 · prototype

```
UE_API void UMusicClock::UpdatePlaybackRate(const FMidiSongPos & SongPos,float InClockAdvanceRate)
```

[Разбор связанной реализации](symbols-0659.md#sym-658022)

Комментарий исходника

```
Update cached tempo, time signature, and derived rates when the song position changes.
```

<a id="sym-659819"></a>

## UMusicClock::BroadcastSongPosChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/MusicClock.h, строка 280 · prototype

```
UE_API void UMusicClock::BroadcastSongPosChanges()
```

[Разбор связанной реализации](symbols-0659.md#sym-658023)

Комментарий исходника

```
Broadcast beat, bar, and section events if thresholds were crossed this frame.
```

<a id="sym-659820"></a>

## Harmonix::ITimeSource::~ITimeSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 36 · function

```
Harmonix::ITimeSource::~ITimeSource()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-659821"></a>

## Harmonix::ITimeSource::SourceEventFromStateTransition

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 47 · prototype

```
UE_API ESourceEvent Harmonix::ITimeSource::SourceEventFromStateTransition(ESourceState PrevState,ESourceState NewState)
```

[Разбор связанной реализации](symbols-0659.md#sym-658024)

Комментарий исходника

```
Determine the source event from a given state transition

e.g. Stopped => Running, return ESourceEvent::Start

@param PrevState 
@param NewState 
@return The source event representing the state transition
```

<a id="sym-659822"></a>

## Harmonix::ITimeSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 50 · prototype

```
FString Harmonix::ITimeSource::GetDisplayName() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659823"></a>

## Harmonix::ITimeSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 53 · prototype

```
TOptional<FVector> Harmonix::ITimeSource::TryGetAudioSourceLocation() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659824"></a>

## Harmonix::ITimeSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 61 · prototype

```
void Harmonix::ITimeSource::Update()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659825"></a>

## Harmonix::ITimeSource::GetCurrentTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 69 · prototype

```
double Harmonix::ITimeSource::GetCurrentTime() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659826"></a>

## Harmonix::ITimeSource::GetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 76 · prototype

```
float Harmonix::ITimeSource::GetSpeed() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659827"></a>

## Harmonix::ITimeSource::GetCurrentSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 83 · prototype

```
ESourceState Harmonix::ITimeSource::GetCurrentSourceState() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659828"></a>

## Harmonix::ITimeSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 92 · prototype

```
ESourceEvent Harmonix::ITimeSource::GetLatestSourceEvent() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659829"></a>

## Harmonix::ITimeSource::RequestStart

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 98 · function

```
void Harmonix::ITimeSource::RequestStart(float StartTime=0.f)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-659830"></a>

## Harmonix::ITimeSource::RequestStop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 99 · function

```
void Harmonix::ITimeSource::RequestStop()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-659831"></a>

## Harmonix::ITimeSource::RequestPause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 100 · function

```
void Harmonix::ITimeSource::RequestPause()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-659832"></a>

## Harmonix::ITimeSource::RequestContinue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 101 · function

```
void Harmonix::ITimeSource::RequestContinue()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-659833"></a>

## Harmonix::ITimeSource::RequestSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 104 · function

```
void Harmonix::ITimeSource::RequestSeek(float TimeInSeconds)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-659834"></a>

## Harmonix::ITimeSource::RequestSetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/TimeSource.h, строка 107 · function

```
void Harmonix::ITimeSource::RequestSetSpeed(float InSpeed)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-659835"></a>

## Harmonix::FWorldTimeSourceController::FWorldTimeSourceController

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 23 · prototype

```
Harmonix::FWorldTimeSourceController::FWorldTimeSourceController(UObject * InContextObj)
```

[Разбор связанной реализации](symbols-0659.md#sym-658025)

<a id="sym-659836"></a>

## Harmonix::FWorldTimeSourceController::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 25 · prototype

```
FString Harmonix::FWorldTimeSourceController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658026)

<a id="sym-659837"></a>

## Harmonix::FWorldTimeSourceController::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 27 · prototype

```
TOptional<FVector> Harmonix::FWorldTimeSourceController::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658027)

<a id="sym-659838"></a>

## Harmonix::FWorldTimeSourceController::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 29 · prototype

```
void Harmonix::FWorldTimeSourceController::Update()
```

[Разбор связанной реализации](symbols-0659.md#sym-658029)

<a id="sym-659839"></a>

## Harmonix::FWorldTimeSourceController::GetCurrentSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 31 · prototype

```
ESourceState Harmonix::FWorldTimeSourceController::GetCurrentSourceState() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658030)

<a id="sym-659840"></a>

## Harmonix::FWorldTimeSourceController::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 33 · prototype

```
ESourceEvent Harmonix::FWorldTimeSourceController::GetLatestSourceEvent() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658031)

<a id="sym-659841"></a>

## Harmonix::FWorldTimeSourceController::GetCurrentTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 35 · prototype

```
double Harmonix::FWorldTimeSourceController::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658032)

<a id="sym-659842"></a>

## Harmonix::FWorldTimeSourceController::GetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 37 · prototype

```
float Harmonix::FWorldTimeSourceController::GetSpeed() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658033)

<a id="sym-659843"></a>

## Harmonix::FWorldTimeSourceController::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 40 · prototype

```
void Harmonix::FWorldTimeSourceController::SetSpeed(float InSpeed)
```

[Разбор связанной реализации](symbols-0659.md#sym-658034)

Комментарий исходника

```
Set the playback speed multiplier. Clamped to [0.01, 10.0].
```

<a id="sym-659844"></a>

## Harmonix::FWorldTimeSourceController::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 43 · prototype

```
void Harmonix::FWorldTimeSourceController::Start(float StartTime=0.0f)
```

[Разбор связанной реализации](symbols-0659.md#sym-658035)

Комментарий исходника

```
Start playback from the given time in seconds.
```

<a id="sym-659845"></a>

## Harmonix::FWorldTimeSourceController::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 44 · prototype

```
void Harmonix::FWorldTimeSourceController::Stop()
```

[Разбор связанной реализации](symbols-0659.md#sym-658036)

<a id="sym-659846"></a>

## Harmonix::FWorldTimeSourceController::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 45 · prototype

```
void Harmonix::FWorldTimeSourceController::Pause()
```

[Разбор связанной реализации](symbols-0659.md#sym-658037)

<a id="sym-659847"></a>

## Harmonix::FWorldTimeSourceController::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 46 · prototype

```
void Harmonix::FWorldTimeSourceController::Continue()
```

[Разбор связанной реализации](symbols-0659.md#sym-658038)

<a id="sym-659848"></a>

## Harmonix::FWorldTimeSourceController::RequestStart

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 49 · function

```
void Harmonix::FWorldTimeSourceController::RequestStart(float StartTime=0.f)
```

Передаёт управление Start с аргументами StartTime. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает Start(StartTime)
```

<a id="sym-659849"></a>

## Harmonix::FWorldTimeSourceController::RequestStop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 50 · function

```
void Harmonix::FWorldTimeSourceController::RequestStop()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает Stop()
```

<a id="sym-659850"></a>

## Harmonix::FWorldTimeSourceController::RequestPause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 51 · function

```
void Harmonix::FWorldTimeSourceController::RequestPause()
```

Передаёт управление Pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает Pause()
```

<a id="sym-659851"></a>

## Harmonix::FWorldTimeSourceController::RequestContinue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 52 · function

```
void Harmonix::FWorldTimeSourceController::RequestContinue()
```

Передаёт управление Continue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает Continue()
```

<a id="sym-659852"></a>

## Harmonix::FWorldTimeSourceController::RequestSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 53 · function

```
void Harmonix::FWorldTimeSourceController::RequestSeek(float TimeInSeconds)
```

Передаёт управление Seek с аргументами TimeInSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает Seek(TimeInSeconds)
```

<a id="sym-659853"></a>

## Harmonix::FWorldTimeSourceController::RequestSetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 54 · function

```
void Harmonix::FWorldTimeSourceController::RequestSetSpeed(float InSpeed)
```

Передаёт управление SetSpeed с аргументами InSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает SetSpeed(InSpeed)
```

<a id="sym-659854"></a>

## Harmonix::FWorldTimeSourceController::Seek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 57 · prototype

```
void Harmonix::FWorldTimeSourceController::Seek(float InSeekTime)
```

[Разбор связанной реализации](symbols-0659.md#sym-658039)

Комментарий исходника

```
Seek to an absolute time position in seconds.
```

<a id="sym-659855"></a>

## Harmonix::FWorldTimeSourceController::GetDeltaTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicClock/WorldTimeSourceController.h, строка 61 · prototype

```
double Harmonix::FWorldTimeSourceController::GetDeltaTime() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658028)

<a id="sym-659856"></a>

## UMetasoundMusicSource::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 55 · prototype

```
UE_API void UMetasoundMusicSource::BeginDestroy()
```

[Разбор связанной реализации](symbols-0659.md#sym-658115)

<a id="sym-659857"></a>

## UMetasoundMusicSource::ConnectToAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 64 · prototype

```
UE_API bool UMetasoundMusicSource::ConnectToAudioComponent(UAudioComponent * InAudioComponent,FName OutputPinName="MIDI Clock")
```

[Разбор связанной реализации](symbols-0659.md#sym-658116)

Комментарий исходника

```
Connect to a Metasound on an audio component.

@param InAudioComponent   The audio component playing a MetaSound.
@param OutputPinName      The name of the MIDI Clock output pin on the MetaSound.
@return true if connection was initiated (may complete asynchronously).
```

<a id="sym-659858"></a>

## UMetasoundMusicSource::Disconnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 69 · prototype

```
UE_API void UMetasoundMusicSource::Disconnect()
```

[Разбор связанной реализации](symbols-0659.md#sym-658119)

Комментарий исходника

```
Disconnect from the Metasound and release all handles.
```

<a id="sym-659859"></a>

## UMetasoundMusicSource::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 73 · prototype

```
void UMetasoundMusicSource::Start()
```

[Разбор связанной реализации](symbols-0659.md#sym-658120)

<a id="sym-659860"></a>

## UMetasoundMusicSource::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 74 · prototype

```
void UMetasoundMusicSource::Pause()
```

[Разбор связанной реализации](symbols-0659.md#sym-658121)

<a id="sym-659861"></a>

## UMetasoundMusicSource::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 75 · prototype

```
void UMetasoundMusicSource::Continue()
```

[Разбор связанной реализации](symbols-0659.md#sym-658122)

<a id="sym-659862"></a>

## UMetasoundMusicSource::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 76 · prototype

```
void UMetasoundMusicSource::Stop()
```

[Разбор связанной реализации](symbols-0659.md#sym-658123)

<a id="sym-659863"></a>

## UMetasoundMusicSource::GetSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 78 · prototype

```
Harmonix::ESourceState UMetasoundMusicSource::GetSourceState() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658124)

<a id="sym-659864"></a>

## UMetasoundMusicSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 79 · prototype

```
Harmonix::ESourceEvent UMetasoundMusicSource::GetLatestSourceEvent() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658125)

<a id="sym-659865"></a>

## UMetasoundMusicSource::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 81 · prototype

```
const FMidiSongPos & UMetasoundMusicSource::GetCurrentSongPos() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658126)

<a id="sym-659866"></a>

## UMetasoundMusicSource::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 82 · prototype

```
const FMidiSongPos & UMetasoundMusicSource::GetPreviousSongPos() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658127)

<a id="sym-659867"></a>

## UMetasoundMusicSource::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 83 · prototype

```
const ISongMapEvaluator * UMetasoundMusicSource::GetCurrentSongMapEvaluator() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658128)

<a id="sym-659868"></a>

## UMetasoundMusicSource::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 84 · prototype

```
float UMetasoundMusicSource::GetCurrentClockAdvanceRate() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658129)

<a id="sym-659869"></a>

## UMetasoundMusicSource::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 86 · prototype

```
bool UMetasoundMusicSource::LoopedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658130)

<a id="sym-659870"></a>

## UMetasoundMusicSource::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 87 · prototype

```
bool UMetasoundMusicSource::SeekedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658131)

<a id="sym-659871"></a>

## UMetasoundMusicSource::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 89 · prototype

```
bool UMetasoundMusicSource::IsLooping() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658132)

<a id="sym-659872"></a>

## UMetasoundMusicSource::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 90 · prototype

```
float UMetasoundMusicSource::GetLoopStartMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658133)

<a id="sym-659873"></a>

## UMetasoundMusicSource::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 91 · prototype

```
float UMetasoundMusicSource::GetLoopLengthMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658134)

<a id="sym-659874"></a>

## UMetasoundMusicSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 93 · prototype

```
TOptional<FVector> UMetasoundMusicSource::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658135)

<a id="sym-659875"></a>

## UMetasoundMusicSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 95 · prototype

```
void UMetasoundMusicSource::Update()
```

[Разбор связанной реализации](symbols-0659.md#sym-658137)

<a id="sym-659876"></a>

## UMetasoundMusicSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 98 · prototype

```
FString UMetasoundMusicSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658136)

<a id="sym-659877"></a>

## UMetasoundMusicSource::AttemptToConnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 164 · prototype

```
UE_API bool UMetasoundMusicSource::AttemptToConnect(UAudioComponent * InAudioComponent)
```

[Разбор связанной реализации](symbols-0659.md#sym-658146)

Комментарий исходника

```
Try to create a generator handle and wire up analyzer callbacks for the watched audio component.
```

<a id="sym-659878"></a>

## UMetasoundMusicSource::DetachAllCallbacks

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 167 · prototype

```
UE_API void UMetasoundMusicSource::DetachAllCallbacks()
```

[Разбор связанной реализации](symbols-0659.md#sym-658152)

Комментарий исходника

```
Remove all generator handle callbacks.
```

<a id="sym-659879"></a>

## UMetasoundMusicSource::OnGeneratorAttached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 170 · prototype

```
void UMetasoundMusicSource::OnGeneratorAttached()
```

[Разбор связанной реализации](symbols-0659.md#sym-658153)

Комментарий исходника

```
Generator lifecycle callbacks
```

<a id="sym-659880"></a>

## UMetasoundMusicSource::OnGeneratorDetached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 171 · prototype

```
void UMetasoundMusicSource::OnGeneratorDetached()
```

[Разбор связанной реализации](symbols-0659.md#sym-658156)

<a id="sym-659881"></a>

## UMetasoundMusicSource::OnGraphSet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 172 · prototype

```
void UMetasoundMusicSource::OnGraphSet()
```

[Разбор связанной реализации](symbols-0659.md#sym-658154)

<a id="sym-659882"></a>

## UMetasoundMusicSource::OnGeneratorIOUpdatedWithChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 173 · prototype

```
void UMetasoundMusicSource::OnGeneratorIOUpdatedWithChanges(const TArray<Metasound::FVertexInterfaceChange> & VertexInterfaceChanges)
```

[Разбор связанной реализации](symbols-0659.md#sym-658155)

<a id="sym-659883"></a>

## UMetasoundMusicSource::SetClockHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 176 · prototype

```
UE_API void UMetasoundMusicSource::SetClockHistory(const UMidiClockUpdateSubsystem::FClockHistoryPtr & NewHistory)
```

[Разбор связанной реализации](symbols-0659.md#sym-658157)

Комментарий исходника

```
Set (or clear) the shared clock history ring buffer used for position smoothing.
```

<a id="sym-659884"></a>

## UMetasoundMusicSource::RefreshFromHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 179 · prototype

```
UE_API void UMetasoundMusicSource::RefreshFromHistory()
```

[Разбор связанной реализации](symbols-0659.md#sym-658138)

Комментарий исходника

```
Read the latest position from the clock history ring and apply PLL smoothing.
```

<a id="sym-659885"></a>

## UMetasoundMusicSource::UpdateSmoothedPosition

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 182 · prototype

```
UE_API void UMetasoundMusicSource::UpdateSmoothedPosition(float SmoothedTick,float SmoothedTempoMapTick)
```

[Разбор связанной реализации](symbols-0659.md#sym-658139)

Комментарий исходника

```
Apply the smoothed tick to CurrentPos for non-offset (normal or looping) playback.
```

<a id="sym-659886"></a>

## UMetasoundMusicSource::UpdateSmoothedPositionForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 185 · prototype

```
UE_API void UMetasoundMusicSource::UpdateSmoothedPositionForOffsetClock(float SmoothedTick,float SmoothedTempoMapTick)
```

[Разбор связанной реализации](symbols-0659.md#sym-658140)

Комментарий исходника

```
Apply the smoothed tick to CurrentPos for offset clock playback (clock tick != tempo map tick).
```

<a id="sym-659887"></a>

## UMetasoundMusicSource::CalculateSongPosForLoopingOrMonotonic

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 188 · prototype

```
UE_API FMidiSongPos UMetasoundMusicSource::CalculateSongPosForLoopingOrMonotonic(float AbsoluteMs,float & InOutPositionTick,bool & OutSeekDetected,bool & OutLoopDetected) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658141)

Комментарий исходника

```
Calculate song position with loop wrapping or monotonic advancement.
```

<a id="sym-659888"></a>

## UMetasoundMusicSource::CalculateSongPosForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 191 · prototype

```
UE_API FMidiSongPos UMetasoundMusicSource::CalculateSongPosForOffsetClock(float PositionMs,float ClockTickOffset,float & InOutPositionTick,bool & OutSeekDetected) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658142)

Комментарий исходника

```
Calculate song position for an offset clock with a tick delta from the tempo map.
```

<a id="sym-659889"></a>

## UMetasoundMusicSource::CheckForSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 194 · prototype

```
UE_API bool UMetasoundMusicSource::CheckForSeek(float FirstTick,float NextTick,float CurrentTempo,int32 TicksPerQuarter) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658143)

Комментарий исходника

```
Detect a seek by comparing actual tick delta to expected delta based on tempo and frame time.
```

<a id="sym-659890"></a>

## UMetasoundMusicSource::CalculateSmoothedTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 206 · prototype

```
UE_API EHistoryFailureType UMetasoundMusicSource::CalculateSmoothedTick(Metasound::FSampleCount ExpectedRenderPosSampleCount,Metasound::FSampleCount LastRenderPosSampleCount,float & SmoothedLocalTick,float & SmoothedTempoMapTick,float & CurrentSpeed,HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor & ReadCursor,float LookBehindSeconds)
```

[Разбор связанной реализации](symbols-0659.md#sym-658144)

Комментарий исходника

```
Interpolate the clock history ring buffer to find the smoothed tick at the expected render position.
```

<a id="sym-659891"></a>

## UMetasoundMusicSource::HistoryFailureTypeToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MetasoundMusicSource.h, строка 215 · prototype

```
FString UMetasoundMusicSource::HistoryFailureTypeToString(EHistoryFailureType Error)
```

[Разбор связанной реализации](symbols-0659.md#sym-658145)

<a id="sym-659892"></a>

## IMusicSource::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 42 · prototype

```
void IMusicSource::Start()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659893"></a>

## IMusicSource::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 45 · prototype

```
void IMusicSource::Pause()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659894"></a>

## IMusicSource::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 48 · prototype

```
void IMusicSource::Continue()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659895"></a>

## IMusicSource::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 51 · prototype

```
void IMusicSource::Stop()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659896"></a>

## IMusicSource::Seek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 59 · function

```
void IMusicSource::Seek(const FMusicTimestamp & Timestamp)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-659897"></a>

## IMusicSource::GetSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 64 · prototype

```
Harmonix::ESourceState IMusicSource::GetSourceState() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659898"></a>

## IMusicSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 67 · prototype

```
Harmonix::ESourceEvent IMusicSource::GetLatestSourceEvent() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659899"></a>

## IMusicSource::IsPlaying

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 71 · function

```
bool IMusicSource::IsPlaying() const
```

AST · строки 71–71

```
71 Возвращает GetSourceState() == Harmonix::ESourceState::Running
```

<a id="sym-659900"></a>

## IMusicSource::IsStopped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 75 · function

```
bool IMusicSource::IsStopped() const
```

AST · строки 75–75

```
75 Возвращает GetSourceState() == Harmonix::ESourceState::Stopped
```

<a id="sym-659901"></a>

## IMusicSource::IsPreparing

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 79 · function

```
bool IMusicSource::IsPreparing() const
```

AST · строки 79–79

```
79 Возвращает GetSourceState() == Harmonix::ESourceState::Preparing
```

<a id="sym-659902"></a>

## IMusicSource::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 84 · prototype

```
const FMidiSongPos & IMusicSource::GetCurrentSongPos() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659903"></a>

## IMusicSource::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 87 · prototype

```
const FMidiSongPos & IMusicSource::GetPreviousSongPos() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659904"></a>

## IMusicSource::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 90 · prototype

```
const ISongMapEvaluator * IMusicSource::GetCurrentSongMapEvaluator() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659905"></a>

## IMusicSource::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 93 · prototype

```
float IMusicSource::GetCurrentClockAdvanceRate() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659906"></a>

## IMusicSource::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 98 · prototype

```
bool IMusicSource::LoopedThisFrame() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659907"></a>

## IMusicSource::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 101 · prototype

```
bool IMusicSource::SeekedThisFrame() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659908"></a>

## IMusicSource::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 106 · prototype

```
bool IMusicSource::IsLooping() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659909"></a>

## IMusicSource::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 109 · prototype

```
float IMusicSource::GetLoopStartMs() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659910"></a>

## IMusicSource::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 112 · prototype

```
float IMusicSource::GetLoopLengthMs() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659911"></a>

## IMusicSource::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 122 · function

```
void IMusicSource::SetTempo(float BPM)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-659912"></a>

## IMusicSource::SetTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 130 · function

```
void IMusicSource::SetTimeSignature(int32 Numerator,int32 Denominator)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-659913"></a>

## IMusicSource::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 138 · function

```
void IMusicSource::SetSpeed(float Speed)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-659914"></a>

## IMusicSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 143 · prototype

```
TOptional<FVector> IMusicSource::TryGetAudioSourceLocation() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659915"></a>

## IMusicSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 151 · prototype

```
void IMusicSource::Update()
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659916"></a>

## IMusicSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSource.h, строка 156 · prototype

```
FString IMusicSource::GetDisplayName() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-659917"></a>

## UMusicSourceBlueprintLibrary::CreateMusicSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceBlueprintLibrary.h, строка 39 · prototype

```
UE_API TScriptInterface<IMusicSource> UMusicSourceBlueprintLibrary::CreateMusicSource(UObject * Outer,const TInstancedStruct<FMusicSourceSettings> & Settings)
```

[Разбор связанной реализации](symbols-0659.md#sym-658158)

<a id="sym-659918"></a>

## UMusicSourceBlueprintLibrary::CreateMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceBlueprintLibrary.h, строка 56 · prototype

```
UE_API UMusicClock * UMusicSourceBlueprintLibrary::CreateMusicClock(UObject * Outer,const TScriptInterface<IMusicSource> & Source)
```

[Разбор связанной реализации](symbols-0659.md#sym-658159)

<a id="sym-659919"></a>

## FMusicSourceSettings::~FMusicSourceSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceSettings.h, строка 30 · prototype

```
FMusicSourceSettings::~FMusicSourceSettings()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-659920"></a>

## FMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceSettings.h, строка 33 · prototype

```
UE_API TScriptInterface<IMusicSource> FMusicSourceSettings::CreateSource(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658160)

Комментарий исходника

```
Create the music source described by these settings and register it with the update subsystem.
```

<a id="sym-659921"></a>

## FMetasoundMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceSettings.h, строка 52 · prototype

```
UE_API TScriptInterface<IMusicSource> FMetasoundMusicSourceSettings::CreateSource(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658161)

<a id="sym-659922"></a>

## FMidiMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceSettings.h, строка 67 · prototype

```
UE_API TScriptInterface<IMusicSource> FMidiMusicSourceSettings::CreateSource(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658162)

<a id="sym-659923"></a>

## FManualMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceSettings.h, строка 91 · prototype

```
UE_API TScriptInterface<IMusicSource> FManualMusicSourceSettings::CreateSource(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658163)

<a id="sym-659924"></a>

## FOffsetMusicSourceSettings::CreateSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/MusicSourceSettings.h, строка 111 · prototype

```
UE_API TScriptInterface<IMusicSource> FOffsetMusicSourceSettings::CreateSource(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0659.md#sym-658164)

<a id="sym-659925"></a>

## UOffsetMusicSource::SetParentSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 36 · prototype

```
UE_API void UOffsetMusicSource::SetParentSource(const TScriptInterface<IMusicSource> & InParentSource)
```

[Разбор связанной реализации](symbols-0659.md#sym-658165)

Комментарий исходника

```
Set the parent source this offset reads from.
```

<a id="sym-659926"></a>

## UOffsetMusicSource::GetParentSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 40 · prototype

```
UE_API TScriptInterface<IMusicSource> UOffsetMusicSource::GetParentSource() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658166)

Комментарий исходника

```
Get the parent source.
```

<a id="sym-659927"></a>

## UOffsetMusicSource::SetOffsetMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 44 · prototype

```
UE_API void UOffsetMusicSource::SetOffsetMs(float InOffsetMs)
```

[Разбор связанной реализации](symbols-0659.md#sym-658168)

Комментарий исходника

```
Set the offset in milliseconds. Positive = ahead, negative = behind.
```

<a id="sym-659928"></a>

## UOffsetMusicSource::GetOffsetMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 48 · prototype

```
UE_API float UOffsetMusicSource::GetOffsetMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658169)

Комментарий исходника

```
Get the current offset.
```

<a id="sym-659929"></a>

## UOffsetMusicSource::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 53 · function

```
void UOffsetMusicSource::Start()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-659930"></a>

## UOffsetMusicSource::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 54 · function

```
void UOffsetMusicSource::Pause()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-659931"></a>

## UOffsetMusicSource::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 55 · function

```
void UOffsetMusicSource::Continue()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-659932"></a>

## UOffsetMusicSource::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 56 · function

```
void UOffsetMusicSource::Stop()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-659933"></a>

## UOffsetMusicSource::GetSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 58 · prototype

```
Harmonix::ESourceState UOffsetMusicSource::GetSourceState() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658170)

<a id="sym-659934"></a>

## UOffsetMusicSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 59 · prototype

```
Harmonix::ESourceEvent UOffsetMusicSource::GetLatestSourceEvent() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658171)

<a id="sym-659935"></a>

## UOffsetMusicSource::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 61 · prototype

```
const FMidiSongPos & UOffsetMusicSource::GetCurrentSongPos() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658172)

<a id="sym-659936"></a>

## UOffsetMusicSource::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 62 · prototype

```
const FMidiSongPos & UOffsetMusicSource::GetPreviousSongPos() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658173)

<a id="sym-659937"></a>

## UOffsetMusicSource::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 63 · prototype

```
const ISongMapEvaluator * UOffsetMusicSource::GetCurrentSongMapEvaluator() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658174)

<a id="sym-659938"></a>

## UOffsetMusicSource::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 64 · prototype

```
float UOffsetMusicSource::GetCurrentClockAdvanceRate() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658175)

<a id="sym-659939"></a>

## UOffsetMusicSource::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 66 · prototype

```
bool UOffsetMusicSource::LoopedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658176)

<a id="sym-659940"></a>

## UOffsetMusicSource::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 67 · prototype

```
bool UOffsetMusicSource::SeekedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658177)

<a id="sym-659941"></a>

## UOffsetMusicSource::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 69 · prototype

```
bool UOffsetMusicSource::IsLooping() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658178)

<a id="sym-659942"></a>

## UOffsetMusicSource::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 70 · prototype

```
float UOffsetMusicSource::GetLoopStartMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658179)

<a id="sym-659943"></a>

## UOffsetMusicSource::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 71 · prototype

```
float UOffsetMusicSource::GetLoopLengthMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658180)

<a id="sym-659944"></a>

## UOffsetMusicSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 73 · prototype

```
TOptional<FVector> UOffsetMusicSource::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658181)

<a id="sym-659945"></a>

## UOffsetMusicSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 75 · prototype

```
void UOffsetMusicSource::Update()
```

[Разбор связанной реализации](symbols-0659.md#sym-658183)

<a id="sym-659946"></a>

## UOffsetMusicSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 78 · prototype

```
FString UOffsetMusicSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658182)

<a id="sym-659947"></a>

## UOffsetMusicSource::GetValidParentSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/OffsetMusicSource.h, строка 90 · prototype

```
IMusicSource * UOffsetMusicSource::GetValidParentSource() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658167)

Комментарий исходника

```
Get the parent source if still alive, or nullptr.
```

<a id="sym-659948"></a>

## URuntimeMusicSource::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 32 · prototype

```
UE_API void URuntimeMusicSource::BeginDestroy()
```

[Разбор связанной реализации](symbols-0659.md#sym-658184)

<a id="sym-659949"></a>

## URuntimeMusicSource::Initialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 40 · prototype

```
UE_API void URuntimeMusicSource::Initialize(TSharedPtr<Harmonix::ITimeSource> InTimeSource,const ISongMapEvaluator * InSongMaps)
```

[Разбор связанной реализации](symbols-0659.md#sym-658185)

Комментарий исходника

```
Initialize this source with a time source and song maps.

@param InTimeSource   Provides raw elapsed time in seconds.
@param InSongMaps     Provides time<->musical position mapping. Can be null for default maps.
```

<a id="sym-659950"></a>

## URuntimeMusicSource::InitializeWithMidi

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 45 · prototype

```
UE_API void URuntimeMusicSource::InitializeWithMidi(TSharedPtr<Harmonix::ITimeSource> InTimeSource,UMidiFile * InMidiFile)
```

[Разбор связанной реализации](symbols-0659.md#sym-658186)

Комментарий исходника

```
Initialize from a MIDI file's song maps.
```

<a id="sym-659951"></a>

## URuntimeMusicSource::GetTimeSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 48 · function

```
TSharedPtr<Harmonix::ITimeSource> URuntimeMusicSource::GetTimeSource() const
```

AST · строки 48–48

```
48 Возвращает TimeSource
```

<a id="sym-659952"></a>

## URuntimeMusicSource::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 52 · prototype

```
void URuntimeMusicSource::Start()
```

[Разбор связанной реализации](symbols-0659.md#sym-658187)

<a id="sym-659953"></a>

## URuntimeMusicSource::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 53 · prototype

```
void URuntimeMusicSource::Pause()
```

[Разбор связанной реализации](symbols-0659.md#sym-658188)

<a id="sym-659954"></a>

## URuntimeMusicSource::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 54 · prototype

```
void URuntimeMusicSource::Continue()
```

[Разбор связанной реализации](symbols-0659.md#sym-658189)

<a id="sym-659955"></a>

## URuntimeMusicSource::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 55 · prototype

```
void URuntimeMusicSource::Stop()
```

[Разбор связанной реализации](symbols-0659.md#sym-658190)

<a id="sym-659956"></a>

## URuntimeMusicSource::GetSourceState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 57 · prototype

```
Harmonix::ESourceState URuntimeMusicSource::GetSourceState() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658191)

<a id="sym-659957"></a>

## URuntimeMusicSource::GetLatestSourceEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 58 · prototype

```
Harmonix::ESourceEvent URuntimeMusicSource::GetLatestSourceEvent() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658192)

<a id="sym-659958"></a>

## URuntimeMusicSource::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 60 · prototype

```
const FMidiSongPos & URuntimeMusicSource::GetCurrentSongPos() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658193)

<a id="sym-659959"></a>

## URuntimeMusicSource::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 61 · prototype

```
const FMidiSongPos & URuntimeMusicSource::GetPreviousSongPos() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658194)

<a id="sym-659960"></a>

## URuntimeMusicSource::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 62 · prototype

```
const ISongMapEvaluator * URuntimeMusicSource::GetCurrentSongMapEvaluator() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658195)

<a id="sym-659961"></a>

## URuntimeMusicSource::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 63 · prototype

```
float URuntimeMusicSource::GetCurrentClockAdvanceRate() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658196)

<a id="sym-659962"></a>

## URuntimeMusicSource::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 65 · prototype

```
bool URuntimeMusicSource::LoopedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658197)

<a id="sym-659963"></a>

## URuntimeMusicSource::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 66 · prototype

```
bool URuntimeMusicSource::SeekedThisFrame() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658198)

<a id="sym-659964"></a>

## URuntimeMusicSource::IsLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 68 · prototype

```
bool URuntimeMusicSource::IsLooping() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658199)

<a id="sym-659965"></a>

## URuntimeMusicSource::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 69 · prototype

```
float URuntimeMusicSource::GetLoopStartMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658200)

<a id="sym-659966"></a>

## URuntimeMusicSource::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 70 · prototype

```
float URuntimeMusicSource::GetLoopLengthMs() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658201)

<a id="sym-659967"></a>

## URuntimeMusicSource::SetLoopRegionByBars

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 78 · prototype

```
UE_API void URuntimeMusicSource::SetLoopRegionByBars(int32 StartBar,int32 NumBars)
```

[Разбор связанной реализации](symbols-0659.md#sym-658202)

Комментарий исходника

```
Set a loop region by musical time.
@param StartBar   The bar to start looping at (1-based, where Bar 1 = start of song).
@param NumBars    Number of bars in the loop. Pass 0 to disable looping.
```

<a id="sym-659968"></a>

## URuntimeMusicSource::ClearLoopRegion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 82 · prototype

```
UE_API void URuntimeMusicSource::ClearLoopRegion()
```

[Разбор связанной реализации](symbols-0659.md#sym-658203)

Комментарий исходника

```
Clear the loop region, disabling looping.
```

<a id="sym-659969"></a>

## URuntimeMusicSource::Seek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 84 · prototype

```
void URuntimeMusicSource::Seek(const FMusicTimestamp & Timestamp)
```

[Разбор связанной реализации](symbols-0659.md#sym-658205)

<a id="sym-659970"></a>

## URuntimeMusicSource::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 85 · prototype

```
void URuntimeMusicSource::SetTempo(float BPM)
```

[Разбор связанной реализации](symbols-0659.md#sym-658206)

<a id="sym-659971"></a>

## URuntimeMusicSource::SetTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 86 · prototype

```
void URuntimeMusicSource::SetTimeSignature(int32 Numerator,int32 Denominator)
```

[Разбор связанной реализации](symbols-0659.md#sym-658207)

<a id="sym-659972"></a>

## URuntimeMusicSource::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 87 · prototype

```
void URuntimeMusicSource::SetSpeed(float Speed)
```

[Разбор связанной реализации](symbols-0659.md#sym-658208)

<a id="sym-659973"></a>

## URuntimeMusicSource::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 89 · prototype

```
TOptional<FVector> URuntimeMusicSource::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658209)

<a id="sym-659974"></a>

## URuntimeMusicSource::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 91 · prototype

```
void URuntimeMusicSource::Update()
```

[Разбор связанной реализации](symbols-0659.md#sym-658210)

<a id="sym-659975"></a>

## URuntimeMusicSource::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 94 · prototype

```
FString URuntimeMusicSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658211)

<a id="sym-659976"></a>

## URuntimeMusicSource::RecomputeLoopRegionMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 119 · prototype

```
UE_API void URuntimeMusicSource::RecomputeLoopRegionMs()
```

[Разбор связанной реализации](symbols-0659.md#sym-658204)

Комментарий исходника

```
Recompute cached loop start/length in ms from bar values + current song maps.
```

<a id="sym-659977"></a>

## URuntimeMusicSource::GetMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/MusicSource/RuntimeMusicSource.h, строка 122 · prototype

```
UE_API const ISongMapEvaluator * URuntimeMusicSource::GetMaps() const
```

[Разбор связанной реализации](symbols-0659.md#sym-658212)

Комментарий исходника

```
Get the active song map evaluator (MIDI file maps or DefaultMaps).
```

<a id="sym-659978"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 17 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS(AudioLeft)
```

[Одноимённые определения макроса](macros.md#macro-332)

<a id="sym-659979"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 18 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS(AudioRight)
```

[Одноимённые определения макроса](macros.md#macro-332)

<a id="sym-659980"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 20 · prototype

```
MidiClock HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(DelayTimeType)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659981"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 21 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(DelayTime)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659982"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 22 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(Feedback)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659983"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 23 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(DryLevel)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659984"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 24 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(WetLevel)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659985"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 25 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(WetFilterEnabled)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659986"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 26 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(FeedbackFilterEnabled)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659987"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 27 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(FilterType)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659988"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 28 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(FilterCutoff)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659989"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 29 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(FilterQ)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659990"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 30 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(LFOEnabled)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659991"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 31 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(LFOTimeType)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659992"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 32 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_ALIAS(LFOFrequency)
```

[Одноимённые определения макроса](macros.md#macro-332)

<a id="sym-659993"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 33 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(LFODepth)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659994"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 34 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(StereoType)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659995"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 35 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(StereoSpreadLeft)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659996"></a>

## HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 36 · prototype

```
HarmonixMetasound::DelayNode::Inputs::DECLARE_METASOUND_PARAM_EXTERN(StereoSpreadRight)
```

[Одноимённые определения макроса](macros.md#macro-333)

<a id="sym-659997"></a>

## HarmonixMetasound::DelayNode::Outputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 41 · prototype

```
HarmonixMetasound::DelayNode::Outputs::DECLARE_METASOUND_PARAM_ALIAS(AudioLeft)
```

[Одноимённые определения макроса](macros.md#macro-332)

<a id="sym-659998"></a>

## HarmonixMetasound::DelayNode::Outputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DelayNode.h, строка 42 · prototype

```
HarmonixMetasound::DelayNode::Outputs::DECLARE_METASOUND_PARAM_ALIAS(AudioRight)
```

[Одноимённые определения макроса](macros.md#macro-332)

<a id="sym-659999"></a>

## HarmonixMetasound::Nodes::DjFilter::GetClassName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DjFilterNode.h, строка 11 · prototype

```
const Metasound::FNodeClassName & HarmonixMetasound::Nodes::DjFilter::GetClassName()
```

[Разбор связанной реализации](symbols-0659.md#sym-658245)

<a id="sym-660000"></a>

## HarmonixMetasound::Nodes::DjFilter::Inputs::DECLARE_METASOUND_PARAM_ALIAS

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Public/HarmonixMetasound/Nodes/DjFilterNode.h, строка 15 · prototype

```
HarmonixMetasound::Nodes::DjFilter::Inputs::DECLARE_METASOUND_PARAM_ALIAS(AudioMono)
```

[Одноимённые определения макроса](macros.md#macro-332)

