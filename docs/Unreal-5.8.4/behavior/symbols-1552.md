# Записи 1551001–1552000

[По модулям](README.md) · [Предыдущий том](symbols-1551.md) · [Следующий том](symbols-1553.md)

<a id="sym-1551001"></a>

## Audio::FFeedbackDelayNetwork::FFeedbackDelayNetwork

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 35 · function

```
Audio::FFeedbackDelayNetwork::FFeedbackDelayNetwork(int32 InMaxNumInternalBufferSamples,const FFDNDelaySettings & InSettings)
```

AST · строки 35–80

```
36 Инициализирует — : Settings(InSettings)
39 Записывает в NumInternalBufferSamples значение FMath::Min( FMath::Min(Settings.APF0DelayNumSamples, Settings.APF1DelayNumSamples), FMath::Min(Settings.APF2DelayNumSamples, Settings.APF3DelayNumSamples))
43 Записывает в NumInternalBufferSamples значение FMath::Min(NumInternalBufferSamples, InMaxNumInternalBufferSamples)
45 Обновляет NumInternalBufferSamples операцией -= с (NumInternalBufferSamples % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
47 Если (NumInternalBufferSamples <= 0)
49   Записывает в NumInternalBufferSamples значение 1
53 Записывает в DelayLine0 значение MakeUnique<FAlignedBlockBuffer>((2 * Settings.APF0DelayNumSamples) + NumInternalBufferSamples, NumInternalBufferSamples)
54 Записывает в DelayLine1 значение MakeUnique<FAlignedBlockBuffer>((2 * Settings.APF1DelayNumSamples) + NumInternalBufferSamples, NumInternalBufferSamples)
55 Записывает в DelayLine2 значение MakeUnique<FAlignedBlockBuffer>((2 * Settings.APF2DelayNumSamples) + NumInternalBufferSamples, NumInternalBufferSamples)
56 Записывает в DelayLine3 значение MakeUnique<FAlignedBlockBuffer>((2 * Settings.APF3DelayNumSamples) + NumInternalBufferSamples, NumInternalBufferSamples)
59 Вызывает DelayLine0->AddZeros(Settings.APF0DelayNumSamples)
60 Вызывает DelayLine1->AddZeros(Settings.APF1DelayNumSamples)
61 Вызывает DelayLine2->AddZeros(Settings.APF2DelayNumSamples)
62 Вызывает DelayLine3->AddZeros(Settings.APF3DelayNumSamples)
65 Вызывает WorkBuffer0.Reset(NumInternalBufferSamples)
66 Вызывает WorkBuffer1.Reset(NumInternalBufferSamples)
67 Вызывает WorkBuffer2.Reset(NumInternalBufferSamples)
68 Вызывает WorkBuffer3.Reset(NumInternalBufferSamples)
69 Вызывает WorkBuffer0.AddUninitialized(NumInternalBufferSamples)
70 Вызывает WorkBuffer1.AddUninitialized(NumInternalBufferSamples)
71 Вызывает WorkBuffer2.AddUninitialized(NumInternalBufferSamples)
72 Вызывает WorkBuffer3.AddUninitialized(NumInternalBufferSamples)
75 Цикл — for (int32 i = 0; i < 4; i++)
77   Записывает в FMO[i] значение 0.0f
78   Записывает в LPFZ[i] значение 0.0f
```

<a id="sym-1551002"></a>

## Audio::FFeedbackDelayNetwork::~FFeedbackDelayNetwork

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 82 · function

```
Audio::FFeedbackDelayNetwork::~FFeedbackDelayNetwork()
```

AST · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-1551003"></a>

## Audio::FFeedbackDelayNetwork::SetCoefficients

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 85 · function

```
void Audio::FFeedbackDelayNetwork::SetCoefficients(const FFDNCoefficients & InCoefficients)
```

Выполняет присваивание Coefficients из InCoefficients. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в Coefficients значение InCoefficients
```

<a id="sym-1551004"></a>

## Audio::FFeedbackDelayNetwork::ProcessAudio

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 90 · function

```
void Audio::FFeedbackDelayNetwork::ProcessAudio(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples)
```

AST · строки 90–112

```
92 Объявляет — const int32 InNum = InSamples.Num();
93 Объявляет — const float* InSampleData = InSamples.GetData();
96 Вызывает OutSamples.Reset(InNum)
97 Вызывает OutSamples.AddUninitialized(InNum)
100 Объявляет — float* OutSampleData = OutSamples.GetData();
101 Объявляет — int32 LeftToProcess = InNum;
102 Объявляет — int32 BufferPos = 0;
104 Цикл с условием — while (LeftToProcess > 0)
106   Объявляет — int32 NumToProcess = FMath::Min(NumInternalBufferSamples, LeftToProcess);
107   Вызывает ProcessAudioBuffer(&InSampleData[BufferPos], NumToProcess, &OutSampleData[BufferPos])
108   Обновляет LeftToProcess операцией -= с NumToProcess
109   Обновляет BufferPos операцией += с NumToProcess
```

<a id="sym-1551005"></a>

## Audio::FFeedbackDelayNetwork::GetNumInternalBufferSamples

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 114 · function

```
int32 Audio::FFeedbackDelayNetwork::GetNumInternalBufferSamples() const
```

AST · строки 114–117

```
116 Возвращает NumInternalBufferSamples
```

<a id="sym-1551006"></a>

## Audio::FFeedbackDelayNetwork::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 119 · function

```
void Audio::FFeedbackDelayNetwork::ProcessAudioBuffer(const float * InSampleData,const int32 InNum,float * OutSampleData)
```

AST · строки 119–179

```
121 Объявляет — const float* DelayLineData0 = DelayLine0->InspectSamples(InNum);
122 Объявляет — const float* DelayLineData1 = DelayLine1->InspectSamples(InNum);
123 Объявляет — const float* DelayLineData2 = DelayLine2->InspectSamples(InNum);
124 Объявляет — const float* DelayLineData3 = DelayLine3->InspectSamples(InNum);
125 Объявляет — float* WorkBuffer0Data = WorkBuffer0.GetData();
126 Объявляет — float* WorkBuffer1Data = WorkBuffer1.GetData();
127 Объявляет — float* WorkBuffer2Data = WorkBuffer2.GetData();
128 Объявляет — float* WorkBuffer3Data = WorkBuffer3.GetData();
130 Объявляет — float AllPassOut[4] = {0.0f};
131 Объявляет — float DelayInput[4] = {0.0f};
132 Цикл — for (int32 i = 0; i < InNum; i++)
135   Объявляет — float DelayOut[4] = {DelayLineData0[i], DelayLineData1[i], DelayLineData2[i], DelayLineData3[i]};
138   Объявляет — float ScaledInput = Coefficients.InputScale * InSampleData[i];
141   Цикл — for (int32 j = 0; j < 4; j++)
143     Записывает в DelayInput[j] значение (ScaledInput + FMO[j]) + (Coefficients.APFG[j] * DelayOut[j])
147   Записывает в WorkBuffer0Data[i] значение DelayInput[0]
148   Записывает в WorkBuffer1Data[i] значение DelayInput[1]
149   Записывает в WorkBuffer2Data[i] значение DelayInput[2]
150   Записывает в WorkBuffer3Data[i] значение DelayInput[3]
153   Записывает в OutSampleData[i] значение 0.0f
154   Цикл — for (int32 j = 0; j < 4; j++)
156     Записывает в AllPassOut[j] значение (DelayInput[j] * -Coefficients.APFG[j]) + DelayOut[j]
158     Записывает в LPFZ[j] значение (AllPassOut[j] * Coefficients.LPFA[j]) + (LPFZ[j] * Coefficients.LPFB[j])
159     Обновляет OutSampleData[i] операцией += с LPFZ[j]
163   Записывает в FMO[0] значение Coefficients.Feedback * (-LPFZ[1] + LPFZ[2])
164   Записывает в FMO[1] значение Coefficients.Feedback * (LPFZ[0] + LPFZ[3])
165   Записывает в FMO[2] значение Coefficients.Feedback * (LPFZ[0] - LPFZ[3])
166   Записывает в FMO[3] значение Coefficients.Feedback * (-LPFZ[1] - LPFZ[2])
171 Вызывает DelayLine0->RemoveSamples(InNum)
172 Вызывает DelayLine1->RemoveSamples(InNum)
173 Вызывает DelayLine2->RemoveSamples(InNum)
174 Вызывает DelayLine3->RemoveSamples(InNum)
175 Вызывает DelayLine0->AddSamples(WorkBuffer0Data, InNum)
176 Вызывает DelayLine1->AddSamples(WorkBuffer1Data, InNum)
177 Вызывает DelayLine2->AddSamples(WorkBuffer2Data, InNum)
178 Вызывает DelayLine3->AddSamples(WorkBuffer3Data, InNum)
```

<a id="sym-1551007"></a>

## Audio::FFeedbackDelayNetwork::FlushAudio

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 181 · function

```
void Audio::FFeedbackDelayNetwork::FlushAudio()
```

AST · строки 181–200

```
183 Цикл — for (int32 i = 0; i < 4; i++)
185   Записывает в LPFZ[i] значение 0.f
186   Записывает в FMO[i] значение 0.f
189 Вызывает DelayLine0->ClearSamples()
190 Вызывает DelayLine0->AddZeros(Settings.APF0DelayNumSamples)
192 Вызывает DelayLine1->ClearSamples()
193 Вызывает DelayLine1->AddZeros(Settings.APF1DelayNumSamples)
195 Вызывает DelayLine2->ClearSamples()
196 Вызывает DelayLine2->AddZeros(Settings.APF2DelayNumSamples)
198 Вызывает DelayLine3->ClearSamples()
199 Вызывает DelayLine3->AddZeros(Settings.APF3DelayNumSamples)
```

<a id="sym-1551008"></a>

## Audio::FAudioFileWriter::FAudioFileWriter

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 12 · function

```
Audio::FAudioFileWriter::FAudioFileWriter(const FString & InPath,const FSoundQualityInfo & InInfo)
```

AST · строки 12–18

```
13 Инициализирует — : QualityInfo(InInfo) , Encoder(GetNewEncoderForFile(InPath))
16 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
17 Вызывает FileHandle.Reset(PlatformFile.OpenWrite(*InPath))
```

<a id="sym-1551009"></a>

## Audio::FAudioFileWriter::~FAudioFileWriter

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 20 · function

```
Audio::FAudioFileWriter::~FAudioFileWriter()
```

AST · строки 20–26

```
22 Вызывает check(Encoder.IsValid() && FileHandle.IsValid())
24 Объявляет — int32 DataBufferSize = Encoder->Finalize();
25 Вызывает FlushEncoderToFile(DataBufferSize)
```

<a id="sym-1551010"></a>

## Audio::FAudioFileWriter::GetFileInfo

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 28 · function

```
void Audio::FAudioFileWriter::GetFileInfo(FSoundQualityInfo & OutInfo)
```

Выполняет присваивание OutInfo из QualityInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в OutInfo значение QualityInfo
```

<a id="sym-1551011"></a>

## Audio::FAudioFileWriter::PushAudio

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 33 · function

```
bool Audio::FAudioFileWriter::PushAudio(const float * InAudio,int32 NumSamples,bool bEncodeIfPossible)
```

AST · строки 33–47

```
35 Вызывает check(Encoder.IsValid() && FileHandle.IsValid())
36 Объявляет — bool bSuccess = Encoder->PushAudio(InAudio, NumSamples, bEncodeIfPossible);
38 Если (bEncodeIfPossible && bSuccess)
40   Вызывает FlushEncoderToFile()
41   Возвращает true
43 Иначе
45   Возвращает bSuccess
```

<a id="sym-1551012"></a>

## Audio::FAudioFileWriter::EncodeIfPossible

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 49 · function

```
bool Audio::FAudioFileWriter::EncodeIfPossible()
```

AST · строки 49–62

```
51 Вызывает check(Encoder.IsValid() && FileHandle.IsValid())
53 Если (Encoder->EncodeIfPossible())
55   Вызывает FlushEncoderToFile()
56   Возвращает true
58 Иначе
60   Возвращает false
```

<a id="sym-1551013"></a>

## Audio::FAudioFileWriter::GetNewEncoderForFile

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 64 · function

```
Audio::IAudioEncoder * Audio::FAudioFileWriter::GetNewEncoderForFile(const FString & InPath)
```

AST · строки 64–91

```
66 Объявляет — FString Extension = GetExtensionForFile(InPath);
68 Объявляет — static const FString OpusExtension = "opus";
69 Объявляет — static const FString OggExtension = "ogg";
70 Объявляет — static const FString WavExtension = "wav";
73 Если (Extension.Equals(WavExtension))
75   Возвращает new FWavEncoder(QualityInfo, 4096)
77 Ветка препроцессора — #if PLATFORM_SUPPORTS_VORBIS_ENCODE
78   Если (Extension.Equals(OggExtension))
80     Возвращает new FOggVorbisEncoder(QualityInfo, 4096)
83 Ветка препроцессора — #if PLATFORM_SUPPORTS_OPUS_CODEC
84   Если (Extension.Equals(OpusExtension))
86     Возвращает new FOpusEncoder(QualityInfo, 4096)
89 Вызывает UE_LOGF(LogTemp, Error, "Invalid file extension %ls.", *Extension)
90 Возвращает nullptr
```

<a id="sym-1551014"></a>

## Audio::FAudioFileWriter::GetExtensionForFile

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 93 · function

```
FString Audio::FAudioFileWriter::GetExtensionForFile(const FString & InPath)
```

AST · строки 93–104

```
95 Объявляет — int32 Index = INDEX_NONE;
96 Если (InPath.FindLastChar(TCHAR('.'), Index))
98   Возвращает InPath.RightChop(Index + 1)
100 Иначе
102   Возвращает FString()
```

<a id="sym-1551015"></a>

## Audio::FAudioFileWriter::FlushEncoderToFile

Source/Runtime/SignalProcessing/Private/FileEncoder.cpp, строка 106 · function

```
void Audio::FAudioFileWriter::FlushEncoderToFile(int32 DataBufferSize)
```

AST · строки 106–126

```
108 Вызывает check(Encoder.IsValid() && FileHandle.IsValid())
110 Если (DataBufferSize == 0)
112   Завершает вызов без значения
115 Объявляет — int32 BytesToWrite = -1;
116 Тело цикла — do
118   Вызывает DataBuffer.Reset()
119   Вызывает DataBuffer.AddUninitialized(DataBufferSize)
121   Записывает в BytesToWrite значение Encoder->PopData(DataBuffer.GetData(), DataBuffer.Num())
122   Объявляет — bool WriteResult = FileHandle->Write(DataBuffer.GetData(), BytesToWrite);
123   Вызывает check(WriteResult)
116 Условие продолжения — (BytesToWrite == DataBufferSize)
```

<a id="sym-1551016"></a>

## Audio::FBiquadFilter::FBiquadCoeff::FBiquadCoeff

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 17 · function

```
Audio::FBiquadFilter::FBiquadCoeff::FBiquadCoeff()
```

AST · строки 17–25

```
18 Инициализирует — : A0(1.0f) , A1(0.0f) , A2(0.0f) , B1(0.0f) , B2(0.0f)
24 Вызывает Reset()
```

<a id="sym-1551017"></a>

## Audio::FBiquadFilter::FBiquadCoeff::Reset

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 28 · function

```
void Audio::FBiquadFilter::FBiquadCoeff::Reset()
```

AST · строки 28–34

```
30 Записывает в X_Z1 значение 0.0f
31 Записывает в X_Z2 значение 0.0f
32 Записывает в Y_Z1 значение 0.0f
33 Записывает в Y_Z2 значение 0.0f
```

<a id="sym-1551018"></a>

## Audio::FBiquadFilter::FBiquadCoeff::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 36 · function

```
float Audio::FBiquadFilter::FBiquadCoeff::ProcessAudio(const float InSample)
```

AST · строки 36–49

```
39 Объявляет — const float Output = A0 * InSample + A1 * X_Z1 + A2 * X_Z2 - B1 * Y_Z1 - B2 * Y_Z2;
42 Записывает в Y_Z2 значение Y_Z1
43 Записывает в Y_Z1 значение Output
45 Записывает в X_Z2 значение X_Z1
46 Записывает в X_Z1 значение InSample
48 Возвращает Output
```

<a id="sym-1551019"></a>

## Audio::FBiquadFilter::ClampCutoffFrequency

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 64 · function

```
float Audio::FBiquadFilter::ClampCutoffFrequency(float InCutoffFrequency)
```

AST · строки 64–67

```
66 Возвращает FMath::Clamp(InCutoffFrequency, 5.0f, 0.9f * (SampleRate / 2.0f))
```

<a id="sym-1551020"></a>

## Audio::FBiquadFilter::FBiquadFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 69 · function

```
Audio::FBiquadFilter::FBiquadFilter()
```

AST · строки 69–79

```
70 Инициализирует — : FilterType(EBiquadFilter::Lowpass) , Biquad(nullptr) , SampleRate(0.0f) , NumChannels(0) , Frequency(0.0f) , Bandwidth(0.0f) , GainDB(0.0f) , bEnabled(true)
78 Пустое тело функции.
```

<a id="sym-1551021"></a>

## Audio::FBiquadFilter::~FBiquadFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 81 · function

```
Audio::FBiquadFilter::~FBiquadFilter()
```

AST · строки 81–87

```
83 Если (Biquad)
85   Операция — delete[] Biquad
```

<a id="sym-1551022"></a>

## Audio::FBiquadFilter::Init

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 89 · function

```
void Audio::FBiquadFilter::Init(const float InSampleRate,const int32 InNumChannels,const EBiquadFilter::Type InFilterType,const float InCutoffFrequency,const float InBandwidth,const float InGainDB)
```

AST · строки 89–106

```
91 Записывает в SampleRate значение InSampleRate
92 Записывает в NumChannels значение InNumChannels
93 Записывает в FilterType значение InFilterType
94 Записывает в Frequency значение ClampCutoffFrequency(InCutoffFrequency)
95 Записывает в Bandwidth значение InBandwidth
96 Записывает в GainDB значение InGainDB
98 Если (Biquad)
100   Операция — delete[] Biquad
103 Записывает в Biquad значение new FBiquadCoeff[NumChannels]
104 Вызывает Reset()
105 Вызывает CalculateBiquadCoefficients()
```

<a id="sym-1551023"></a>

## Audio::FBiquadFilter::GetNumChannels

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 108 · function

```
int32 Audio::FBiquadFilter::GetNumChannels() const
```

AST · строки 108–111

```
110 Возвращает NumChannels
```

<a id="sym-1551024"></a>

## Audio::FBiquadFilter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 113 · function

```
void Audio::FBiquadFilter::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 113–119

```
115 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
117   Записывает в OutFrame[Channel] значение Biquad[Channel].ProcessAudio(InFrame[Channel])
```

<a id="sym-1551025"></a>

## Audio::FBiquadFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 121 · function

```
void Audio::FBiquadFilter::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

AST · строки 121–167

```
123 Если (bEnabled)
125   Если (NumChannels == 1)
128     Объявляет — float A0 = Biquad->A0;
129     Объявляет — float A1 = Biquad->A1;
130     Объявляет — float A2 = Biquad->A2;
131     Объявляет — float B1 = Biquad->B1;
132     Объявляет — float B2 = Biquad->B2;
133     Объявляет — float X_Z1 = Biquad->X_Z1;
134     Объявляет — float X_Z2 = Biquad->X_Z2;
135     Объявляет — float Y_Z1 = Biquad->Y_Z1;
136     Объявляет — float Y_Z2 = Biquad->Y_Z2;
138     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
140       Объявляет — const float InSample = InBuffer[SampleIndex];
142       Объявляет — const float Output = A0 * InSample + A1 * X_Z1 + A2 * X_Z2 - B1 * Y_Z1 - B2 * Y_Z2;
145       Записывает в Y_Z2 значение Y_Z1
146       Записывает в Y_Z1 значение Output
148       Записывает в X_Z2 значение X_Z1
149       Записывает в X_Z1 значение InSample
151       Записывает в OutBuffer[SampleIndex] значение Output
154     Записывает в Biquad->X_Z1 значение X_Z1
155     Записывает в Biquad->X_Z2 значение X_Z2
156     Записывает в Biquad->Y_Z1 значение Y_Z1
157     Записывает в Biquad->Y_Z2 значение Y_Z2
159   Иначе
161     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
163       Вызывает ProcessAudioFrame(&InBuffer[SampleIndex], &OutBuffer[SampleIndex])
```

<a id="sym-1551026"></a>

## Audio::FBiquadFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 169 · function

```
void Audio::FBiquadFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

AST · строки 169–183

```
171 Если (bEnabled)
173   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
175     Объявляет — const float* Source = InBuffers[Channel];
176     Объявляет — float* Destination = OutBuffers[Channel];
177     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
179       Записывает в Destination[SampleIndex] значение Biquad[Channel].ProcessAudio(Source[SampleIndex])
```

<a id="sym-1551027"></a>

## Audio::FBiquadFilter::Reset

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 185 · function

```
void Audio::FBiquadFilter::Reset()
```

AST · строки 185–191

```
187 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
189   Вызывает Biquad[Channel].Reset()
```

<a id="sym-1551028"></a>

## Audio::FBiquadFilter::SetParams

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 193 · function

```
void Audio::FBiquadFilter::SetParams(const EBiquadFilter::Type InFilterType,const float InCutoffFrequency,const float InBandwidth,const float InGainDB)
```

AST · строки 193–208

```
195 Объявляет — const float InCutoffFrequencyClamped = ClampCutoffFrequency(InCutoffFrequency);
197 Если (FilterType != InFilterType || !FMath::IsNearlyEqual(Frequency, InCutoffFrequencyClamped) || !FMath::IsNearlyEqual(Bandwidth, InBandwidth) || !FMath::IsNearlyEqual(GainDB, InGainDB))
202   Записывает в FilterType значение InFilterType
203   Записывает в Frequency значение InCutoffFrequencyClamped
204   Записывает в Bandwidth значение InBandwidth
205   Записывает в GainDB значение InGainDB
206   Вызывает CalculateBiquadCoefficients()
```

<a id="sym-1551029"></a>

## Audio::FBiquadFilter::SetType

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 210 · function

```
void Audio::FBiquadFilter::SetType(const EBiquadFilter::Type InFilterType)
```

AST · строки 210–217

```
212 Если (FilterType != InFilterType)
214   Записывает в FilterType значение InFilterType
215   Вызывает CalculateBiquadCoefficients()
```

<a id="sym-1551030"></a>

## Audio::FBiquadFilter::SetFrequency

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 219 · function

```
void Audio::FBiquadFilter::SetFrequency(const float InCutoffFrequency)
```

AST · строки 219–227

```
221 Объявляет — const float InCutoffFrequencyClamped = ClampCutoffFrequency(InCutoffFrequency);
222 Если (Frequency != InCutoffFrequencyClamped)
224   Записывает в Frequency значение InCutoffFrequencyClamped
225   Вызывает CalculateBiquadCoefficients()
```

<a id="sym-1551031"></a>

## Audio::FBiquadFilter::SetBandwidth

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 229 · function

```
void Audio::FBiquadFilter::SetBandwidth(const float InBandwidth)
```

AST · строки 229–236

```
231 Если (Bandwidth != InBandwidth)
233   Записывает в Bandwidth значение InBandwidth
234   Вызывает CalculateBiquadCoefficients()
```

<a id="sym-1551032"></a>

## Audio::FBiquadFilter::SetGainDB

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 238 · function

```
void Audio::FBiquadFilter::SetGainDB(const float InGainDB)
```

AST · строки 238–250

```
240 Если (GainDB != InGainDB)
242   Записывает в GainDB значение InGainDB
243   Если (FilterType == EBiquadFilter::ParametricEQ || FilterType == EBiquadFilter::HighShelf || FilterType == EBiquadFilter::LowShelf)
247     Вызывает CalculateBiquadCoefficients()
```

<a id="sym-1551033"></a>

## Audio::FBiquadFilter::SetEnabled

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 252 · function

```
void Audio::FBiquadFilter::SetEnabled(const bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–255

```
254 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1551034"></a>

## Audio::FBiquadFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 257 · function

```
void Audio::FBiquadFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

AST · строки 257–279

```
259 Объявляет — constexpr int32 ChannelIndex = 0;
260 Вызывает check(ChannelIndex < NumChannels)
261 Объявляет — const FBiquadCoeff& Coefficients = Biquad[ChannelIndex];
263 Объявляет — const int32 NumFloats = InOutComplexValues.Num();
264 Вызывает check(NumFloats % 2 == 0)
265 Цикл — for (int32 Index = 0; Index < NumFloats; Index += 2)
267   Объявляет — const float ZReal = InOutComplexValues[Index + 0];
268   Объявляет — const float ZImag = InOutComplexValues[Index + 1];
269   Объявляет — const std::complex<float> Z(ZReal, ZImag);
272   Объявляет — const std::complex<float> Numerator = (Coefficients.A0 * Z + Coefficients.A1) * Z + Coefficients.A2;
273   Объявляет — const std::complex<float> Denominator = (Z + Coefficients.B1) * Z + Coefficients.B2;
274   Объявляет — const std::complex<float> H = Numerator / Denominator;
276   Записывает в InOutComplexValues[Index + 0] значение H.real()
277   Записывает в InOutComplexValues[Index + 1] значение H.imag()
```

<a id="sym-1551035"></a>

## Audio::FBiquadFilter::CalculateBiquadCoefficients

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 281 · function

```
void Audio::FBiquadFilter::CalculateBiquadCoefficients()
```

AST · строки 281–462

```
283 Объявляет — static const float NaturalLog2 = 0.69314718055994530942f;
285 Объявляет — const float Omega = 2.0f * PI * Frequency / SampleRate;
286 Объявляет — const float Sn = FMath::Sin(Omega);
287 Объявляет — const float Cs = FMath::Cos(Omega);
289 Объявляет — const float Alpha = Sn * FMath::Sinh(0.5f * NaturalLog2 * Bandwidth * Omega / Sn);
291 Объявляет — float a0;
292 Объявляет — float a1;
293 Объявляет — float a2;
294 Объявляет — float b0;
295 Объявляет — float b1;
296 Объявляет — float b2;
298 Выбор ветви — switch (FilterType)
300   Ветка default
301   Ветка EBiquadFilter::Lowpass
303     Записывает в a0 значение (1.0f - Cs) / 2.0f
304     Записывает в a1 значение (1.0f - Cs)
305     Записывает в a2 значение (1.0f - Cs) / 2.0f
306     Записывает в b0 значение 1.0f + Alpha
307     Записывает в b1 значение -2.0f * Cs
308     Записывает в b2 значение 1.0f - Alpha
310     Выходит из ближайшего цикла или switch — break;
312   Ветка EBiquadFilter::Highpass
314     Записывает в a0 значение (1.0f + Cs) / 2.0f
315     Записывает в a1 значение -(1.0f + Cs)
316     Записывает в a2 значение (1.0f + Cs) / 2.0f
317     Записывает в b0 значение 1.0f + Alpha
318     Записывает в b1 значение -2.0f * Cs
319     Записывает в b2 значение 1.0f - Alpha
321     Выходит из ближайшего цикла или switch — break;
323   Ветка EBiquadFilter::Bandpass
325     Записывает в a0 значение Alpha
326     Записывает в a1 значение 0.0f
327     Записывает в a2 значение -Alpha
328     Записывает в b0 значение 1.0f + Alpha
329     Записывает в b1 значение -2.0f * Cs
330     Записывает в b2 значение 1.0f - Alpha
332     Выходит из ближайшего цикла или switch — break;
334   Ветка EBiquadFilter::Notch
336     Записывает в a0 значение 1.0f
337     Записывает в a1 значение -2.0f * Cs
338     Записывает в a2 значение 1.0f
339     Записывает в b0 значение 1.0f + Alpha
340     Записывает в b1 значение -2.0f * Cs
341     Записывает в b2 значение 1.0f - Alpha
343     Выходит из ближайшего цикла или switch — break;
345   Ветка EBiquadFilter::ParametricEQ
347     Объявляет — const float Amp = FMath::Pow(10.0f, GainDB / 40.0f);
349     Записывает в a0 значение 1.0f + (Alpha * Amp)
350     Записывает в a1 значение -2.0f * Cs
351     Записывает в a2 значение 1.0f - (Alpha * Amp)
352     Записывает в b0 значение 1.0f + (Alpha / Amp)
353     Записывает в b1 значение -2.0f * Cs
354     Записывает в b2 значение 1.0f - (Alpha / Amp)
356     Выходит из ближайшего цикла или switch — break;
358   Ветка EBiquadFilter::HighShelf
360     Объявляет — const float Amp = FMath::Pow(10.0f, GainDB / 40.0f);
361     Объявляет — const float BetaSn = Sn * FMath::Sqrt(2.0f * Amp);
363     Записывает в a0 значение Amp * ((Amp + 1) + (Amp - 1) * Cs + BetaSn)
364     Записывает в a1 значение -2 * Amp * ((Amp - 1) + (Amp + 1) * Cs)
365     Записывает в a2 значение Amp * ((Amp + 1) + (Amp - 1) * Cs - BetaSn)
366     Записывает в b0 значение (Amp + 1) - (Amp - 1) * Cs + BetaSn
367     Записывает в b1 значение 2 * ((Amp - 1) - (Amp + 1) * Cs)
368     Записывает в b2 значение (Amp + 1) - (Amp - 1) * Cs - BetaSn
370     Выходит из ближайшего цикла или switch — break;
372   Ветка EBiquadFilter::LowShelf
374     Объявляет — const float Amp = FMath::Pow(10.0f, GainDB / 40.0f);
375     Объявляет — const float BetaSn = Sn * FMath::Sqrt(2.0f * Amp);
377     Записывает в a0 значение Amp * ((Amp + 1) - (Amp - 1) * Cs + BetaSn)
378     Записывает в a1 значение 2 * Amp * ((Amp - 1) - (Amp + 1) * Cs)
379     Записывает в a2 значение Amp * ((Amp + 1) - (Amp - 1) * Cs - BetaSn)
380     Записывает в b0 значение (Amp + 1) + (Amp - 1) * Cs + BetaSn
381     Записывает в b1 значение -2 * ((Amp - 1) + (Amp + 1) * Cs)
382     Записывает в b2 значение (Amp + 1) + (Amp - 1) * Cs - BetaSn
384     Выходит из ближайшего цикла или switch — break;
386   Ветка EBiquadFilter::AllPass
388     Записывает в a0 значение 1.0f - Alpha
389     Записывает в a1 значение -2.0f * Cs
390     Записывает в a2 значение 1.0f + Alpha
391     Записывает в b0 значение 1.0f + Alpha
392     Записывает в b1 значение -2.0f * Cs
393     Записывает в b2 значение 1.0f - Alpha
395     Выходит из ближайшего цикла или switch — break;
397   Ветка EBiquadFilter::ButterworthLowPass
399     Объявляет — float Lambda = 1.f / FMath::Tan(PI * Frequency / SampleRate);
400     Объявляет — float OneOverQ = 2.f * Alpha / Sn;
401     Объявляет — float LambdaScaled = UE_SQRT_2 * Lambda * OneOverQ;
402     Объявляет — float LambdaSq = Lambda * Lambda;
404     Записывает в a0 значение 1.f / (1.f + LambdaScaled + LambdaSq)
405     Записывает в a1 значение 2.f * a0
406     Записывает в a2 значение a0
408     Записывает в b0 значение 1.f
409     Записывает в b1 значение a1 * (1.f - LambdaSq)
410     Записывает в b2 значение a0 * (1.f - LambdaScaled + LambdaSq)
412     Выходит из ближайшего цикла или switch — break;
414   Ветка EBiquadFilter::ButterworthHighPass
416     Объявляет — float Lambda = FMath::Tan(PI * Frequency / SampleRate);
417     Объявляет — float OneOverQ = 2.f * Alpha / Sn;
418     Объявляет — float LambdaScaled = UE_SQRT_2 * Lambda * OneOverQ;
419     Объявляет — float LambdaSq = Lambda * Lambda;
421     Записывает в a0 значение 1.f / (1.f + LambdaScaled + LambdaSq)
422     Записывает в a1 значение -2.f * a0
423     Записывает в a2 значение a0
425     Записывает в b0 значение 1.f
426     Записывает в b1 значение -a1 * (LambdaSq - 1.f)
427     Записывает в b2 значение a0 * (1.f - LambdaScaled + LambdaSq)
429     Выходит из ближайшего цикла или switch — break;
435 Если (FMath::IsFinite(b0))
437   Обновляет a0 операцией /= с b0
438   Обновляет a1 операцией /= с b0
439   Обновляет a2 операцией /= с b0
440   Обновляет b1 операцией /= с b0
441   Обновляет b2 операцией /= с b0
443 Иначе
446   Записывает в a0 значение 0.f
447   Записывает в a1 значение 0.f
448   Записывает в a2 значение 0.f
449   Записывает в b0 значение 1.f
450   Записывает в b1 значение 0.f
451   Записывает в b2 значение 0.f
454 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
456   Записывает в Biquad[Channel].A0 значение a0
457   Записывает в Biquad[Channel].A1 значение a1
458   Записывает в Biquad[Channel].A2 значение a2
459   Записывает в Biquad[Channel].B1 значение b1
460   Записывает в Biquad[Channel].B2 значение b2
```

<a id="sym-1551036"></a>

## Audio::IFilter::IFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 467 · function

```
Audio::IFilter::IFilter()
```

AST · строки 467–483

```
468 Инициализирует — : VoiceId(0) , SampleRate(44100.0f) , NumChannels(1) , Frequency(MaxFilterFreq) , BaseFrequency(MaxFilterFreq) , ModFrequency(0.0f) , ExternalModFrequency(0.0f) , Q(1.5f) , ModQ(0.0f) , BaseQ(1.5f) , ExternalModQ(0.0f) , FilterType(EFilter::LowPass) , ModMatrix(nullptr) , bChanged(false)
482 Пустое тело функции.
```

<a id="sym-1551037"></a>

## Audio::IFilter::IFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 485 · prototype

```
Audio::IFilter::IFilter(const IFilter &)
```

Явное объявление · строки 485–485

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1551038"></a>

## Audio::IFilter::~IFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 487 · prototype

```
Audio::IFilter::~IFilter()
```

Явное объявление · строки 487–487

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1551039"></a>

## Audio::IFilter::Init

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 489 · function

```
void Audio::IFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId,FModulationMatrix * InModMatrix)
```

AST · строки 489–506

```
491 Записывает в VoiceId значение InVoiceId
492 Записывает в SampleRate значение InSampleRate
493 Записывает в NumChannels значение FMath::Min(MaxFilterChannels, InNumChannels)
495 Записывает в ModMatrix значение InModMatrix
496 Если (ModMatrix)
498   Записывает в ModCutoffFrequencyDest значение ModMatrix->CreatePatchDestination(VoiceId, 1, 100.0f)
499   Записывает в ModQDest значение ModMatrix->CreatePatchDestination(VoiceId, 1, 10.0f)
501   Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
502     Записывает в ModCutoffFrequencyDest.Name значение TEXT("ModCutoffFrequencyDest")
503     Записывает в ModQDest.Name значение TEXT("ModQDest")
```

<a id="sym-1551040"></a>

## Audio::IFilter::Reset

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 508 · function

```
void Audio::IFilter::Reset()
```

AST · строки 508–515

```
510 Записывает в ModQ значение 0.0f
511 Записывает в ExternalModQ значение 0.0f
512 Записывает в ExternalModFrequency значение 0.0f
513 Записывает в ModFrequency значение 0.0f
514 Записывает в bChanged значение true
```

<a id="sym-1551041"></a>

## Audio::IFilter::SetFrequency

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 517 · function

```
void Audio::IFilter::SetFrequency(const float InCutoffFrequency)
```

AST · строки 517–524

```
519 Если (BaseFrequency != InCutoffFrequency)
521   Записывает в BaseFrequency значение FMath::Clamp(InCutoffFrequency, 20.f, 0.9f * (SampleRate / 2.f))
522   Записывает в bChanged значение true
```

<a id="sym-1551042"></a>

## Audio::IFilter::SetFrequencyMod

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 526 · function

```
void Audio::IFilter::SetFrequencyMod(const float InModFrequency)
```

AST · строки 526–533

```
528 Если (ExternalModFrequency != InModFrequency)
530   Записывает в ExternalModFrequency значение InModFrequency
531   Записывает в bChanged значение true
```

<a id="sym-1551043"></a>

## Audio::IFilter::SetQ

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 535 · function

```
void Audio::IFilter::SetQ(const float InQ)
```

AST · строки 535–542

```
537 Если (BaseQ != InQ)
539   Записывает в BaseQ значение InQ
540   Записывает в bChanged значение true
```

<a id="sym-1551044"></a>

## Audio::IFilter::SetQMod

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 544 · function

```
void Audio::IFilter::SetQMod(const float InModQ)
```

AST · строки 544–551

```
546 Если (ExternalModQ != InModQ)
548   Записывает в ExternalModQ значение InModQ
549   Записывает в bChanged значение true
```

<a id="sym-1551045"></a>

## Audio::IFilter::SetFilterType

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 553 · function

```
void Audio::IFilter::SetFilterType(const EFilter::Type InFilterType)
```

Выполняет присваивание FilterType из InFilterType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 553–556

```
555 Записывает в FilterType значение InFilterType
```

<a id="sym-1551046"></a>

## Audio::IFilter::Update

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 558 · function

```
void Audio::IFilter::Update()
```

AST · строки 558–573

```
560 Если (ModMatrix)
562   Обновляет bChanged операцией |= с ModMatrix->GetDestinationValue(VoiceId, ModCutoffFrequencyDest, ModFrequency)
563   Обновляет bChanged операцией |= с ModMatrix->GetDestinationValue(VoiceId, ModQDest, ModQ)
566 Если (bChanged)
568   Записывает в bChanged значение false
570   Записывает в Frequency значение FMath::Clamp(BaseFrequency * GetFrequencyMultiplier(ModFrequency + ExternalModFrequency), 80.0f, 0.9f * (SampleRate / 2.f))
571   Записывает в Q значение BaseQ + ModQ + ExternalModQ
```

<a id="sym-1551047"></a>

## Audio::FOnePoleFilter::FOnePoleFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 577 · function

```
Audio::FOnePoleFilter::FOnePoleFilter()
```

AST · строки 577–582

```
578 Инициализирует — : A0(0.0f) , Z1(nullptr)
580 Пустое тело функции.
```

<a id="sym-1551048"></a>

## Audio::FOnePoleFilter::~FOnePoleFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 584 · function

```
Audio::FOnePoleFilter::~FOnePoleFilter()
```

AST · строки 584–590

```
586 Если (Z1)
588   Операция — delete[] Z1
```

<a id="sym-1551049"></a>

## Audio::FOnePoleFilter::Init

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 592 · function

```
void Audio::FOnePoleFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId,FModulationMatrix * InModMatrix)
```

AST · строки 592–602

```
594 Вызывает IFilter::Init(InSampleRate, InNumChannels, InVoiceId, InModMatrix)
596 Если (Z1)
598   Операция — delete[] Z1
600 Записывает в Z1 значение new float[NumChannels]
601 Вызывает Reset()
```

<a id="sym-1551050"></a>

## Audio::FOnePoleFilter::Reset

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 604 · function

```
void Audio::FOnePoleFilter::Reset()
```

AST · строки 604–609

```
606 Вызывает IFilter::Reset()
608 Вызывает FMemory::Memzero(Z1, sizeof(float)*NumChannels)
```

<a id="sym-1551051"></a>

## Audio::FOnePoleFilter::Update

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 611 · function

```
void Audio::FOnePoleFilter::Update()
```

AST · строки 611–618

```
614 Вызывает IFilter::Update()
616 Объявляет — const float G = GetGCoefficient();
617 Записывает в A0 значение G / (1.0f + G)
```

<a id="sym-1551052"></a>

## Audio::FOnePoleFilter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 620 · function

```
void Audio::FOnePoleFilter::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 620–644

```
622 Если (FilterType == EFilter::HighPass)
624   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
626     Объявляет — const float Vn = (InFrame[Channel] - Z1[Channel]) * A0;
627     Объявляет — const float LPF = Vn + Z1[Channel];
628     Записывает в Z1[Channel] значение Vn + LPF
630     Записывает в OutFrame[Channel] значение InFrame[Channel] - LPF
633 Иначе
635   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
637     Объявляет — const float Vn = (InFrame[Channel] - Z1[Channel]) * A0;
638     Объявляет — const float LPF = Vn + Z1[Channel];
639     Записывает в Z1[Channel] значение Vn + LPF
641     Записывает в OutFrame[Channel] значение LPF
```

<a id="sym-1551053"></a>

## Audio::FOnePoleFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 646 · function

```
void Audio::FOnePoleFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

AST · строки 646–677

```
648 Если (FilterType == EFilter::HighPass)
650   Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
652     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
654       Объявляет — const float InputSample = InSamples[SampleIndex + Channel];
655       Объявляет — const float Vn = (InputSample - Z1[Channel]) * A0;
656       Объявляет — const float LPF = Vn + Z1[Channel];
657       Записывает в Z1[Channel] значение Vn + LPF
659       Записывает в OutSamples[SampleIndex + Channel] значение InputSample - LPF
663 Иначе
665   Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
667     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
669       Объявляет — const float Vn = (InSamples[SampleIndex + Channel] - Z1[Channel]) * A0;
670       Объявляет — const float LPF = Vn + Z1[Channel];
671       Записывает в Z1[Channel] значение Vn + LPF
673       Записывает в OutSamples[SampleIndex + Channel] значение LPF
```

<a id="sym-1551054"></a>

## Audio::FOnePoleFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 679 · function

```
void Audio::FOnePoleFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

AST · строки 679–714

```
681 Если (FilterType == EFilter::HighPass)
683   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
685     Объявляет — const float* Source = InBuffers[Channel];
686     Объявляет — float* Destination = OutBuffers[Channel];
687     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
689       Объявляет — const float InputSample = Source[SampleIndex];
690       Объявляет — const float Vn = (InputSample - Z1[Channel]) * A0;
691       Объявляет — const float LPF = Vn + Z1[Channel];
692       Записывает в Z1[Channel] значение Vn + LPF
694       Записывает в Destination[SampleIndex] значение InputSample - LPF
698 Иначе
700   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
702     Объявляет — const float* Source = InBuffers[Channel];
703     Объявляет — float* Destination = OutBuffers[Channel];
704     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
706       Объявляет — const float Vn = (Source[SampleIndex] - Z1[Channel]) * A0;
707       Объявляет — const float LPF = Vn + Z1[Channel];
708       Записывает в Z1[Channel] значение Vn + LPF
710       Записывает в Destination[SampleIndex] значение LPF
```

<a id="sym-1551055"></a>

## Audio::FOnePoleFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 716 · function

```
void Audio::FOnePoleFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

AST · строки 716–753

```
719 Объявляет — const float A1 = A0;
720 Объявляет — const float B1 = 2.0f * A0 - 1.0f;
722 Объявляет — const int32 NumFloats = InOutComplexValues.Num();
723 Вызывает check(NumFloats % 2 == 0)
724 Если (FilterType == EFilter::HighPass)
726   Цикл — for (int32 Index = 0; Index < NumFloats; Index += 2)
728     Объявляет — const float ZReal = InOutComplexValues[Index + 0];
729     Объявляет — const float ZImag = InOutComplexValues[Index + 1];
730     Объявляет — const std::complex<float> Z(ZReal, ZImag);
732     Объявляет — const std::complex<float> LPF = (A0 * Z + A1) / (B1 + Z);
733     Объявляет — const std::complex<float> HPF = 1.0f - LPF;
735     Записывает в InOutComplexValues[Index + 0] значение HPF.real()
736     Записывает в InOutComplexValues[Index + 1] значение HPF.imag()
739 Иначе
741   Цикл — for (int32 Index = 0; Index < NumFloats; Index += 2)
743     Объявляет — const float ZReal = InOutComplexValues[Index + 0];
744     Объявляет — const float ZImag = InOutComplexValues[Index + 1];
745     Объявляет — const std::complex<float> Z(ZReal, ZImag);
747     Объявляет — const std::complex<float> LPF = (A0 * Z + A1) / (B1 + Z);
749     Записывает в InOutComplexValues[Index + 0] значение LPF.real()
750     Записывает в InOutComplexValues[Index + 1] значение LPF.imag()
```

<a id="sym-1551056"></a>

## Audio::FStateVariableFilter::FStateVariableFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 755 · function

```
Audio::FStateVariableFilter::FStateVariableFilter()
```

AST · строки 755–761

```
756 Инициализирует — : InputScale(1.0f) , A0(1.0f) , Feedback(1.0f) , BandStopParam(0.5f)
760 Пустое тело функции.
```

<a id="sym-1551057"></a>

## Audio::FStateVariableFilter::~FStateVariableFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 763 · function

```
Audio::FStateVariableFilter::~FStateVariableFilter()
```

AST · строки 763–765

```
764 Пустое тело функции.
```

<a id="sym-1551058"></a>

## Audio::FStateVariableFilter::Init

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 767 · function

```
void Audio::FStateVariableFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId,FModulationMatrix * InModMatrix)
```

AST · строки 767–774

```
769 Вызывает IFilter::Init(InSampleRate, InNumChannels, InVoiceId, InModMatrix)
771 Вызывает FilterState.Reset()
772 Вызывает FilterState.AddDefaulted(NumChannels)
773 Вызывает Reset()
```

<a id="sym-1551059"></a>

## Audio::FStateVariableFilter::SetBandStopControl

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 776 · function

```
void Audio::FStateVariableFilter::SetBandStopControl(const float InBandStop)
```

AST · строки 776–779

```
778 Записывает в BandStopParam значение FMath::Clamp(InBandStop, 0.0f, 1.0f)
```

<a id="sym-1551060"></a>

## Audio::FStateVariableFilter::Reset

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 781 · function

```
void Audio::FStateVariableFilter::Reset()
```

AST · строки 781–786

```
783 Вызывает IFilter::Reset()
785 Вызывает FMemory::Memzero(FilterState.GetData(), sizeof(FFilterState) * NumChannels)
```

<a id="sym-1551061"></a>

## Audio::FStateVariableFilter::Update

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 788 · function

```
void Audio::FStateVariableFilter::Update()
```

AST · строки 788–801

```
790 Вызывает IFilter::Update()
792 Объявляет — float FinalQ = FMath::Clamp(Q, 1.0f, 10.0f);
793 Записывает в FinalQ значение FMath::Lerp(0.5f, 25.0f, (FinalQ - 1.0f) / 9.0f)
795 Объявляет — const float G = GetGCoefficient();
796 Объявляет — const float Dampening = 0.5f / FinalQ;
798 Записывает в InputScale значение 1.0f / (1.0f + 2.0f*Dampening*G + G*G)
799 Записывает в A0 значение G
800 Записывает в Feedback значение 2.0f * Dampening + G
```

<a id="sym-1551062"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 803 · function

```
void Audio::FStateVariableFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

AST · строки 803–840

```
805 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
807   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
809     Объявляет — const float HPF = InputScale * (InSamples[SampleIndex + Channel] - Feedback * FilterState[Channel].Z1_1 - FilterState[Channel].Z1_2);
810     Объявляет — float BPF = Audio::FastTanh(A0 * HPF + FilterState[Channel].Z1_1);
812     Объявляет — const float LPF = A0 * BPF + FilterState[Channel].Z1_2;
813     Объявляет — const float Dampening = 0.5f / Q;
814     Объявляет — const float BSF = BandStopParam * HPF + (1.0f - BandStopParam) * LPF;
816     Записывает в FilterState[Channel].Z1_1 значение A0 * HPF + BPF
817     Записывает в FilterState[Channel].Z1_2 значение A0 * BPF + LPF
819     Выбор ветви — switch (FilterType)
821       Ветка default
822       Ветка EFilter::LowPass
823         Записывает в OutSamples[SampleIndex + Channel] значение LPF
824         Выходит из ближайшего цикла или switch — break;
826       Ветка EFilter::HighPass
827         Записывает в OutSamples[SampleIndex + Channel] значение HPF
828         Выходит из ближайшего цикла или switch — break;
830       Ветка EFilter::BandPass
831         Записывает в OutSamples[SampleIndex + Channel] значение BPF
832         Выходит из ближайшего цикла или switch — break;
834       Ветка EFilter::BandStop
835         Записывает в OutSamples[SampleIndex + Channel] значение BSF
836         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551063"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 842 · function

```
void Audio::FStateVariableFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

AST · строки 842–877

```
844 Объявляет — float FilterResults[4];
845 Операция — enum ResultSourceType { kLPF = 0, kHPF = 1, kBPF = 2, kBSF = 3 }
846 Объявляет — int32 OutputSource = 0;
847 Выбор ветви — switch (FilterType)
849   Ветка default
850   Ветка EFilter::LowPass
850     Записывает в OutputSource значение ResultSourceType::kLPF
850     Выходит из ближайшего цикла или switch — break;
851   Ветка EFilter::HighPass
851     Записывает в OutputSource значение ResultSourceType::kHPF
851     Выходит из ближайшего цикла или switch — break;
852   Ветка EFilter::BandPass
852     Записывает в OutputSource значение ResultSourceType::kBPF
852     Выходит из ближайшего цикла или switch — break;
853   Ветка EFilter::BandStop
853     Записывает в OutputSource значение ResultSourceType::kBSF
853     Выходит из ближайшего цикла или switch — break;
856 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
858   Объявляет — const float* Source = InBuffers[Channel];
859   Объявляет — float* Destination = OutBuffers[Channel];
860   Объявляет — FFilterState& ChannelFilterState = FilterState[Channel];
861   Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
863     Записывает в FilterResults[ResultSourceType::kHPF] значение InputScale * (Source[SampleIndex] - Feedback * ChannelFilterState.Z1_1 - ChannelFilterState.Z1_2)
864     Записывает в FilterResults[ResultSourceType::kBPF] значение Audio::FastTanh(A0 * FilterResults[ResultSourceType::kHPF] + ChannelFilterState.Z1_1)
866     Записывает в FilterResults[kLPF] значение A0 * FilterResults[kBPF] + ChannelFilterState.Z1_2
867     Объявляет — const float Dampening = 0.5f / Q;
868     Записывает в FilterResults[kBSF] значение BandStopParam * FilterResults[kHPF] + (1.0f - BandStopParam) * FilterResults[kLPF]
870     Записывает в ChannelFilterState.Z1_1 значение A0 * FilterResults[kHPF] + FilterResults[kBPF]
871     Записывает в ChannelFilterState.Z1_2 значение A0 * FilterResults[kBPF] + FilterResults[kLPF]
873     Записывает в Destination[SampleIndex] значение FilterResults[OutputSource]
```

<a id="sym-1551064"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 879 · function

```
void Audio::FStateVariableFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * LpfOutput,float * HpfOutput,float * BpfOutput,float * BsfOutput)
```

AST · строки 879–902

```
882 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
884   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
886     Объявляет — const float HPF = InputScale * (InSamples[SampleIndex + Channel] - Feedback * FilterState[Channel].Z1_1 - FilterState[Channel].Z1_2);
887     Объявляет — float BPF = Audio::FastTanh(A0 * HPF + FilterState[Channel].Z1_1);
889     Объявляет — const float LPF = A0 * BPF + FilterState[Channel].Z1_2;
890     Объявляет — const float Dampening = 0.5f / Q;
891     Объявляет — const float BSF = BandStopParam * HPF + (1.0f - BandStopParam) * LPF;
893     Записывает в FilterState[Channel].Z1_1 значение A0 * HPF + BPF
894     Записывает в FilterState[Channel].Z1_2 значение A0 * BPF + LPF
896     Записывает в LpfOutput[SampleIndex + Channel] значение LPF
897     Записывает в HpfOutput[SampleIndex + Channel] значение HPF
898     Записывает в BpfOutput[SampleIndex + Channel] значение BPF
899     Записывает в BsfOutput[SampleIndex + Channel] значение BSF
```

<a id="sym-1551065"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 904 · function

```
void Audio::FStateVariableFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * LpfOutBuffers,float * const * HpfOutBuffers,float * const * BpfOutBuffers,float * const * BsfOutBuffers)
```

AST · строки 904–933

```
907 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
909   Объявляет — const float* Source = InBuffers[Channel];
910   Объявляет — float* LpfDestination = LpfOutBuffers[Channel];
911   Объявляет — float* HpfDestination = HpfOutBuffers[Channel];
912   Объявляет — float* BpfDestination = BpfOutBuffers[Channel];
913   Объявляет — float* BsfDestination = BsfOutBuffers[Channel];
914   Объявляет — FFilterState& ChannelFilterState = FilterState[Channel];
915   Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
917     Объявляет — const float HPF = InputScale * (Source[SampleIndex] - Feedback * ChannelFilterState.Z1_1 - ChannelFilterState.Z1_2);
918     Объявляет — float BPF = Audio::FastTanh(A0 * HPF + ChannelFilterState.Z1_1);
920     Объявляет — const float LPF = A0 * BPF + ChannelFilterState.Z1_2;
921     Объявляет — const float Dampening = 0.5f / Q;
922     Объявляет — const float BSF = BandStopParam * HPF + (1.0f - BandStopParam) * LPF;
924     Записывает в ChannelFilterState.Z1_1 значение A0 * HPF + BPF
925     Записывает в ChannelFilterState.Z1_2 значение A0 * BPF + LPF
927     Записывает в LpfDestination[SampleIndex] значение LPF
928     Записывает в HpfDestination[SampleIndex] значение HPF
929     Записывает в BpfDestination[SampleIndex] значение BPF
930     Записывает в BsfDestination[SampleIndex] значение BSF
```

<a id="sym-1551066"></a>

## Audio::FStateVariableFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 935 · function

```
void Audio::FStateVariableFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

AST · строки 935–988

```
938 Объявляет — const float G = A0;
939 Объявляет — const float R = 0.5f * (Feedback - G);
942 Объявляет — const float GSqr = G * G;
943 Объявляет — const float TwoRG = 2.0f * R * G;
944 Объявляет — const float TwoGSqr = 2.0f * GSqr;
946 Объявляет — const int32 NumFloats = InOutComplexValues.Num();
947 Вызывает check(NumFloats % 2 == 0)
948 Цикл — for (int32 Index = 0; Index < NumFloats; Index += 2)
950   Объявляет — const float ZReal = InOutComplexValues[Index + 0];
951   Объявляет — const float ZImag = InOutComplexValues[Index + 1];
952   Объявляет — const std::complex<float> Z(ZReal, ZImag);
955   Объявляет — const std::complex<float> NumeratorLPF = (GSqr * Z + TwoGSqr) * Z + GSqr;
956   Объявляет — const std::complex<float> NumeratorHPF = (Z - 2.0f) * Z + 1.0f;
957   Объявляет — const std::complex<float> NumeratorBPF = G * Z * Z - G;
958   Объявляет — const std::complex<float> Denominator = ((GSqr + TwoRG + 1.0f) * Z + (TwoGSqr - 2.0f)) * Z + (GSqr - TwoRG + 1.0f);
961   Объявляет — const std::complex<float> Reciprocal = 1.0f / Denominator;
962   Объявляет — const std::complex<float> LPF = NumeratorLPF * Reciprocal;
963   Объявляет — const std::complex<float> HPF = NumeratorHPF * Reciprocal;
964   Объявляет — const std::complex<float> BPF = NumeratorBPF * Reciprocal;
965   Объявляет — const std::complex<float> BSF = BandStopParam * HPF + (1.0f - BandStopParam) * LPF;
967   Выбор ветви — switch (FilterType)
969     Ветка default
970     Ветка EFilter::LowPass
971       Записывает в InOutComplexValues[Index + 0] значение LPF.real()
972       Записывает в InOutComplexValues[Index + 1] значение LPF.imag()
973       Выходит из ближайшего цикла или switch — break;
974     Ветка EFilter::HighPass
975       Записывает в InOutComplexValues[Index + 0] значение HPF.real()
976       Записывает в InOutComplexValues[Index + 1] значение HPF.imag()
977       Выходит из ближайшего цикла или switch — break;
978     Ветка EFilter::BandPass
979       Записывает в InOutComplexValues[Index + 0] значение BPF.real()
980       Записывает в InOutComplexValues[Index + 1] значение BPF.imag()
981       Выходит из ближайшего цикла или switch — break;
982     Ветка EFilter::BandStop
983       Записывает в InOutComplexValues[Index + 0] значение BSF.real()
984       Записывает в InOutComplexValues[Index + 1] значение BSF.imag()
985       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551067"></a>

## Audio::FLadderFilter::FLadderFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 990 · function

```
Audio::FLadderFilter::FLadderFilter()
```

AST · строки 990–998

```
991 Инициализирует — : K(0.0f) , Gamma(0.0f) , Alpha(0.0f) , PassBandGainCompensation(0.0f)
996 Вызывает FMemory::Memzero(Factors, sizeof(float) * UE_ARRAY_COUNT(Beta))
997 Вызывает FMemory::Memzero(Beta, sizeof(float) * UE_ARRAY_COUNT(Beta))
```

<a id="sym-1551068"></a>

## Audio::FLadderFilter::~FLadderFilter

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1000 · function

```
Audio::FLadderFilter::~FLadderFilter()
```

AST · строки 1000–1003

```
1001 Пустое тело функции.
```

<a id="sym-1551069"></a>

## Audio::FLadderFilter::Init

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1005 · function

```
void Audio::FLadderFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId,FModulationMatrix * InModMatrix)
```

AST · строки 1005–1014

```
1007 Вызывает IFilter::Init(InSampleRate, InNumChannels, InVoiceId, InModMatrix)
1009 Цикл — for (int32 i = 0; i < 4; ++i)
1011   Вызывает OnePoleFilters[i].Init(InSampleRate, InNumChannels)
1012   Вызывает OnePoleFilters[i].SetFilterType(EFilter::LowPass)
```

<a id="sym-1551070"></a>

## Audio::FLadderFilter::Reset

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1016 · function

```
void Audio::FLadderFilter::Reset()
```

AST · строки 1016–1025

```
1018 Вызывает IFilter::Reset()
1020 Цикл — for (int32 i = 0; i < 4; ++i)
1022   Вызывает OnePoleFilters[i].Reset()
1023   Вызывает OnePoleFilters[i].Reset()
```

<a id="sym-1551071"></a>

## Audio::FLadderFilter::Update

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1027 · function

```
void Audio::FLadderFilter::Update()
```

AST · строки 1027–1078

```
1029 Вызывает IFilter::Update()
1032 Объявляет — const float G = GetGCoefficient();
1033 Объявляет — const float FeedforwardCoeff = G / (1.0f + G);
1035 Записывает в Gamma значение FeedforwardCoeff * FeedforwardCoeff * FeedforwardCoeff * FeedforwardCoeff
1036 Записывает в Alpha значение 1.0f / (1.0f + K * Gamma)
1038 Записывает в Beta[0] значение FeedforwardCoeff * FeedforwardCoeff * FeedforwardCoeff
1039 Записывает в Beta[1] значение FeedforwardCoeff * FeedforwardCoeff
1040 Записывает в Beta[2] значение FeedforwardCoeff
1041 Записывает в Beta[3] значение 1.0f
1043 Объявляет — const float Div = 1.0f + FeedforwardCoeff;
1044 Цикл — for (int32 i = 0; i < 4; ++i)
1046   Вызывает OnePoleFilters[i].SetCoefficient(FeedforwardCoeff)
1047   Обновляет Beta[i] операцией /= с Div
1051 Выбор ветви — switch (FilterType)
1053   Ветка default
1054   Ветка EFilter::LowPass
1055     Записывает в Factors[0] значение 0.0f
1056     Записывает в Factors[1] значение 0.0f
1057     Записывает в Factors[2] значение 0.0f
1058     Записывает в Factors[3] значение 0.0f
1059     Записывает в Factors[4] значение 1.0f
1060     Выходит из ближайшего цикла или switch — break;
1062   Ветка EFilter::BandPass
1063     Записывает в Factors[0] значение 0.0f
1064     Записывает в Factors[1] значение 0.0f
1065     Записывает в Factors[2] значение 4.0f
1066     Записывает в Factors[3] значение -8.0f
1067     Записывает в Factors[4] значение 4.0f
1068     Выходит из ближайшего цикла или switch — break;
1070   Ветка EFilter::HighPass
1071     Записывает в Factors[0] значение 1.0f
1072     Записывает в Factors[1] значение -4.0f
1073     Записывает в Factors[2] значение 6.0f
1074     Записывает в Factors[3] значение -4.0f
1075     Записывает в Factors[4] значение 1.0f
1076     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551072"></a>

## Audio::FLadderFilter::SetQ

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1080 · function

```
void Audio::FLadderFilter::SetQ(const float InQ)
```

AST · строки 1080–1084

```
1082 Записывает в Q значение FMath::Clamp(InQ, 1.0f, 10.0f)
1083 Записывает в K значение 3.88f * (Q - 1.0f) / 9.0f + 0.1f
```

<a id="sym-1551073"></a>

## Audio::FLadderFilter::SetPassBandGainCompensation

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1086 · function

```
void Audio::FLadderFilter::SetPassBandGainCompensation(const float InPassBandGainCompensation)
```

Выполняет присваивание PassBandGainCompensation из InPassBandGainCompensation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1086–1089

```
1088 Записывает в PassBandGainCompensation значение InPassBandGainCompensation
```

<a id="sym-1551074"></a>

## Audio::FLadderFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1091 · function

```
void Audio::FLadderFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

AST · строки 1091–1134

```
1093 Объявляет — float U[MaxFilterChannels];
1095 Объявляет — float OutputFilter0[MaxFilterChannels];
1096 Объявляет — float OutputFilter1[MaxFilterChannels];
1097 Объявляет — float OutputFilter2[MaxFilterChannels];
1098 Объявляет — float OutputFilter3[MaxFilterChannels];
1100 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
1102   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
1104     Объявляет — float Sigma = 0.0f;
1105     Цикл — for (int32 i = 0; i < 4; ++i)
1107       Обновляет Sigma операцией += с OnePoleFilters[i].GetState(Channel) * Beta[i]
1110     Объявляет — float InSample = InSamples[SampleIndex + Channel];
1111     Обновляет InSample операцией *= с 1.0f + PassBandGainCompensation * K
1114     Записывает в U[Channel] значение FMath::Min(Audio::FastTanh((InSample - K * Sigma)* Alpha), 1.0f)
1117   Вызывает OnePoleFilters[0].ProcessAudioFrame(U, OutputFilter0)
1118   Вызывает OnePoleFilters[1].ProcessAudioFrame(OutputFilter0, OutputFilter1)
1119   Вызывает OnePoleFilters[2].ProcessAudioFrame(OutputFilter1, OutputFilter2)
1120   Вызывает OnePoleFilters[3].ProcessAudioFrame(OutputFilter2, OutputFilter3)
1122   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
1124     Объявляет — const int32 OutputSampleIndex = SampleIndex + Channel;
1127     Записывает в OutSamples[OutputSampleIndex] значение Factors[0] * U[Channel]
1128     Обновляет OutSamples[OutputSampleIndex] операцией += с Factors[1] * OutputFilter0[Channel]
1129     Обновляет OutSamples[OutputSampleIndex] операцией += с Factors[2] * OutputFilter1[Channel]
1130     Обновляет OutSamples[OutputSampleIndex] операцией += с Factors[3] * OutputFilter2[Channel]
1131     Обновляет OutSamples[OutputSampleIndex] операцией += с Factors[4] * OutputFilter3[Channel]
```

<a id="sym-1551075"></a>

## Audio::FLadderFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1136 · function

```
void Audio::FLadderFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

AST · строки 1136–1177

```
1138 Объявляет — float U[MaxFilterChannels];
1140 Объявляет — float OutputFilter0[MaxFilterChannels];
1141 Объявляет — float OutputFilter1[MaxFilterChannels];
1142 Объявляет — float OutputFilter2[MaxFilterChannels];
1143 Объявляет — float OutputFilter3[MaxFilterChannels];
1145 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
1147   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
1149     Объявляет — float Sigma = 0.0f;
1150     Цикл — for (int32 i = 0; i < 4; ++i)
1152       Обновляет Sigma операцией += с OnePoleFilters[i].GetState(Channel) * Beta[i]
1155     Объявляет — float InSample = InBuffers[Channel][SampleIndex];
1156     Обновляет InSample операцией *= с 1.0f + PassBandGainCompensation * K
1159     Записывает в U[Channel] значение FMath::Min(Audio::FastTanh((InSample - K * Sigma) * Alpha), 1.0f)
1162   Вызывает OnePoleFilters[0].ProcessAudioFrame(U, OutputFilter0)
1163   Вызывает OnePoleFilters[1].ProcessAudioFrame(OutputFilter0, OutputFilter1)
1164   Вызывает OnePoleFilters[2].ProcessAudioFrame(OutputFilter1, OutputFilter2)
1165   Вызывает OnePoleFilters[3].ProcessAudioFrame(OutputFilter2, OutputFilter3)
1167   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
1170     Записывает в OutBuffers[Channel][SampleIndex] значение Factors[0] * U[Channel]
1171     Обновляет OutBuffers[Channel][SampleIndex] операцией += с Factors[1] * OutputFilter0[Channel]
1172     Обновляет OutBuffers[Channel][SampleIndex] операцией += с Factors[2] * OutputFilter1[Channel]
1173     Обновляет OutBuffers[Channel][SampleIndex] операцией += с Factors[3] * OutputFilter2[Channel]
1174     Обновляет OutBuffers[Channel][SampleIndex] операцией += с Factors[4] * OutputFilter3[Channel]
```

<a id="sym-1551076"></a>

## Audio::FLadderFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Private/Filter.cpp, строка 1179 · function

```
void Audio::FLadderFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

AST · строки 1179–1206

```
1181 Вызывает check(FilterType == EFilter::LowPass)
1184 Объявляет — const float A0 = OnePoleFilters[0].GetCoefficient();
1185 Объявляет — const float A1 = A0;
1186 Объявляет — const float B1 = 2.0f * A0 - 1.0f;
1188 Объявляет — const int32 NumFloats = InOutComplexValues.Num();
1189 Вызывает check(NumFloats % 2 == 0)
1190 Цикл — for (int32 Index = 0; Index < NumFloats; Index += 2)
1192   Объявляет — const float ZReal = InOutComplexValues[Index + 0];
1193   Объявляет — const float ZImag = InOutComplexValues[Index + 1];
1194   Объявляет — const std::complex<float> Z(ZReal, ZImag);
1197   Объявляет — const std::complex<float> OnePoleResponse = (A0 * Z + A1) / (B1 + Z);
1198   Объявляет — const std::complex<float> Series = OnePoleResponse * OnePoleResponse * OnePoleResponse * OnePoleResponse;
1201   Объявляет — const std::complex<float> H = (1.0f + PassBandGainCompensation * K) * Series / (K * Series + 1.0f);
1203   Записывает в InOutComplexValues[Index + 0] значение H.real()
1204   Записывает в InOutComplexValues[Index + 1] значение H.imag()
```

<a id="sym-1551077"></a>

## Audio::FFlanger::FFlanger

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 12 · function

```
Audio::FFlanger::FFlanger()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1551078"></a>

## Audio::FFlanger::~FFlanger

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 16 · function

```
Audio::FFlanger::~FFlanger()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1551079"></a>

## Audio::FFlanger::Init

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 20 · function

```
void Audio::FFlanger::Init(const float InSampleRate)
```

AST · строки 20–26

```
22 Записывает в SampleRate значение InSampleRate
23 Вызывает DelayBuffer.Init(InSampleRate, MaxDelaySec)
24 Записывает в DelayedSignalLevel значение FMath::Clamp(MixLevel, 0.0f, 1.0f)
25 Записывает в NonDelayedSignalLevel значение 1.0f - DelayedSignalLevel
```

<a id="sym-1551080"></a>

## Audio::FFlanger::SetModulationRate

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 28 · function

```
void Audio::FFlanger::SetModulationRate(const float InModulationRate)
```

AST · строки 28–35

```
30 Объявляет — float ClampedInModulationRate = FMath::Clamp(InModulationRate, 0.0f, MaxModulationRate);
31 Если (!FMath::IsNearlyEqual(ClampedInModulationRate, ModulationRate))
33   Записывает в ModulationRate значение ClampedInModulationRate
```

<a id="sym-1551081"></a>

## Audio::FFlanger::SetModulationDepth

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 39 · function

```
void Audio::FFlanger::SetModulationDepth(const float InModulationDepth)
```

AST · строки 39–46

```
41 Объявляет — float ClampedInModulationDepth = FMath::Clamp(InModulationDepth, 0.0f, CenterDelayMsec);
42 Если (!FMath::IsNearlyEqual(ClampedInModulationDepth, ModulationDepth))
44   Записывает в ModulationDepth значение ClampedInModulationDepth
```

<a id="sym-1551082"></a>

## Audio::FFlanger::SetCenterDelay

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 48 · function

```
void Audio::FFlanger::SetCenterDelay(const float InCenterDelay)
```

AST · строки 48–55

```
50 Объявляет — float ClampedInCenterDelay = FMath::Clamp(InCenterDelay, 0.0f, MaxCenterDelay);
51 Если (!FMath::IsNearlyEqual(ClampedInCenterDelay, CenterDelayMsec))
53   Записывает в CenterDelayMsec значение ClampedInCenterDelay
```

<a id="sym-1551083"></a>

## Audio::FFlanger::SetMixLevel

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 57 · function

```
void Audio::FFlanger::SetMixLevel(const float InMixLevel)
```

AST · строки 57–66

```
59 Объявляет — float ClampedInMixLevel = FMath::Clamp(InMixLevel, 0.0f, 1.0f);
60 Если (!FMath::IsNearlyEqual(ClampedInMixLevel, MixLevel))
62   Записывает в MixLevel значение ClampedInMixLevel
63   Записывает в DelayedSignalLevel значение MixLevel
64   Записывает в NonDelayedSignalLevel значение 1.0f - DelayedSignalLevel
```

<a id="sym-1551084"></a>

## Audio::FFlanger::ProcessAudio

Source/Runtime/SignalProcessing/Private/Flanger.cpp, строка 68 · function

```
void Audio::FFlanger::ProcessAudio(const FAlignedFloatBuffer & InBuffer,const int32 InNumSamples,FAlignedFloatBuffer & OutBuffer)
```

AST · строки 68–86

```
71 Вызывает LFO.GenerateBuffer(SampleRate / InNumSamples, ModulationRate, &DelaySample, 1)
72 Вызывает DelayBuffer.SetEasedDelayMsec(ModulationDepth * DelaySample + CenterDelayMsec, true)
75 Если (ScratchBuffer.Num() != InNumSamples)
77   Вызывает ScratchBuffer.Reset()
78   Вызывает ScratchBuffer.AddUninitialized(InBuffer.Num())
80 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
82   Записывает в ScratchBuffer[SampleIndex] значение DelayBuffer.ProcessAudioSample(InBuffer[SampleIndex])
85 Вызывает ArrayWeightedSum(ScratchBuffer, DelayedSignalLevel, InBuffer, NonDelayedSignalLevel, OutBuffer)
```

<a id="sym-1551085"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 30 · prototype

```
CSV_DEFINE_CATEGORY(Audio_Dsp,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1551086"></a>

## Audio::ArraySum

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 47 · function

```
void Audio::ArraySum(TArrayView<const float> InValues,float & OutSum)
```

AST · строки 47–89

```
49 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySum)
50 Записывает в OutSum значение 0.f
52 Объявляет — int32 Num = InValues.Num();
54 Если (bAudio_FloatArrayMath_ISPC_Enabled)
56   Ветка препроцессора — #if INTEL_ISPC
57     Вызывает ispc::ArraySum(InValues.GetData(), OutSum, Num)
60 Иначе
62   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
63   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
65   Если (NumToSimd)
67     Объявляет — VectorRegister4Float Total = VectorSetFloat1(0.f);
69     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
71       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InValues[i]);
72       Записывает в Total значение VectorAdd(Total, VectorData)
75     Объявляет — float Val[4];
76     Вызывает VectorStore(Total, Val)
77     Обновляет OutSum операцией += с Val[0] + Val[1] + Val[2] + Val[3]
80   Если (NumNotToSimd)
82     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
84       Обновляет OutSum операцией += с InValues[i]
```

<a id="sym-1551087"></a>

## Audio::ArraySum

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 91 · function

```
void Audio::ArraySum(TArrayView<const float> InFloatBuffer1,TArrayView<const float> InFloatBuffer2,TArrayView<float> OutputBuffer)
```

AST · строки 91–129

```
93 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySum)
94 Вызывает checkf(InFloatBuffer1.Num() == InFloatBuffer2.Num(), TEXT("Input buffers must be equal length"))
96 Объявляет — const int32 Num = InFloatBuffer1.Num();
98 Если (bAudio_FloatArrayMath_ISPC_Enabled)
100   Ветка препроцессора — #if INTEL_ISPC
101     Вызывает ispc::ArraySum2(InFloatBuffer1.GetData(), InFloatBuffer2.GetData(), OutputBuffer.GetData(), Num)
104 Иначе
106   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
107   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
109   Если (NumToSimd)
111     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
113       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InFloatBuffer1[i]);
114       Объявляет — VectorRegister4Float Input2 = VectorLoad(&InFloatBuffer2[i]);
116       Объявляет — VectorRegister4Float Output = VectorAdd(Input1, Input2);
117       Вызывает VectorStore(Output, &OutputBuffer[i])
121   Если (NumNotToSimd)
123     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
125       Записывает в OutputBuffer[i] значение InFloatBuffer1[i] + InFloatBuffer2[i]
```

<a id="sym-1551088"></a>

## Audio::ArrayCumulativeSum

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 131 · function

```
void Audio::ArrayCumulativeSum(TArrayView<const float> InView,TArray<float> & OutData)
```

AST · строки 131–164

```
134 Объявляет — int32 Num = InView.Num();
135 Вызывает OutData.Reset()
136 Вызывает OutData.AddUninitialized(Num)
138 Если (Num < 1)
140   Завершает вызов без значения
142 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayCumulativeSum)
144 Объявляет — float* OutDataPtr = OutData.GetData();
145 Объявляет — const float* InViewPtr = InView.GetData();
147 Если (bAudio_FloatArrayMath_ISPC_Enabled)
149   Ветка препроцессора — #if INTEL_ISPC
150     Вызывает ispc::ArrayCumulativeSum(InViewPtr, OutDataPtr, Num)
153 Иначе
156   Записывает в *OutDataPtr значение *InViewPtr++
158   Цикл — for (int32 i = 1; i < Num; i++)
160     Объявляет — float Temp = *OutDataPtr++ + *InViewPtr++;
161     Записывает в *OutDataPtr значение Temp
```

<a id="sym-1551089"></a>

## Audio::ArrayMean

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 166 · function

```
void Audio::ArrayMean(TArrayView<const float> InView,float & OutMean)
```

AST · строки 166–196

```
168 Записывает в OutMean значение 0.f
170 Объявляет — const int32 Num = InView.Num();
172 Если (Num < 1)
174   Завершает вызов без значения
176 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMean)
179 Объявляет — const float* DataPtr = InView.GetData();
181 Если (bAudio_FloatArrayMath_ISPC_Enabled)
183   Ветка препроцессора — #if INTEL_ISPC
184     Вызывает ispc::ArrayMean(DataPtr, OutMean, Num)
187 Иначе
189   Цикл — for (int32 i = 0; i < Num; i++)
191     Обновляет OutMean операцией += с DataPtr[i]
194   Обновляет OutMean операцией /= с static_cast<float>(Num)
```

<a id="sym-1551090"></a>

## Audio::ArrayMeanSquared

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 198 · function

```
void Audio::ArrayMeanSquared(TArrayView<const float> InView,float & OutMean)
```

AST · строки 198–227

```
200 Записывает в OutMean значение 0.0f
202 Объявляет — const int32 Num = InView.Num();
204 Если (Num < 1)
206   Завершает вызов без значения
208 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMeanSquared)
210 Объявляет — const float* DataPtr = InView.GetData();
212 Если (bAudio_FloatArrayMath_ISPC_Enabled)
214   Ветка препроцессора — #if INTEL_ISPC
215     Вызывает ispc::ArrayMeanSquared(DataPtr, OutMean, Num)
218 Иначе
220   Цикл — for (int32 i = 0; i < Num; i++)
222     Обновляет OutMean операцией += с DataPtr[i] * DataPtr[i]
225   Обновляет OutMean операцией /= с static_cast<float>(Num)
```

<a id="sym-1551091"></a>

## Audio::ArrayGetMagnitude

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 229 · function

```
float Audio::ArrayGetMagnitude(TArrayView<const float> Buffer)
```

AST · строки 229–276

```
231 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayGetMagnitude)
232 Объявляет — const int32 Num = Buffer.Num();
234 Если (bAudio_FloatArrayMath_ISPC_Enabled)
236   Ветка препроцессора — #if INTEL_ISPC
237     Возвращает ispc::ArrayGetMagnitude(Buffer.GetData(), Num)
240 Иначе
242   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
243   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
245   Объявляет — float Sum = 0.0f;
247   Если (NumToSimd)
249     Объявляет — VectorRegister4Float VectorSum = VectorZero();
251     Объявляет — const float Exponent = 2.0f;
252     Объявляет — VectorRegister4Float ExponentVector = VectorLoadFloat1(&Exponent);
254     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
256       Объявляет — VectorRegister4Float Input = VectorPow(VectorLoad(&Buffer[i]), ExponentVector);
257       Записывает в VectorSum значение VectorAdd(VectorSum, Input)
260     Объявляет — float PartionedSums[4];
261     Вызывает VectorStore(VectorSum, PartionedSums)
263     Обновляет Sum операцией += с PartionedSums[0] + PartionedSums[1] + PartionedSums[2] + PartionedSums[3]
266   Если (NumNotToSimd)
268     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
270       Обновляет Sum операцией += с Buffer[i] * Buffer[i]
274   Возвращает FMath::Sqrt(Sum)
```

<a id="sym-1551092"></a>

## Audio::ArrayGetAverageValue

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 278 · function

```
float Audio::ArrayGetAverageValue(TArrayView<const float> Buffer)
```

AST · строки 278–322

```
280 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayGetAverageValue)
281 Объявляет — const int32 Num = Buffer.Num();
283 Если (bAudio_FloatArrayMath_ISPC_Enabled)
285   Ветка препроцессора — #if INTEL_ISPC
286     Возвращает ispc::ArrayGetAverageValue(Buffer.GetData(), Num)
289 Иначе
291   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
292   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
294   Объявляет — float Sum = 0.0f;
296   Если (NumToSimd)
298     Объявляет — VectorRegister4Float VectorSum = VectorZero();
300     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
302       Объявляет — VectorRegister4Float Input = VectorLoad(&Buffer[i]);
303       Записывает в VectorSum значение VectorAdd(VectorSum, Input)
306     Объявляет — float PartionedSums[4];
307     Вызывает VectorStore(VectorSum, PartionedSums)
309     Обновляет Sum операцией += с PartionedSums[0] + PartionedSums[1] + PartionedSums[2] + PartionedSums[3]
312   Если (NumNotToSimd)
314     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
316       Обновляет Sum операцией += с Buffer[i]
320   Возвращает Sum / Num
```

<a id="sym-1551093"></a>

## Audio::ArrayGetAverageAbsValue

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 324 · function

```
float Audio::ArrayGetAverageAbsValue(TArrayView<const float> Buffer)
```

AST · строки 324–368

```
326 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayGetAverageAbsValue)
327 Объявляет — const int32 Num = Buffer.Num();
329 Если (bAudio_FloatArrayMath_ISPC_Enabled)
331   Ветка препроцессора — #if INTEL_ISPC
332     Возвращает ispc::ArrayGetAverageAbsValue(Buffer.GetData(), Num)
335 Иначе
337   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
338   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
340   Объявляет — float Sum = 0.0f;
342   Если (NumToSimd)
344     Объявляет — VectorRegister4Float VectorSum = VectorZero();
346     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
348       Объявляет — VectorRegister4Float Input = VectorAbs(VectorLoad(&Buffer[i]));
349       Записывает в VectorSum значение VectorAdd(VectorSum, Input)
352     Объявляет — float PartionedSums[4];
353     Вызывает VectorStore(VectorSum, PartionedSums)
355     Обновляет Sum операцией += с PartionedSums[0] + PartionedSums[1] + PartionedSums[2] + PartionedSums[3]
358   Если (NumNotToSimd)
360     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
362       Обновляет Sum операцией += с FMath::Abs(Buffer[i])
366   Возвращает Sum / Num
```

<a id="sym-1551094"></a>

## Audio::ArrayMeanFilter

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 370 · function

```
void Audio::ArrayMeanFilter(TArrayView<const float> InView,int32 WindowSize,int32 WindowOrigin,TArray<float> & OutData)
```

AST · строки 370–443

```
373 Вызывает check(WindowOrigin < WindowSize)
374 Вызывает check(WindowOrigin >= 0)
375 Вызывает check(WindowSize > 0)
378 Объявляет — const int32 Num = InView.Num();
379 Вызывает OutData.Reset()
380 Вызывает OutData.AddUninitialized(Num)
382 Если (Num < 1)
384   Завершает вызов без значения
386 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMeanFilter)
392 Объявляет — TArray<float> SummedData;
393 Вызывает ArrayCumulativeSum(InView, SummedData)
394 Объявляет — const float LastSummedData = SummedData.Last();
396 Объявляет — float* OutDataPtr = OutData.GetData();
397 Объявляет — const float* SummedDataPtr = SummedData.GetData();
399 Если (bAudio_FloatArrayMath_ISPC_Enabled)
401   Ветка препроцессора — #if INTEL_ISPC
402     Вызывает ispc::ArrayMeanFilter(SummedDataPtr, WindowSize, WindowOrigin, OutDataPtr, LastSummedData, Num)
405 Иначе
407   Объявляет — const int32 LastIndexBeforeEndBoundaryCondition = FMath::Max(WindowOrigin + 1, Num - WindowSize + WindowOrigin + 1);
408   Объявляет — const int32 StartOffset = -WindowOrigin - 1;
409   Объявляет — const int32 EndOffset = WindowSize - WindowOrigin - 1;
410   Объявляет — const int32 WindowTail = WindowSize - WindowOrigin;
412   Если ((WindowSize - WindowOrigin) < Num)
415     Цикл — for (int32 i = 0; i < (WindowOrigin + 1); i++)
417       Записывает в OutDataPtr[i] значение SummedDataPtr[i + EndOffset] / FMath::Max(1.f, static_cast<float>(WindowTail + i))
421     Объявляет — const float MeanDivisor = static_cast<float>(WindowSize);
422     Цикл — for (int32 i = WindowOrigin + 1; i < LastIndexBeforeEndBoundaryCondition; i++)
424       Записывает в OutDataPtr[i] значение (SummedDataPtr[i + EndOffset] - SummedDataPtr[i + StartOffset]) / MeanDivisor
427   Иначе
430     Объявляет — const float ArrayMean = LastSummedData / static_cast<float>(Num);
431     Цикл — for (int32 i = 0; i < LastIndexBeforeEndBoundaryCondition; i++)
433       Записывает в OutDataPtr[i] значение ArrayMean
438   Цикл — for (int32 i = LastIndexBeforeEndBoundaryCondition; i < Num; i++)
440     Записывает в OutDataPtr[i] значение (LastSummedData - SummedDataPtr[i + StartOffset]) / static_cast<float>(Num - i + WindowOrigin)
```

<a id="sym-1551095"></a>

## Audio::ArrayMaxFilter

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 445 · function

```
void Audio::ArrayMaxFilter(TArrayView<const float> InView,int32 WindowSize,int32 WindowOrigin,TArray<float> & OutData)
```

AST · строки 445–523

```
448 Вызывает check(WindowOrigin < WindowSize)
449 Вызывает check(WindowOrigin >= 0)
450 Вызывает check(WindowSize > 0)
452 Объявляет — int32 StartIndex = -WindowOrigin;
453 Объявляет — int32 EndIndex = StartIndex + WindowSize;
456 Объявляет — int32 Num = InView.Num();
457 Вызывает OutData.Reset()
458 Вызывает OutData.AddUninitialized(Num)
460 Если (Num < 1)
462   Завершает вызов без значения
464 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMaxFilter)
467 Объявляет — int32 ActualStartIndex = 0;
468 Объявляет — int32 ActualEndIndex = FMath::Min(EndIndex, Num);
470 Объявляет — const float* InViewPtr = InView.GetData();
471 Объявляет — float* OutDataPtr = OutData.GetData();
472 Объявляет — int32 MaxIndex = 0;
473 Объявляет — float MaxValue = InView[0];
475 Цикл — for (int32 i = ActualStartIndex; i < ActualEndIndex; i++)
477   Если (InViewPtr[i] > MaxValue)
479     Записывает в MaxValue значение InViewPtr[i]
480     Записывает в MaxIndex значение i
483 Записывает в OutDataPtr[0] значение MaxValue
485 Операция — StartIndex++
486 Операция — EndIndex++
489 Цикл — for (int32 i = 1; i < Num; i++)
491   Записывает в ActualStartIndex значение FMath::Max(StartIndex, 0)
492   Записывает в ActualEndIndex значение FMath::Min(EndIndex, Num)
494   Если (MaxIndex < StartIndex)
497     Записывает в MaxIndex значение ActualStartIndex
498     Записывает в MaxValue значение InViewPtr[MaxIndex]
499     Цикл — for (int32 j = ActualStartIndex + 1; j < ActualEndIndex; j++)
501       Если (InViewPtr[j] > MaxValue)
503         Записывает в MaxIndex значение j
504         Записывает в MaxValue значение InViewPtr[MaxIndex]
508   Иначе
511     Если (InViewPtr[ActualEndIndex - 1] > MaxValue)
513       Записывает в MaxIndex значение ActualEndIndex - 1
514       Записывает в MaxValue значение InViewPtr[MaxIndex]
518   Записывает в OutDataPtr[i] значение MaxValue
520   Операция — StartIndex++
521   Операция — EndIndex++
```

<a id="sym-1551096"></a>

## Audio::ArrayGetEuclideanNorm

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 525 · function

```
void Audio::ArrayGetEuclideanNorm(TArrayView<const float> InView,float & OutEuclideanNorm)
```

AST · строки 525–550

```
527 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayGetEuclideanNorm)
530 Записывает в OutEuclideanNorm значение 0.0f
531 Объявляет — const int32 Num = InView.Num();
532 Объявляет — const float* InViewData = InView.GetData();
534 Если (bAudio_FloatArrayMath_ISPC_Enabled)
536   Ветка препроцессора — #if INTEL_ISPC
537     Вызывает ispc::ArrayGetEuclideanNorm(InViewData, OutEuclideanNorm, Num)
540 Иначе
543   Цикл — for (int32 i = 0; i < Num; i++)
545     Обновляет OutEuclideanNorm операцией += с InViewData[i] * InViewData[i]
548   Записывает в OutEuclideanNorm значение FMath::Sqrt(OutEuclideanNorm)
```

<a id="sym-1551097"></a>

## Audio::ArrayAbs

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 552 · function

```
void Audio::ArrayAbs(TArrayView<const float> InBuffer,TArrayView<float> OutBuffer)
```

AST · строки 552–589

```
554 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayAbs)
555 Объявляет — const int32 Num = InBuffer.Num();
556 Вызывает check(OutBuffer.Num() == Num)
558 Объявляет — const float* InData = InBuffer.GetData();
559 Объявляет — float* OutData = OutBuffer.GetData();
561 Если (bAudio_FloatArrayMath_ISPC_Enabled)
563   Ветка препроцессора — #if INTEL_ISPC
564     Вызывает ispc::ArrayAbs(InData, OutData, Num)
567 Иначе
569   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
570   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
572   Если (NumToSimd)
574     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
576       Объявляет — VectorRegister4Float Input = VectorLoad(&InData[i]);
577       Вызывает VectorStore(VectorAbs(Input), &OutData[i])
581   Если (NumNotToSimd)
583     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
585       Записывает в OutData[i] значение FMath::Abs(InData[i])
```

<a id="sym-1551098"></a>

## Audio::ArrayAbsInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 592 · function

```
void Audio::ArrayAbsInPlace(TArrayView<float> InView)
```

AST · строки 592–626

```
594 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayAbsInPlace)
595 Объявляет — const int32 Num = InView.Num();
596 Объявляет — float* Data = InView.GetData();
598 Если (bAudio_FloatArrayMath_ISPC_Enabled)
600   Ветка препроцессора — #if INTEL_ISPC
601     Вызывает ispc::ArrayAbsInPlace(Data, Num)
604 Иначе
606   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
607   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
609   Если (NumToSimd)
611     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
613       Объявляет — VectorRegister4Float Input = VectorLoad(&Data[i]);
614       Вызывает VectorStore(VectorAbs(Input), &Data[i])
618   Если (NumNotToSimd)
620     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
622       Записывает в Data[i] значение FMath::Abs(Data[i])
```

<a id="sym-1551099"></a>

## Audio::ArrayClampMinInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 628 · function

```
void Audio::ArrayClampMinInPlace(TArrayView<float> InView,float InMin)
```

AST · строки 628–647

```
630 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayClampMinInPlace)
631 Объявляет — const int32 Num = InView.Num();
632 Объявляет — float* Data = InView.GetData();
634 Если (bAudio_FloatArrayMath_ISPC_Enabled)
636   Ветка препроцессора — #if INTEL_ISPC
637     Вызывает ispc::ArrayClampMinInPlace(Data, InMin, Num)
640 Иначе
642   Цикл — for (int32 i = 0; i < Num; i++)
644     Записывает в Data[i] значение FMath::Max(InMin, Data[i])
```

<a id="sym-1551100"></a>

## Audio::ArrayClampMaxInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 649 · function

```
void Audio::ArrayClampMaxInPlace(TArrayView<float> InView,float InMax)
```

AST · строки 649–668

```
651 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayClampMaxInPlace)
652 Объявляет — const int32 Num = InView.Num();
653 Объявляет — float* Data = InView.GetData();
655 Если (bAudio_FloatArrayMath_ISPC_Enabled)
657   Ветка препроцессора — #if INTEL_ISPC
658     Вызывает ispc::ArrayClampMaxInPlace(Data, InMax, Num)
661 Иначе
663   Цикл — for (int32 i = 0; i < Num; i++)
665     Записывает в Data[i] значение FMath::Min(InMax, Data[i])
```

<a id="sym-1551101"></a>

## Audio::ArrayClampInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 670 · function

```
void Audio::ArrayClampInPlace(TArrayView<float> InView,float InMin,float InMax)
```

AST · строки 670–690

```
672 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayClampInPlace)
674 Объявляет — const int32 Num = InView.Num();
675 Объявляет — float* Data = InView.GetData();
677 Если (bAudio_FloatArrayMath_ISPC_Enabled)
679   Ветка препроцессора — #if INTEL_ISPC
680     Вызывает ispc::ArrayClampInPlace(Data, InMin, InMax, Num)
683 Иначе
685   Цикл — for (int32 i = 0; i < Num; i++)
687     Записывает в Data[i] значение FMath::Clamp(Data[i], InMin, InMax)
```

<a id="sym-1551102"></a>

## Audio::ArrayMinMaxNormalize

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 692 · function

```
void Audio::ArrayMinMaxNormalize(TArrayView<const float> InView,TArray<float> & OutArray)
```

AST · строки 692–739

```
694 Объявляет — const int32 Num = InView.Num();
695 Вызывает OutArray.Reset(Num)
697 Если (Num < 1)
699   Завершает вызов без значения
701 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMinMaxNormalize)
703 Вызывает OutArray.AddUninitialized(Num)
705 Объявляет — const float* InDataPtr = InView.GetData();
706 Объявляет — float* OutDataPtr = OutArray.GetData();
708 Если (bAudio_FloatArrayMath_ISPC_Enabled)
710   Ветка препроцессора — #if INTEL_ISPC
711     Вызывает ispc::ArrayMinMaxNormalize(InDataPtr, OutDataPtr, Num)
714 Иначе
716   Объявляет — float MaxValue = InDataPtr[0];
717   Объявляет — float MinValue = InDataPtr[0];
720   Цикл — for (int32 i = 1; i < Num; i++)
722     Если (InDataPtr[i] < MinValue)
724       Записывает в MinValue значение InDataPtr[i]
726     Иначе
726       Если (InDataPtr[i] > MaxValue)
728         Записывает в MaxValue значение InDataPtr[i]
733   Объявляет — float Scale = 1.f / FMath::Max(SMALL_NUMBER, MaxValue - MinValue);
734   Цикл — for (int32 i = 0; i < Num; i++)
736     Записывает в OutDataPtr[i] значение (InDataPtr[i] - MinValue) * Scale
```

<a id="sym-1551103"></a>

## Audio::ArrayMax

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 741 · function

```
void Audio::ArrayMax(const TArrayView<const float> & InView1,const TArrayView<const float> & InView2,const TArrayView<float> & OutView)
```

AST · строки 741–778

```
743 Вызывает check(InView1.Num() == InView2.Num())
744 Вызывает check(InView1.Num() == OutView.Num())
746 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMax)
747 Объявляет — const int32 Num = InView1.Num();
749 Если (bAudio_FloatArrayMath_ISPC_Enabled)
751   Ветка препроцессора — #if INTEL_ISPC
752     Вызывает ispc::ArrayMax(InView1.GetData(), InView2.GetData(), OutView.GetData(), Num)
755 Иначе
757   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
758   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
760   Если (NumToSimd)
762     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
764       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InView1[i]);
765       Объявляет — VectorRegister4Float Input2 = VectorLoad(&InView2[i]);
766       Вызывает VectorStore(VectorMax(Input1, Input2), &OutView[i])
770   Если (NumNotToSimd)
772     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
774       Записывает в OutView[i] значение FMath::Max(InView1[i], InView2[i])
```

<a id="sym-1551104"></a>

## Audio::ArrayMaxAbsValue

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 780 · function

```
float Audio::ArrayMaxAbsValue(const TArrayView<const float> InView)
```

AST · строки 780–825

```
782 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMaxAbsValue)
784 Объявляет — const int32 Num = InView.Num();
785 Объявляет — const float* Data = InView.GetData();
787 Если (bAudio_FloatArrayMath_ISPC_Enabled)
789   Ветка препроцессора — #if INTEL_ISPC
790     Возвращает ispc::ArrayMaxAbsValue(Data, Num)
793 Иначе
795   Объявляет — float Max = 0.f;
796   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
797   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
799   Объявляет — VectorRegister4Float MaxVector = VectorSetFloat1(0.f);
801   Если (NumToSimd)
803     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
805       Объявляет — VectorRegister4Float Input1 = VectorLoad(&Data[i]);
807       Записывает в MaxVector значение VectorMax(MaxVector, VectorAbs(Input1))
810     Объявляет — AlignedFloat4 OutArray(MaxVector);
812     Записывает в Max значение FMath::Max(FMath::Max(OutArray[0], OutArray[1]), FMath::Max(OutArray[2], OutArray[3]))
815   Если (NumNotToSimd)
817     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
819       Записывает в Max значение FMath::Max(FMath::Abs(Data[i]), Max)
823   Возвращает Max
```

<a id="sym-1551105"></a>

## Audio::ArrayMultiply

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 827 · function

```
void Audio::ArrayMultiply(TArrayView<const float> InFloatBufferA,TArrayView<const float> InFloatBufferB,TArrayView<float> OutBuffer)
```

AST · строки 827–858

```
829 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMultiply)
830 Вызывает checkf((InFloatBufferA.Num() == InFloatBufferB.Num()) && (InFloatBufferA.Num() == OutBuffer.Num()), TEXT("Input buffers must be equal length"))
832 Объявляет — const int32 Num = InFloatBufferA.Num();
834 Если (bAudio_FloatArrayMath_ISPC_Enabled)
836   Ветка препроцессора — #if INTEL_ISPC
837     Вызывает ispc::ArrayMultiply(InFloatBufferA.GetData(), InFloatBufferB.GetData(), OutBuffer.GetData(), Num)
840 Иначе
842   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
844   Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
846     Объявляет — VectorRegister4Float Input1 = VectorLoad(&InFloatBufferA[i]);
847     Объявляет — VectorRegister4Float Input2 = VectorLoad(&InFloatBufferB[i]);
849     Объявляет — VectorRegister4Float Output = VectorMultiply(Input1, Input2);
850     Вызывает VectorStore(Output, &OutBuffer[i])
853   Цикл — for (int32 i = NumToSimd; i < Num; ++i)
855     Записывает в OutBuffer[i] значение InFloatBufferA[i] * InFloatBufferB[i]
```

<a id="sym-1551106"></a>

## Audio::ArrayMultiplyInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 860 · function

```
void Audio::ArrayMultiplyInPlace(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToMultiply)
```

AST · строки 860–898

```
862 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMultiplyInPlace)
863 Вызывает checkf(InFloatBuffer.Num() == BufferToMultiply.Num(), TEXT("Input buffers must be equal length"))
865 Объявляет — const int32 Num = BufferToMultiply.Num();
867 Если (bAudio_FloatArrayMath_ISPC_Enabled)
869   Ветка препроцессора — #if INTEL_ISPC
870     Вызывает ispc::ArrayMultiplyInPlace(InFloatBuffer.GetData(), BufferToMultiply.GetData(), Num)
873 Иначе
875   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
876   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
878   Если (NumToSimd)
880     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
882       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InFloatBuffer[i]);
883       Объявляет — VectorRegister4Float Output = VectorLoad(&BufferToMultiply[i]);
885       Записывает в Output значение VectorMultiply(Input1, Output)
886       Вызывает VectorStore(Output, &BufferToMultiply[i])
890   Если (NumNotToSimd)
892     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
894       Записывает в BufferToMultiply[i] значение InFloatBuffer[i] * BufferToMultiply[i]
```

<a id="sym-1551107"></a>

## Audio::ArrayComplexMultiplyInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 900 · function

```
void Audio::ArrayComplexMultiplyInPlace(TArrayView<const float> InValues1,TArrayView<float> InValues2)
```

AST · строки 900–956

```
902 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayComplexMultiplyInPlace)
903 Вызывает check(InValues1.Num() == InValues2.Num())
905 Объявляет — const int32 Num = InValues1.Num();
908 Вызывает check((Num % 2) == 0)
910 Объявляет — const float* InData1 = InValues1.GetData();
911 Объявляет — float* InData2 = InValues2.GetData();
913 Если (bAudio_FloatArrayMath_ISPC_Enabled)
915   Ветка препроцессора — #if INTEL_ISPC
916     Вызывает ispc::ArrayComplexMultiplyInPlace(InData1, InData2, Num)
919 Иначе
921   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
922   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
924   Если (NumToSimd)
926     Объявляет — const VectorRegister4Float RealSignFlip = MakeVectorRegister(-1.f, 1.f, -1.f, 1.f);
928     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
930       Объявляет — VectorRegister4Float VectorData1 = VectorLoad(&InData1[i]);
931       Объявляет — VectorRegister4Float VectorData2 = VectorLoad(&InData2[i]);
933       Объявляет — VectorRegister4Float VectorData1Real = VectorSwizzle(VectorData1, 0, 0, 2, 2);
934       Объявляет — VectorRegister4Float VectorData1Imag = VectorSwizzle(VectorData1, 1, 1, 3, 3);
935       Объявляет — VectorRegister4Float VectorData2Swizzle = VectorSwizzle(VectorData2, 1, 0, 3, 2);
937       Объявляет — VectorRegister4Float Result = VectorMultiply(VectorData1Imag, VectorData2Swizzle);
938       Записывает в Result значение VectorMultiply(Result, RealSignFlip)
939       Записывает в Result значение VectorMultiplyAdd(VectorData1Real, VectorData2, Result)
941       Вызывает VectorStore(Result, &InData2[i])
945   Если (NumNotToSimd)
947     Цикл — for (int32 i = NumToSimd; i < Num; i += 2)
949       Объявляет — float Real = (InData1[i] * InData2[i]) - (InData1[i + 1] * InData2[i + 1]);
950       Объявляет — float Imag = (InData1[i] * InData2[i + 1]) + (InData1[i + 1] * InData2[i]);
951       Записывает в InData2[i] значение Real
952       Записывает в InData2[i + 1] значение Imag
```

<a id="sym-1551108"></a>

## Audio::ArrayComplexMultiplyAdd

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 958 · function

```
void Audio::ArrayComplexMultiplyAdd(TArrayView<const float> InValues1,TArrayView<const float> InValues2,TArrayView<float> OutArray)
```

AST · строки 958–1036

```
960 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayComplexMultiplyAdd)
962 Вызывает check(InValues1.Num() == InValues2.Num())
963 Вызывает check(OutArray.Num() == InValues1.Num())
965 Объявляет — const int32 Num = InValues1.Num();
967 Объявляет — const float* InAData = InValues1.GetData();
968 Объявляет — const float* InBData = InValues2.GetData();
969 Объявляет — float* OutData = OutArray.GetData();
971 Если (bAudio_FloatArrayMath_ISPC_Enabled)
973   Ветка препроцессора — #if INTEL_ISPC
974     Вызывает ispc::ArrayComplexMultiplyAdd(InAData, InBData, OutData, Num)
977 Иначе
979   Объявляет — const int32 NumSimd = Num & MathIntrinsics::SimdMask;
983   Вызывает check(NumSimd % 2 == 0)
985   Объявляет — const VectorRegister4Float SignFlip = MakeVectorRegisterFloat(-1.f, 1.f, -1.f, 1.f);
987   Цикл — for (int32 i = 0; i < NumSimd; i += 4)
999     Объявляет — VectorRegister4Float VectorInA = VectorLoad(&InAData[i]);
1001     Объявляет — VectorRegister4Float Temp1 = VectorSwizzle(VectorInA, 1, 0, 3, 2);
1004     Объявляет — VectorRegister4Float VectorInB = VectorLoad(&InBData[i]);
1006     Объявляет — VectorRegister4Float Temp2 = VectorSwizzle(VectorInB, 0, 0, 2, 2);
1008     Объявляет — VectorRegister4Float Temp3 = VectorSwizzle(VectorInB, 1, 1, 3, 3);
1012     Записывает в VectorInA значение VectorMultiply(VectorInA, Temp2)
1015     Записывает в Temp1 значение VectorMultiply(Temp1, Temp3)
1019     Записывает в Temp1 значение VectorMultiplyAdd(Temp1, SignFlip, VectorInA)
1022     Объявляет — VectorRegister4Float VectorOut = VectorLoad(&OutData[i]);
1023     Записывает в VectorOut значение VectorAdd(Temp1, VectorOut)
1025     Вызывает VectorStore(VectorOut, &OutData[i])
1028   Цикл — for (int32 i = NumSimd; i < Num; i += 2)
1031     Обновляет OutData[i] операцией += с (InAData[i] * InBData[i]) - (InAData[i + 1] * InBData[i + 1])
1033     Обновляет OutData[i + 1] операцией += с (InAData[i + 1] * InBData[i]) + (InAData[i] * InBData[i + 1])
```

<a id="sym-1551109"></a>

## Audio::ArrayMultiplyByConstant

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1038 · function

```
void Audio::ArrayMultiplyByConstant(TArrayView<const float> InFloatBuffer,float InValue,TArrayView<float> OutFloatBuffer)
```

AST · строки 1038–1087

```
1040 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMultiplyByConstant)
1041 Вызывает check(InFloatBuffer.Num() == OutFloatBuffer.Num())
1043 Объявляет — const int32 Num = InFloatBuffer.Num();
1046 Объявляет — const float* InBufferPtr = InFloatBuffer.GetData();
1047 Объявляет — float* OutBufferPtr = OutFloatBuffer.GetData();
1049 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1051   Ветка препроцессора — #if INTEL_ISPC
1052     Вызывает ispc::ArrayMultiplyByConstant(InBufferPtr, InValue, OutBufferPtr, Num)
1055 Иначе
1058   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1059   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1061   Если (NumToSimd)
1064     Объявляет — const VectorRegister4Float MultiplyValue = VectorLoadFloat1(&InValue);
1065     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1068       Объявляет — VectorRegister4Float InputBufferRegister = VectorLoad(&InBufferPtr[i]);
1071       Объявляет — VectorRegister4Float Temp = VectorMultiply(InputBufferRegister, MultiplyValue);
1074       Вызывает VectorStore(Temp, &OutBufferPtr[i])
1078   Если (NumNotToSimd)
1081     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
1083       Записывает в OutBufferPtr[i] значение InValue * InBufferPtr[i]
```

<a id="sym-1551110"></a>

## Audio::ArrayMultiplyByConstantInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1089 · function

```
void Audio::ArrayMultiplyByConstantInPlace(TArrayView<float> InOutBuffer,float InGain)
```

AST · строки 1089–1126

```
1091 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMultiplyByConstantInPlace)
1092 Объявляет — int32 Num = InOutBuffer.Num();
1093 Объявляет — float* InOutData = InOutBuffer.GetData();
1095 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1097   Ветка препроцессора — #if INTEL_ISPC
1098     Вызывает ispc::ArrayMultiplyByConstantInPlace(InOutData, Num, InGain)
1101 Иначе
1103   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1104   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1106   Объявляет — const VectorRegister4Float Gain = VectorLoadFloat1(&InGain);
1108   Если (NumToSimd)
1110     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1112       Объявляет — VectorRegister4Float Output = VectorLoad(&InOutData[i]);
1113       Записывает в Output значение VectorMultiply(Output, Gain)
1114       Вызывает VectorStore(Output, &InOutData[i])
1118   Если (NumNotToSimd)
1120     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1122       Обновляет InOutData[i] операцией *= с InGain
```

<a id="sym-1551111"></a>

## Audio::ArrayAddInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1128 · function

```
void Audio::ArrayAddInPlace(TArrayView<const float> InValues,TArrayView<float> InAccumulateValues)
```

AST · строки 1128–1170

```
1130 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayAddInPlace)
1132 Вызывает check(InValues.Num() == InAccumulateValues.Num())
1134 Объявляет — const int32 Num = InValues.Num();
1136 Объявляет — const float* InData = InValues.GetData();
1137 Объявляет — float* InAccumulateData = InAccumulateValues.GetData();
1139 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1141   Ветка препроцессора — #if INTEL_ISPC
1142     Вызывает ispc::ArrayAddInPlace(InData, InAccumulateData, Num)
1145 Иначе
1147   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1148   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1150   Если (NumToSimd)
1152     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1154       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InData[i]);
1155       Объявляет — VectorRegister4Float VectorAccumData = VectorLoad(&InAccumulateData[i]);
1157       Объявляет — VectorRegister4Float VectorOut = VectorAdd(VectorData, VectorAccumData);
1158       Вызывает VectorStore(VectorOut, &InAccumulateData[i])
1162   Если (NumNotToSimd)
1164     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1166       Обновляет InAccumulateData[i] операцией += с InData[i]
```

<a id="sym-1551112"></a>

## Audio::ArrayAddConstantInplace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1172 · function

```
void Audio::ArrayAddConstantInplace(TArrayView<float> InOutBuffer,float InConstant)
```

AST · строки 1172–1209

```
1174 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayAddConstantInplace)
1175 Объявляет — int32 Num = InOutBuffer.Num();
1176 Объявляет — float* InOutData = InOutBuffer.GetData();
1178 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1180   Ветка препроцессора — #if INTEL_ISPC
1181     Вызывает ispc::ArrayAddConstantInplace(InOutData, Num, InConstant)
1184 Иначе
1186   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1187   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1189   Объявляет — const VectorRegister4Float Constant = VectorLoadFloat1(&InConstant);
1191   Если (NumToSimd)
1193     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1195       Объявляет — VectorRegister4Float Output = VectorLoad(&InOutData[i]);
1196       Записывает в Output значение VectorAdd(Output, Constant)
1197       Вызывает VectorStore(Output, &InOutData[i])
1201   Если (NumNotToSimd)
1203     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1205       Обновляет InOutData[i] операцией += с InConstant
```

<a id="sym-1551113"></a>

## Audio::ArrayMultiplyAddInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1211 · function

```
void Audio::ArrayMultiplyAddInPlace(TArrayView<const float> InValues,float InMultiplier,TArrayView<float> InAccumulateValues)
```

AST · строки 1211–1234

```
1213 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMultiplyAddInPlace)
1214 Вызывает check(InValues.Num() == InAccumulateValues.Num())
1216 Объявляет — const int32 Num = InValues.Num();
1218 Объявляет — const float* InData = InValues.GetData();
1219 Объявляет — float* InAccumulateData = InAccumulateValues.GetData();
1221 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1223   Ветка препроцессора — #if INTEL_ISPC
1224     Вызывает ispc::ArrayMultiplyAddInPlace(InData, InMultiplier, InAccumulateData, Num)
1227 Иначе
1229   Цикл — for (int32 i = 0; i < Num; i++)
1231     Обновляет InAccumulateData[i] операцией += с InData[i] * InMultiplier
```

<a id="sym-1551114"></a>

## Audio::ArrayLerpAddInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1236 · function

```
void Audio::ArrayLerpAddInPlace(TArrayView<const float> InValues,float InStartMultiplier,float InEndMultiplier,TArrayView<float> InAccumulateValues)
```

AST · строки 1236–1288

```
1238 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayLerpAddInPlace)
1239 Вызывает check(InValues.Num() == InAccumulateValues.Num())
1241 Объявляет — const int32 Num = InValues.Num();
1243 Объявляет — const float* InData = InValues.GetData();
1244 Объявляет — float* InAccumulateData = InAccumulateValues.GetData();
1246 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1248   Ветка препроцессора — #if INTEL_ISPC
1249     Вызывает ispc::ArrayLerpAddInPlace(InData, InStartMultiplier, InEndMultiplier, InAccumulateData, Num)
1252 Иначе
1254   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1255   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1257   Объявляет — const float Delta = (InEndMultiplier - InStartMultiplier) / FMath::Max(1.f, static_cast<float>(Num - 1));
1259   Объявляет — const float FourByDelta = 4.f * Delta;
1260   Объявляет — VectorRegister4Float VectorDelta = MakeVectorRegister(FourByDelta, FourByDelta, FourByDelta, FourByDelta);
1261   Объявляет — VectorRegister4Float VectorMultiplier = MakeVectorRegister(InStartMultiplier, InStartMultiplier + Delta, InStartMultiplier + 2.f * Delta, InStartMultiplier + 3.f * Delta);
1263   Если (NumToSimd)
1265     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1267       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InData[i]);
1268       Объявляет — VectorRegister4Float VectorAccumData = VectorLoad(&InAccumulateData[i]);
1270       Объявляет — VectorRegister4Float VectorOut = VectorMultiplyAdd(VectorData, VectorMultiplier, VectorAccumData);
1271       Записывает в VectorMultiplier значение VectorAdd(VectorMultiplier, VectorDelta)
1273       Вызывает VectorStore(VectorOut, &InAccumulateData[i])
1277   Если (NumNotToSimd)
1279     Объявляет — float Multiplier = InStartMultiplier + NumToSimd * Delta;
1281     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1283       Обновляет InAccumulateData[i] операцией += с InData[i] * Multiplier
1284       Обновляет Multiplier операцией += с Delta
```

<a id="sym-1551115"></a>

## Audio::ArraySubtract

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1291 · function

```
void Audio::ArraySubtract(TArrayView<const float> InMinuend,TArrayView<const float> InSubtrahend,TArrayView<float> OutBuffer)
```

AST · строки 1291–1328

```
1293 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySubtract)
1294 Объявляет — const int32 Num = InMinuend.Num();
1296 Вызывает checkf(Num == InSubtrahend.Num() && Num == OutBuffer.Num(), TEXT("InMinuend, InSubtrahend, and OutBuffer must have equal Num elements (%d vs %d vs %d)"), Num, InSubtrahend.Num(), OutBuffer.Num())
1298 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1300   Ветка препроцессора — #if INTEL_ISPC
1301     Вызывает ispc::ArraySubtract(InMinuend.GetData(), InSubtrahend.GetData(), OutBuffer.GetData(), Num)
1304 Иначе
1306   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1307   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1309   Если (NumToSimd)
1311     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1313       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InMinuend[i]);
1314       Объявляет — VectorRegister4Float Input2 = VectorLoad(&InSubtrahend[i]);
1315       Объявляет — VectorRegister4Float Output = VectorSubtract(Input1, Input2);
1316       Вызывает VectorStore(Output, &OutBuffer[i])
1320   Если (NumNotToSimd)
1322     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
1324       Записывает в OutBuffer[i] значение InMinuend[i] - InSubtrahend[i]
```

<a id="sym-1551116"></a>

## Audio::ArraySubtractInPlace1

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1331 · function

```
void Audio::ArraySubtractInPlace1(TArrayView<const float> InMinuend,TArrayView<float> InOutSubtrahend)
```

AST · строки 1331–1369

```
1333 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySubtractInPlace1)
1334 Вызывает checkf(InMinuend.Num() == InOutSubtrahend.Num(), TEXT("Input buffers must be equal length"))
1336 Объявляет — const int32 Num = InMinuend.Num();
1338 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1340   Ветка препроцессора — #if INTEL_ISPC
1341     Вызывает ispc::ArraySubtractInPlace1(InMinuend.GetData(), InOutSubtrahend.GetData(), Num)
1344 Иначе
1346   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1347   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1349   Если (NumToSimd)
1351     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1353       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InMinuend[i]);
1354       Объявляет — VectorRegister4Float Input2 = VectorLoad(&InOutSubtrahend[i]);
1356       Объявляет — VectorRegister4Float Output = VectorSubtract(Input1, Input2);
1357       Вызывает VectorStore(Output, &InOutSubtrahend[i])
1361   Если (NumNotToSimd)
1363     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
1365       Записывает в InOutSubtrahend[i] значение InMinuend[i] - InOutSubtrahend[i]
```

<a id="sym-1551117"></a>

## Audio::ArraySubtractInPlace2

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1372 · function

```
void Audio::ArraySubtractInPlace2(TArrayView<float> InOutMinuend,TArrayView<const float> InSubtrahend)
```

AST · строки 1372–1410

```
1374 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySubtractInPlace2)
1375 Вызывает checkf(InOutMinuend.Num() == InSubtrahend.Num(), TEXT("Input buffers must be equal length"))
1377 Объявляет — const int32 Num = InOutMinuend.Num();
1379 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1381   Ветка препроцессора — #if INTEL_ISPC
1382     Вызывает ispc::ArraySubtractInPlace2(InOutMinuend.GetData(), InSubtrahend.GetData(), Num)
1385 Иначе
1387   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1388   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1390   Если (NumToSimd)
1392     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1394       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InOutMinuend[i]);
1395       Объявляет — VectorRegister4Float Input2 = VectorLoad(&InSubtrahend[i]);
1397       Объявляет — VectorRegister4Float Output = VectorSubtract(Input1, Input2);
1398       Вызывает VectorStore(Output, &InOutMinuend[i])
1402   Если (NumNotToSimd)
1404     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
1406       Записывает в InOutMinuend[i] значение InOutMinuend[i] - InSubtrahend[i]
```

<a id="sym-1551118"></a>

## Audio::ArraySubtractByConstantInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1412 · function

```
void Audio::ArraySubtractByConstantInPlace(TArrayView<float> InValues,float InSubtrahend)
```

AST · строки 1412–1448

```
1414 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySubtractByConstantInPlace)
1415 Объявляет — const int32 Num = InValues.Num();
1416 Объявляет — float* InData = InValues.GetData();
1417 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1419   Ветка препроцессора — #if INTEL_ISPC
1420     Вызывает ispc::ArraySubtractByConstantInPlace(InData, InSubtrahend, Num)
1423 Иначе
1425   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1426   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1428   Объявляет — const VectorRegister4Float VectorSubtrahend = VectorSetFloat1(InSubtrahend);
1430   Если (NumToSimd)
1432     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1434       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InData[i]);
1435       Записывает в VectorData значение VectorSubtract(VectorData, VectorSubtrahend)
1436       Вызывает VectorStore(VectorData, &InData[i])
1440   Если (NumNotToSimd)
1442     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1444       Обновляет InData[i] операцией -= с InSubtrahend
```

<a id="sym-1551119"></a>

## Audio::ArraySquare

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1450 · function

```
void Audio::ArraySquare(TArrayView<const float> InValues,TArrayView<float> OutValues)
```

AST · строки 1450–1489

```
1452 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySquare)
1453 Вызывает check(InValues.Num() == OutValues.Num())
1455 Объявляет — const int32 Num = InValues.Num();
1457 Объявляет — const float* InData = InValues.GetData();
1458 Объявляет — float* OutData = OutValues.GetData();
1460 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1462   Ветка препроцессора — #if INTEL_ISPC
1463     Вызывает ispc::ArraySquare(InData, OutData, Num)
1466 Иначе
1468   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1469   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1471   Если (NumToSimd)
1473     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1475       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InData[i]);
1476       Записывает в VectorData значение VectorMultiply(VectorData, VectorData)
1477       Вызывает VectorStore(VectorData, &OutData[i])
1481   Если (NumNotToSimd)
1483     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1485       Записывает в OutData[i] значение InData[i] * InData[i]
```

<a id="sym-1551120"></a>

## Audio::ArraySquareInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1491 · function

```
void Audio::ArraySquareInPlace(TArrayView<float> InValues)
```

AST · строки 1491–1527

```
1493 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySquareInPlace)
1494 Объявляет — const int32 Num = InValues.Num();
1496 Объявляет — float* InData = InValues.GetData();
1498 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1500   Ветка препроцессора — #if INTEL_ISPC
1501     Вызывает ispc::ArraySquareInPlace(InData, Num)
1504 Иначе
1506   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1507   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1509   Если (NumToSimd)
1511     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1513       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InData[i]);
1514       Записывает в VectorData значение VectorMultiply(VectorData, VectorData)
1515       Вызывает VectorStore(VectorData, &InData[i])
1519   Если (NumNotToSimd)
1521     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1523       Записывает в InData[i] значение InData[i] * InData[i]
```

<a id="sym-1551121"></a>

## Audio::ArraySqrtInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1529 · function

```
void Audio::ArraySqrtInPlace(TArrayView<float> InValues)
```

AST · строки 1529–1549

```
1531 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySqrtInPlace)
1533 Объявляет — const int32 Num = InValues.Num();
1534 Объявляет — float* InValuesData = InValues.GetData();
1536 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1538   Ветка препроцессора — #if INTEL_ISPC
1539     Вызывает ispc::ArraySqrtInPlace(InValuesData, Num)
1542 Иначе
1544   Цикл — for (int32 i = 0; i < Num; i++)
1546     Записывает в InValues[i] значение FMath::Sqrt(InValues[i])
```

<a id="sym-1551122"></a>

## Audio::ArrayComplexConjugate

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1551 · function

```
void Audio::ArrayComplexConjugate(TArrayView<const float> InValues,TArrayView<float> OutValues)
```

AST · строки 1551–1597

```
1553 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayComplexConjugate)
1555 Вызывает check(OutValues.Num() == InValues.Num())
1556 Вызывает check((InValues.Num() % 2) == 0)
1558 Объявляет — int32 Num = InValues.Num();
1560 Объявляет — const float* InData = InValues.GetData();
1561 Объявляет — float* OutData = OutValues.GetData();
1563 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1565   Ветка препроцессора — #if INTEL_ISPC
1566     Вызывает ispc::ArrayComplexConjugate(InData, OutData, Num)
1569 Иначе
1571   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1572   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1574   Объявляет — const VectorRegister4Float ConjugateMult = MakeVectorRegister(1.f, -1.f, 1.f, -1.f);
1576   Если (NumToSimd)
1578     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1580       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InData[i]);
1582       Записывает в VectorData значение VectorMultiply(VectorData, ConjugateMult)
1584       Вызывает VectorStore(VectorData, &OutData[i])
1588   Если (NumNotToSimd)
1590     Цикл — for (int32 i = NumToSimd; i < Num; i += 2)
1592       Записывает в OutData[i] значение InData[i]
1593       Записывает в OutData[i + 1] значение -InData[i + 1]
```

<a id="sym-1551123"></a>

## Audio::ArrayComplexConjugateInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1599 · function

```
void Audio::ArrayComplexConjugateInPlace(TArrayView<float> InValues)
```

AST · строки 1599–1645

```
1601 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayComplexConjugateInPlace)
1603 Вызывает check((InValues.Num() % 2) == 0)
1605 Объявляет — int32 Num = InValues.Num();
1607 Объявляет — float* InData = InValues.GetData();
1609 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1611   Ветка препроцессора — #if INTEL_ISPC
1612     Вызывает ispc::ArrayComplexConjugateInPlace(InData, Num)
1615 Иначе
1617   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1618   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1620   Объявляет — const VectorRegister4Float ConjugateMult = MakeVectorRegister(1.f, -1.f, 1.f, -1.f);
1622   Если (NumToSimd)
1624     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1626       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InData[i]);
1628       Записывает в VectorData значение VectorMultiply(VectorData, ConjugateMult)
1630       Вызывает VectorStore(VectorData, &InData[i])
1634   Если (NumNotToSimd)
1636     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1638       Если ((i % 2) == 1)
1640         Обновляет InData[i] операцией *= с -1.f
```

<a id="sym-1551124"></a>

## Audio::ArrayMagnitudeToDecibelInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1647 · function

```
void Audio::ArrayMagnitudeToDecibelInPlace(TArrayView<float> InValues,float InMinimumDb)
```

AST · строки 1647–1694

```
1649 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMagnitudeToDecibelInPlace)
1651 Объявляет — const int32 Num = InValues.Num();
1652 Объявляет — float* InValuesData = InValues.GetData();
1654 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1656   Ветка препроцессора — #if INTEL_ISPC
1657     Вызывает ispc::ArrayMagnitudeToDecibelInPlace(InValuesData, InMinimumDb, Num)
1660 Иначе
1662   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1663   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1665   Объявляет — const float Scale = 20.f / MathIntrinsics::Loge10;
1666   Объявляет — const float Minimum = FMath::Exp(InMinimumDb * MathIntrinsics::Loge10 / 20.f);
1668   Объявляет — const VectorRegister4Float VectorScale = VectorSetFloat1(Scale);
1669   Объявляет — const VectorRegister4Float VectorMinimum = VectorSetFloat1(Minimum);
1671   Если (NumToSimd)
1673     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1675       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InValuesData[i]);
1677       Записывает в VectorData значение VectorMax(VectorData, VectorMinimum)
1678       Записывает в VectorData значение VectorLog(VectorData)
1679       Записывает в VectorData значение VectorMultiply(VectorData, VectorScale)
1681       Вызывает VectorStore(VectorData, &InValuesData[i])
1685   Если (NumNotToSimd)
1687     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1689       Записывает в InValuesData[i] значение FMath::Max(InValuesData[i], Minimum)
1690       Записывает в InValuesData[i] значение 20.f * FMath::Loge(InValuesData[i]) / MathIntrinsics::Loge10
```

<a id="sym-1551125"></a>

## Audio::ArrayPowerToDecibelInPlace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1696 · function

```
void Audio::ArrayPowerToDecibelInPlace(TArrayView<float> InValues,float InMinimumDb)
```

AST · строки 1696–1743

```
1698 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayPowerToDecibelInPlace)
1700 Объявляет — const int32 Num = InValues.Num();
1701 Объявляет — float* InValuesData = InValues.GetData();
1703 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1705   Ветка препроцессора — #if INTEL_ISPC
1706     Вызывает ispc::ArrayPowerToDecibelInPlace(InValuesData, InMinimumDb, Num)
1709 Иначе
1711   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1712   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1714   Объявляет — const float Scale = 10.f / MathIntrinsics::Loge10;
1715   Объявляет — const float Minimum = FMath::Exp(InMinimumDb * MathIntrinsics::Loge10 / 10.f);
1717   Объявляет — const VectorRegister4Float VectorMinimum = VectorSetFloat1(Minimum);
1718   Объявляет — const VectorRegister4Float VectorScale = VectorSetFloat1(Scale);
1720   Если (NumToSimd)
1722     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1724       Объявляет — VectorRegister4Float VectorData = VectorLoad(&InValuesData[i]);
1726       Записывает в VectorData значение VectorMax(VectorData, VectorMinimum)
1727       Записывает в VectorData значение VectorLog(VectorData)
1728       Записывает в VectorData значение VectorMultiply(VectorData, VectorScale)
1730       Вызывает VectorStore(VectorData, &InValuesData[i])
1734   Если (NumNotToSimd)
1736     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1738       Записывает в InValuesData[i] значение FMath::Max(InValuesData[i], Minimum)
1739       Записывает в InValuesData[i] значение 10.f * FMath::Loge(InValuesData[i]) / MathIntrinsics::Loge10
```

<a id="sym-1551126"></a>

## Audio::ArrayComplexToPower

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1745 · function

```
void Audio::ArrayComplexToPower(TArrayView<const float> InComplexValues,TArrayView<float> OutPowerValues)
```

AST · строки 1745–1800

```
1747 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayComplexToPower)
1749 Вызывает check((InComplexValues.Num() % 2) == 0)
1750 Вызывает check(InComplexValues.Num() == (OutPowerValues.Num() * 2))
1752 Объявляет — const int32 NumOut = OutPowerValues.Num();
1754 Объявляет — const float* InComplexData = InComplexValues.GetData();
1755 Объявляет — float* OutPowerData = OutPowerValues.GetData();
1757 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1759   Ветка препроцессора — #if INTEL_ISPC
1760     Вызывает ispc::ArrayComplexToPowerInterleaved(InComplexData, OutPowerData, NumOut)
1763 Иначе
1765   Объявляет — const int32 NumToSimd = NumOut & MathIntrinsics::SimdMask;
1766   Объявляет — const int32 NumNotToSimd = NumOut & MathIntrinsics::NotSimdMask;
1768   Если (NumToSimd)
1770     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1772       Объявляет — VectorRegister4Float VectorComplex1 = VectorLoad(&InComplexData[2 * i]);
1773       Объявляет — VectorRegister4Float VectorSquared1 = VectorMultiply(VectorComplex1, VectorComplex1);
1775       Объявляет — VectorRegister4Float VectorComplex2 = VectorLoad(&InComplexData[(2 * i) + 4]);
1776       Объявляет — VectorRegister4Float VectorSquared2 = VectorMultiply(VectorComplex2, VectorComplex2);
1778       Объявляет — VectorRegister4Float VectorSquareReal = VectorShuffle(VectorSquared1, VectorSquared2, 0, 2, 0, 2);
1779       Объявляет — VectorRegister4Float VectorSquareImag = VectorShuffle(VectorSquared1, VectorSquared2, 1, 3, 1, 3);
1781       Объявляет — VectorRegister4Float VectorOut = VectorAdd(VectorSquareReal, VectorSquareImag);
1783       Вызывает VectorStore(VectorOut, &OutPowerData[i])
1787   Если (NumNotToSimd)
1789     Цикл — for (int32 i = NumToSimd; i < NumOut; i++)
1791       Объявляет — int32 ComplexPos = 2 * i;
1793       Объявляет — float RealValue = InComplexData[ComplexPos];
1794       Объявляет — float ImagValue = InComplexData[ComplexPos + 1];
1796       Записывает в OutPowerData[i] значение (RealValue * RealValue) + (ImagValue * ImagValue)
```

<a id="sym-1551127"></a>

## Audio::ArrayComplexToPower

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1802 · function

```
void Audio::ArrayComplexToPower(TArrayView<const float> InRealSamples,TArrayView<const float> InImaginarySamples,TArrayView<float> OutPowerSamples)
```

AST · строки 1802–1846

```
1804 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayComplexToPower)
1806 Вызывает checkf(InRealSamples.Num() == InImaginarySamples.Num(), TEXT("Input buffers must have equal number of elements"))
1808 Объявляет — const int32 Num = InRealSamples.Num();
1810 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1812   Ветка препроцессора — #if INTEL_ISPC
1813     Вызывает ispc::ArrayComplexToPower(InRealSamples.GetData(), InImaginarySamples.GetData(), OutPowerSamples.GetData(), Num)
1816 Иначе
1818   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1819   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1821   Если (NumToSimd)
1823     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1825       Объявляет — VectorRegister4Float VInReal = VectorLoad(&InRealSamples[i]);
1826       Объявляет — VectorRegister4Float VInRealSquared = VectorMultiply(VInReal, VInReal);
1828       Объявляет — VectorRegister4Float VInImag = VectorLoad(&InImaginarySamples[i]);
1829       Объявляет — VectorRegister4Float VOut = VectorMultiplyAdd(VInImag, VInImag, VInRealSquared);
1831       Вызывает VectorStore(VOut, &OutPowerSamples[i])
1835   Если (NumNotToSimd)
1837     Цикл — for (int32 i = NumToSimd; i < Num; ++i)
1839       Объявляет — const float InRealSquared = InRealSamples[i] * InRealSamples[i];
1840       Объявляет — const float InImagSquared = InImaginarySamples[i] * InImaginarySamples[i];
1842       Записывает в OutPowerSamples[i] значение InRealSquared + InImagSquared
```

<a id="sym-1551128"></a>

## Audio::ArrayUnderflowClamp

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1849 · function

```
void Audio::ArrayUnderflowClamp(TArrayView<float> InOutValues)
```

AST · строки 1849–1900

```
1851 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayUnderflowClamp)
1853 Объявляет — int32 Num = InOutValues.Num();
1854 Объявляет — float* InOutData = InOutValues.GetData();
1856 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1858   Ветка препроцессора — #if INTEL_ISPC
1859     Вызывает ispc::ArrayUnderflowClamp(InOutData, Num)
1862 Иначе
1864   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1865   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1867   Объявляет — const VectorRegister4Float VFMIN = MakeVectorRegister(FLT_MIN, FLT_MIN, FLT_MIN, FLT_MIN);
1868   Объявляет — const VectorRegister4Float VNFMIN = MakeVectorRegister(-FLT_MIN, -FLT_MIN, -FLT_MIN, -FLT_MIN);
1870   Если (NumToSimd)
1872     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1874       Объявляет — VectorRegister4Float VInOut = VectorLoad(&InOutData[i]);
1877       Объявляет — VectorRegister4Float Mask = VectorBitwiseAnd(VectorCompareGT(VInOut, VNFMIN), VectorCompareLT(VInOut, VFMIN));
1880       Записывает в VInOut значение VectorSelect(Mask, GlobalVectorConstants::FloatZero, VInOut)
1881       Вызывает VectorStore(VInOut, &InOutData[i])
1885   Если (NumNotToSimd)
1887     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1889       Объявляет — float InOut = InOutData[i];
1892       Объявляет — const bool Mask = (InOut > -FLT_MIN) && (InOut < FLT_MIN);
1895       Записывает в InOut значение Mask ? 0.0f : InOut
1896       Записывает в InOutData[i] значение InOut
```

<a id="sym-1551129"></a>

## Audio::ArrayRangeClamp

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1903 · function

```
void Audio::ArrayRangeClamp(TArrayView<float> InOutBuffer,float InMinValue,float InMaxValue)
```

AST · строки 1903–1950

```
1905 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayRangeClamp)
1907 Объявляет — int32 Num = InOutBuffer.Num();
1908 Объявляет — float* InOutData = InOutBuffer.GetData();
1910 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1912   Ветка препроцессора — #if INTEL_ISPC
1913     Вызывает ispc::ArrayRangeClamp(InOutData, Num, InMinValue, InMaxValue)
1916 Иначе
1918   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1919   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1921   Объявляет — const VectorRegister4Float VMinVal = MakeVectorRegister(InMinValue, InMinValue, InMinValue, InMinValue);
1922   Объявляет — const VectorRegister4Float VMaxVal = MakeVectorRegister(InMaxValue, InMaxValue, InMaxValue, InMaxValue);
1924   Если (NumToSimd)
1926     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1928       Объявляет — VectorRegister4Float VInOut = VectorLoad(&InOutData[i]);
1931       Объявляет — VectorRegister4Float MinMask = VectorCompareLT(VInOut, VMinVal);
1932       Объявляет — VectorRegister4Float MaxMask = VectorCompareGT(VInOut, VMaxVal);
1935       Записывает в VInOut значение VectorSelect(MinMask, VMinVal, VInOut)
1936       Записывает в VInOut значение VectorSelect(MaxMask, VMaxVal, VInOut)
1938       Вызывает VectorStore(VInOut, &InOutData[i])
1942   Если (NumNotToSimd)
1944     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1946       Записывает в InOutData[i] значение FMath::Clamp(InOutData[i], InMinValue, InMaxValue)
```

<a id="sym-1551130"></a>

## Audio::ArraySetToConstantInplace

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1952 · function

```
void Audio::ArraySetToConstantInplace(TArrayView<float> InOutBuffer,float InConstant)
```

AST · строки 1952–1988

```
1954 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArraySetToConstantInplace)
1956 Объявляет — int32 Num = InOutBuffer.Num();
1957 Объявляет — float* InOutData = InOutBuffer.GetData();
1959 Если (bAudio_FloatArrayMath_ISPC_Enabled)
1961   Ветка препроцессора — #if INTEL_ISPC
1962     Вызывает ispc::ArraySetToConstantInplace(InOutData, Num, InConstant)
1965 Иначе
1967   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
1968   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
1970   Объявляет — const VectorRegister4Float Constant = VectorLoadFloat1(&InConstant);
1972   Если (NumToSimd)
1974     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1976       Вызывает VectorStore(Constant, &InOutData[i])
1980   Если (NumNotToSimd)
1982     Цикл — for (int32 i = NumToSimd; i < Num; i++)
1984       Записывает в InOutData[i] значение InConstant
```

<a id="sym-1551131"></a>

## Audio::ArrayWeightedSum

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 1991 · function

```
void Audio::ArrayWeightedSum(TArrayView<const float> InBuffer1,float InGain1,TArrayView<const float> InBuffer2,float InGain2,TArrayView<float> OutBuffer)
```

AST · строки 1991–2040

```
1993 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayWeightedSum)
1995 Вызывает checkf(InBuffer1.Num() == InBuffer2.Num(), TEXT("Buffers must be equal length"))
1997 Объявляет — int32 Num = InBuffer1.Num();
1998 Объявляет — const float* InData1 = InBuffer1.GetData();
1999 Объявляет — const float* InData2 = InBuffer2.GetData();
2000 Объявляет — float* OutData = OutBuffer.GetData();
2002 Если (bAudio_FloatArrayMath_ISPC_Enabled)
2004   Ветка препроцессора — #if INTEL_ISPC
2005     Вызывает ispc::ArrayWeightedSumTwoGain(InData1, InGain1, InData2, InGain2, OutData, Num)
2008 Иначе
2010   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
2011   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
2013   Если (NumToSimd)
2015     Объявляет — VectorRegister4Float Gain1Vector = VectorLoadFloat1(&InGain1);
2016     Объявляет — VectorRegister4Float Gain2Vector = VectorLoadFloat1(&InGain2);
2018     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2021       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InData1[i]);
2024       Объявляет — VectorRegister4Float Input2 = VectorLoad(&InData2[i]);
2025       Объявляет — VectorRegister4Float Weighted2 = VectorMultiply(Input2, Gain2Vector);
2027       Объявляет — VectorRegister4Float Output = VectorMultiplyAdd(Input1, Gain1Vector, Weighted2);
2028       Вызывает VectorStore(Output, &OutData[i])
2032   Если (NumNotToSimd)
2034     Цикл — for (int32 i = NumToSimd; i < Num; i++)
2036       Записывает в OutData[i] значение (InData1[i] * InGain1) + (InData2[i] * InGain2)
```

<a id="sym-1551132"></a>

## Audio::ArrayWeightedSum

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2043 · function

```
void Audio::ArrayWeightedSum(TArrayView<const float> InBuffer1,float InGain1,TArrayView<const float> InBuffer2,TArrayView<float> OutBuffer)
```

AST · строки 2043–2086

```
2045 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayWeightedSum)
2046 Вызывает checkf(InBuffer1.Num() == InBuffer2.Num() && InBuffer1.Num() == OutBuffer.Num(), TEXT("Buffers must be equal length"))
2048 Объявляет — int32 Num = InBuffer1.Num();
2049 Объявляет — const float* InData1 = InBuffer1.GetData();
2050 Объявляет — const float* InData2 = InBuffer2.GetData();
2051 Объявляет — float* OutData = OutBuffer.GetData();
2053 Если (bAudio_FloatArrayMath_ISPC_Enabled)
2055   Ветка препроцессора — #if INTEL_ISPC
2056     Вызывает ispc::ArrayWeightedSumOneGain(InData1, InGain1, InData2, OutData, Num)
2059 Иначе
2061   Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
2062   Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
2064   Если (NumToSimd)
2066     Объявляет — VectorRegister4Float Gain1Vector = VectorLoadFloat1(&InGain1);
2068     Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2071       Объявляет — VectorRegister4Float Input1 = VectorLoad(&InData1[i]);
2072       Объявляет — VectorRegister4Float Input2 = VectorLoad(&InData2[i]);
2073       Объявляет — VectorRegister4Float Output = VectorMultiplyAdd(Input1, Gain1Vector, Input2);
2074       Вызывает VectorStore(Output, &OutData[i])
2078   Если (NumNotToSimd)
2080     Цикл — for (int32 i = NumToSimd; i < Num; i++)
2082       Записывает в OutData[i] значение (InData1[i] * InGain1) + InData2[i]
```

<a id="sym-1551133"></a>

## Audio::ArrayFade

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2088 · function

```
void Audio::ArrayFade(TArrayView<float> InOutBuffer,const float StartValue,const float EndValue)
```

AST · строки 2088–2152

```
2090 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFade)
2092 Объявляет — int32 Num = InOutBuffer.Num();
2093 Объявляет — float* OutFloatBuffer = InOutBuffer.GetData();
2095 Если (FMath::IsNearlyEqual(StartValue, EndValue))
2098   Если (StartValue == 0.0f)
2100     Вызывает FMemory::Memset(OutFloatBuffer, 0, sizeof(float) * Num)
2102   Иначе
2104     Вызывает ArrayMultiplyByConstantInPlace(InOutBuffer, StartValue)
2107 Иначе
2109   Если (bAudio_FloatArrayMath_ISPC_Enabled)
2111     Ветка препроцессора — #if INTEL_ISPC
2112       Вызывает ispc::ArrayFade(OutFloatBuffer, Num, StartValue, EndValue)
2115   Иначе
2117     Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
2118     Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
2120     Объявляет — const float DeltaValue = ((EndValue - StartValue) / Num);
2122     Если (NumToSimd)
2124       Объявляет — constexpr VectorRegister4Float VectorFour = MakeVectorRegisterFloatConstant(4.f, 4.f, 4.f, 4.f);
2125       Объявляет — VectorRegister4Float Accumulator = MakeVectorRegisterFloat(0.f, 1.f, 2.f, 3.f);
2126       Объявляет — VectorRegister4Float Delta = VectorLoadFloat1(&DeltaValue);
2127       Объявляет — VectorRegister4Float Start = VectorLoadFloat1(&StartValue);
2129       Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2131         Объявляет — VectorRegister4Float Output = VectorLoad(&OutFloatBuffer[i]);
2132         Объявляет — VectorRegister4Float Gain = VectorMultiplyAdd(Accumulator, Delta, Start);
2133         Записывает в Output значение VectorMultiply(Output, Gain)
2134         Записывает в Accumulator значение VectorAdd(Accumulator, VectorFour)
2135         Вызывает VectorStore(Output, &OutFloatBuffer[i])
2139     Если (NumNotToSimd)
2141       Объявляет — float Gain = (NumToSimd * DeltaValue) + StartValue;
2144       Цикл — for (int32 i = NumToSimd; i < Num; ++i)
2146         Записывает в OutFloatBuffer[i] значение OutFloatBuffer[i] * Gain
2147         Обновляет Gain операцией += с DeltaValue
```

<a id="sym-1551134"></a>

## Audio::ArrayFade

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2154 · function

```
void Audio::ArrayFade(TArrayView<const float> InBuffer,const float InStartValue,const float InEndValue,TArrayView<float> OutBuffer)
```

AST · строки 2154–2226

```
2156 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFade)
2158 Объявляет — const int32 Num = InBuffer.Num();
2159 Вызывает check(Num <= OutBuffer.Num())
2161 Объявляет — const float* InFloatBuffer = InBuffer.GetData();
2162 Объявляет — float* OutFloatBuffer = OutBuffer.GetData();
2165 Если (FMath::IsNearlyEqual(InStartValue, InEndValue))
2167   Если (InStartValue == 0.0f)
2170     Вызывает FMemory::Memset(OutFloatBuffer, 0, sizeof(float) * Num)
2172   Иначе
2175     Вызывает ArrayMultiplyByConstant(InBuffer, InStartValue, OutBuffer)
2178   Завершает вызов без значения
2182 Ветка препроцессора — #if INTEL_ISPC
2183   Если (bAudio_FloatArrayMath_ISPC_Enabled)
2185     Вызывает ispc::ArrayFade2(InFloatBuffer, Num, InStartValue, InEndValue, OutFloatBuffer)
2186     Завершает вызов без значения
2192 Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
2193 Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
2195 Объявляет — const float DeltaValue = ((InEndValue - InStartValue) / Num);
2197 Если (NumToSimd)
2199   Объявляет — constexpr VectorRegister4Float VectorFour = MakeVectorRegisterFloatConstant(4.f, 4.f, 4.f, 4.f);
2200   Объявляет — VectorRegister4Float Accumulator = MakeVectorRegisterFloat(0.f, 1.f, 2.f, 3.f);
2201   Объявляет — VectorRegister4Float Delta = VectorLoadFloat1(&DeltaValue);
2202   Объявляет — VectorRegister4Float Start = VectorLoadFloat1(&InStartValue);
2204   Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2206     Объявляет — VectorRegister4Float Gain = VectorMultiplyAdd(Accumulator, Delta, Start);
2207     Объявляет — VectorRegister4Float Input = VectorLoad(&InFloatBuffer[i]);
2208     Объявляет — VectorRegister4Float Output = VectorMultiply(Input, Gain);
2210     Записывает в Accumulator значение VectorAdd(Accumulator, VectorFour)
2211     Вызывает VectorStore(Output, &OutFloatBuffer[i])
2215 Если (NumNotToSimd)
2217   Объявляет — float Gain = (NumToSimd * DeltaValue) + InStartValue;
2220   Цикл — for (int32 i = NumToSimd; i < Num; ++i)
2222     Записывает в OutFloatBuffer[i] значение InFloatBuffer[i] * Gain
2223     Обновляет Gain операцией += с DeltaValue
```

<a id="sym-1551135"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2228 · function

```
void Audio::ArrayMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo,const float Gain)
```

AST · строки 2228–2266

```
2230 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMixIn)
2232 Вызывает checkf(InFloatBuffer.Num() == BufferToSumTo.Num(), TEXT("Buffers must be equal size"))
2234 Объявляет — int32 Num = InFloatBuffer.Num();
2235 Объявляет — const float* InData = InFloatBuffer.GetData();
2236 Объявляет — float* InOutData = BufferToSumTo.GetData();
2238 Если (bAudio_FloatArrayMath_ISPC_Enabled)
2240   Ветка препроцессора — #if INTEL_ISPC
2241     Вызывает ispc::ArrayMixInWithGain(InData, InOutData, Num, Gain)
2244 Иначе
2246   Объявляет — VectorRegister4Float GainVector = VectorLoadFloat1(&Gain);
2247   Объявляет — int32 i = 0;
2248   Объявляет — const int32 SimdNum = Num & MathIntrinsics::Simd16Mask;
2249   Цикл — for (; i < SimdNum; i += 16)
2252     Объявляет — VectorRegister4x4Float Input = VectorLoad16(&InData[i]);
2253     Объявляет — VectorRegister4x4Float Output = VectorLoad16(&InOutData[i]);
2254     Записывает в Output.val[0] значение VectorMultiplyAdd(Input.val[0], GainVector, Output.val[0])
2255     Записывает в Output.val[1] значение VectorMultiplyAdd(Input.val[1], GainVector, Output.val[1])
2256     Записывает в Output.val[2] значение VectorMultiplyAdd(Input.val[2], GainVector, Output.val[2])
2257     Записывает в Output.val[3] значение VectorMultiplyAdd(Input.val[3], GainVector, Output.val[3])
2258     Вызывает VectorStore16(Output, &InOutData[i])
2261   Цикл — for (; i < Num; ++i)
2263     Обновляет InOutData[i] операцией += с InData[i] * Gain
```

<a id="sym-1551136"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2268 · function

```
void Audio::ArrayMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo)
```

AST · строки 2268–2305

```
2270 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMixIn)
2272 Вызывает checkf(InFloatBuffer.Num() == BufferToSumTo.Num(), TEXT("Buffers must be equal size"))
2274 Объявляет — int32 Num = InFloatBuffer.Num();
2275 Объявляет — const float* InData = InFloatBuffer.GetData();
2276 Объявляет — float* InOutData = BufferToSumTo.GetData();
2278 Если (bAudio_FloatArrayMath_ISPC_Enabled)
2280   Ветка препроцессора — #if INTEL_ISPC
2281     Вызывает ispc::ArrayMixIn(InData, InOutData, Num)
2284 Иначе
2286   Объявляет — int32 i = 0;
2287   Объявляет — const int32 SimdNum = Num & MathIntrinsics::Simd16Mask;
2288   Цикл — for (; i < SimdNum; i += 16)
2291     Объявляет — VectorRegister4x4Float Input = VectorLoad16(&InData[i]);
2292     Объявляет — VectorRegister4x4Float Output = VectorLoad16(&InOutData[i]);
2293     Записывает в Output.val[0] значение VectorAdd(Input.val[0], Output.val[0])
2294     Записывает в Output.val[1] значение VectorAdd(Input.val[1], Output.val[1])
2295     Записывает в Output.val[2] значение VectorAdd(Input.val[2], Output.val[2])
2296     Записывает в Output.val[3] значение VectorAdd(Input.val[3], Output.val[3])
2297     Вызывает VectorStore16(Output, &InOutData[i])
2300   Цикл — for (; i < Num; ++i)
2302     Обновляет InOutData[i] операцией += с InData[i]
```

<a id="sym-1551137"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2307 · function

```
void Audio::ArrayMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo,const float StartGain,const float EndGain)
```

AST · строки 2307–2373

```
2309 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMixIn)
2311 Вызывает checkf(InFloatBuffer.Num() == BufferToSumTo.Num(), TEXT("Buffers must be equal size"))
2313 Объявляет — int32 Num = InFloatBuffer.Num();
2315 Если (FMath::IsNearlyEqual(StartGain, EndGain))
2318   Если (StartGain == 0.0f)
2320     Завершает вызов без значения
2322   Иначе
2324     Вызывает ArrayMixIn(InFloatBuffer, BufferToSumTo, StartGain)
2327 Иначе
2329   Если (bAudio_FloatArrayMath_ISPC_Enabled)
2331     Ветка препроцессора — #if INTEL_ISPC
2332       Вызывает ispc::ArrayMixInWithDelta(InFloatBuffer.GetData(), BufferToSumTo.GetData(), Num, StartGain, EndGain)
2335   Иначе
2337     Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
2338     Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
2340     Объявляет — const float DeltaValue = ((EndGain - StartGain) / Num);
2342     Если (NumToSimd)
2344       Объявляет — constexpr VectorRegister4Float VectorFour = MakeVectorRegisterFloatConstant(4.f, 4.f, 4.f, 4.f);
2345       Объявляет — VectorRegister4Float Accumulator = MakeVectorRegisterFloat(0.f, 1.f, 2.f, 3.f);
2347       Объявляет — VectorRegister4Float Start = VectorLoadFloat1(&StartGain);
2348       Объявляет — VectorRegister4Float Delta = VectorLoadFloat1(&DeltaValue);
2350       Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2352         Объявляет — VectorRegister4Float Input = VectorLoad(&InFloatBuffer[i]);
2353         Объявляет — VectorRegister4Float Output = VectorLoad(&BufferToSumTo[i]);
2354         Объявляет — VectorRegister4Float Gain = VectorMultiplyAdd(Accumulator, Delta, Start);
2355         Записывает в Output значение VectorMultiplyAdd(Input, Gain, Output)
2356         Записывает в Accumulator значение VectorAdd(Accumulator, VectorFour)
2357         Вызывает VectorStore(Output, &BufferToSumTo[i])
2361     Если (NumNotToSimd)
2363       Объявляет — float Gain = (NumToSimd * DeltaValue) + StartGain;
2365       Цикл — for (int32 i = NumToSimd; i < Num; ++i)
2367         Обновляет BufferToSumTo[i] операцией += с InFloatBuffer[i] * Gain
2368         Обновляет Gain операцией += с DeltaValue
```

<a id="sym-1551138"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2375 · function

```
void Audio::ArrayMixIn(TArrayView<const int16> InPcm16Buffer,TArrayView<float> BufferToSumTo,const float Gain)
```

AST · строки 2375–2417

```
2377 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayMixIn)
2379 Вызывает checkf(InPcm16Buffer.Num() == BufferToSumTo.Num(), TEXT("Buffers must be equal size"))
2381 Объявляет — const int32 Num = InPcm16Buffer.Num();
2383 Объявляет — const int32 NumToSimd = Num & MathIntrinsics::SimdMask;
2384 Объявляет — const int32 NumNotToSimd = Num & MathIntrinsics::NotSimdMask;
2386 Объявляет — const int16* InputPtr = InPcm16Buffer.GetData();
2387 Объявляет — float* OutPtr = BufferToSumTo.GetData();
2389 Объявляет — const float ConversionValue = Gain / static_cast<float>(TNumericLimits<int16>::Max());
2391 Если (NumToSimd)
2393   Объявляет — const VectorRegister4Float ConversionVector = VectorSetFloat1(ConversionValue);
2394   Объявляет — AlignedFloat4 FloatArray(GlobalVectorConstants::FloatZero);
2396   Цикл — for (int32 i = 0; i < NumToSimd; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2398     Записывает в FloatArray[0] значение (float)InputPtr[i]
2399     Записывает в FloatArray[1] значение (float)InputPtr[i + 1]
2400     Записывает в FloatArray[2] значение (float)InputPtr[i + 2]
2401     Записывает в FloatArray[3] значение (float)InputPtr[i + 3]
2403     Объявляет — const VectorRegister4Float InVector = FloatArray.ToVectorRegister();
2404     Объявляет — const VectorRegister4Float OutData = VectorLoad(&OutPtr[i]);
2405     Объявляет — const VectorRegister4Float ScaledVector = VectorMultiplyAdd(InVector, ConversionVector, OutData);
2406     Вызывает VectorStore(ScaledVector, &OutPtr[i])
2410 Если (NumNotToSimd)
2412   Цикл — for (int32 i = NumToSimd; i < Num; i++)
2414     Обновляет OutPtr[i] операцией += с (float)InputPtr[i] * ConversionValue
```

<a id="sym-1551139"></a>

## Audio::ArrayFilterAndMixIn

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2419 · function

```
void Audio::ArrayFilterAndMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo,const float Gain,const int32 InNumChannels,bool bEnableLPF,float InLpfCutoff,bool bEnableHPF,float InHpfCutoff,FInterpolatedLPF & InLpf,FInterpolatedHPF & InHpf,FAlignedFloatBuffer & ScratchBuffer)
```

AST · строки 2419–2469

```
2421 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFilterAndMixIn)
2423 Если (!ensureMsgf(InFloatBuffer.Num() == BufferToSumTo.Num(), TEXT("ArrayFilterAndMixIn: input (%d) and output (%d) buffers must be equal size"), InFloatBuffer.Num(), BufferToSumTo.Num()))
2425   Завершает вызов без значения
2428 Если (!ensureMsgf(InNumChannels > 0, TEXT("ArrayFilterAndMixIn: InNumChannels must be > 0")))
2430   Завершает вызов без значения
2432 Вызывает checkf(InNumChannels <= 1 || InFloatBuffer.Num() % InNumChannels == 0, TEXT("NumSamples must be frame-aligned (multiple of InNumChannels)"))
2434 Объявляет — const int32 NumSamples = InFloatBuffer.Num();
2436 Объявляет — const bool bBypassLPF = !bEnableLPF;
2437 Объявляет — const bool bBypassHPF = !bEnableHPF;
2439 Если (bBypassLPF && bBypassHPF)
2441   Вызывает ArrayMixIn(InFloatBuffer, BufferToSumTo, Gain)
2442   Завершает вызов без значения
2446 Вызывает ScratchBuffer.SetNumUninitialized(NumSamples)
2447 Вызывает FMemory::Memcpy(ScratchBuffer.GetData(), InFloatBuffer.GetData(), NumSamples * sizeof(float))
2452 Объявляет — const int32 NumFrames = NumSamples / FMath::Max(InNumChannels, 1);
2454 Если (!bBypassLPF)
2456   Вызывает InLpf.StartFrequencyInterpolation(InLpfCutoff, NumFrames)
2457   Вызывает InLpf.ProcessBufferInPlace(ScratchBuffer.GetData(), NumSamples)
2458   Вызывает InLpf.StopFrequencyInterpolation()
2461 Если (!bBypassHPF)
2463   Вызывает InHpf.StartFrequencyInterpolation(InHpfCutoff, NumFrames)
2464   Вызывает InHpf.ProcessBufferInPlace(ScratchBuffer.GetData(), NumSamples)
2465   Вызывает InHpf.StopFrequencyInterpolation()
2468 Вызывает ArrayMixIn(ScratchBuffer, BufferToSumTo, Gain)
```

<a id="sym-1551140"></a>

## Audio::ArrayFloatToPcm16

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2471 · function

```
void Audio::ArrayFloatToPcm16(TArrayView<const float> InView,TArrayView<int16> OutView)
```

AST · строки 2471–2527

```
2473 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFloatToPcm16)
2475 Вызывает check(OutView.Num() >= InView.Num())
2477 Объявляет — const int32 Num = InView.Num();
2479 Объявляет — const float* InputPtr = InView.GetData();
2480 Объявляет — int16* OutPtr = OutView.GetData();
2482 Если (bAudio_FloatArrayMath_ISPC_Enabled)
2484   Ветка препроцессора — #if INTEL_ISPC
2485     Вызывает ispc::ArrayFloatToPcm16(InputPtr, OutPtr, Num)
2488 Иначе
2490   Объявляет — constexpr float ConversionValue = static_cast<float>(TNumericLimits<int16>::Max());
2491   Объявляет — const VectorRegister4Float Multiplier = VectorSetFloat1(ConversionValue);
2492   Объявляет — int32 i = 0;
2493   Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
2494     Объявляет — const int32 SimdNum = Num & MathIntrinsics::Simd8Mask;
2495     Цикл — for (; i < SimdNum; i += 8)
2497       Объявляет — const float32x4x2_t InVector = vld1q_f32_x2(&InputPtr[i]);
2498       Объявляет — const VectorRegister4Float ScaledVector1 = VectorMultiply(InVector.val[0], Multiplier);
2499       Объявляет — const VectorRegister4Float ScaledVector2 = VectorMultiply(InVector.val[1], Multiplier);
2500       Объявляет — const VectorRegister4Int IntVector1 = VectorFloatToInt(ScaledVector1);
2501       Объявляет — const VectorRegister4Int IntVector2 = VectorFloatToInt(ScaledVector2);
2502       Объявляет — const int16x8_t Result = vmovn_high_s32(vmovn_u32(IntVector1), IntVector2);
2503       Вызывает vst1q_s16(&OutPtr[i], Result)
2505     Ветка препроцессора — #else
2506       Объявляет — const int32 SimdNum = Num & MathIntrinsics::SimdMask;
2507       Цикл — for (; i < SimdNum; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2509         Объявляет — const VectorRegister4Float InVector = VectorLoad(&InputPtr[i]);
2510         Объявляет — const VectorRegister4Float ScaledVector = VectorMultiply(InVector, Multiplier);
2511         Объявляет — const VectorRegister4Int IntVector = VectorFloatToInt(ScaledVector);
2513         Объявляет — const AlignedFloat4 ScaledFloatArray(ScaledVector);
2515         Записывает в OutPtr[i + 0] значение (int16)ScaledFloatArray[0]
2516         Записывает в OutPtr[i + 1] значение (int16)ScaledFloatArray[1]
2517         Записывает в OutPtr[i + 2] значение (int16)ScaledFloatArray[2]
2518         Записывает в OutPtr[i + 3] значение (int16)ScaledFloatArray[3]
2522   Цикл — for (; i < Num; i++)
2524     Записывает в OutPtr[i] значение (int16)(InputPtr[i] * ConversionValue)
```

<a id="sym-1551141"></a>

## Audio::ArrayPcm16ToFloat

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2529 · function

```
void Audio::ArrayPcm16ToFloat(TArrayView<const int16> InView,TArrayView<float> OutView)
```

AST · строки 2529–2586

```
2531 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayPcm16ToFloat)
2533 Вызывает check(OutView.Num() >= InView.Num())
2535 Объявляет — const int32 Num = InView.Num();
2537 Объявляет — const int16* InputPtr = InView.GetData();
2538 Объявляет — float* OutPtr = OutView.GetData();
2540 Если (bAudio_FloatArrayMath_ISPC_Enabled)
2542   Ветка препроцессора — #if INTEL_ISPC
2543     Вызывает ispc::ArrayPcm16ToFloat(InputPtr, OutPtr, Num)
2546 Иначе
2548   Объявляет — constexpr float ConversionValue = 1.f / static_cast<float>(TNumericLimits<int16>::Max());
2549   Объявляет — const VectorRegister4Float Multiplier = VectorSetFloat1(ConversionValue);
2551   Объявляет — int32 i = 0;
2552   Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
2553     Объявляет — const int32 SimdNum = Num & MathIntrinsics::Simd8Mask;
2554     Цикл — for (; i < SimdNum; i += 8)
2556       Объявляет — int16x8_t Data = vld1q_s16(&InputPtr[i]);
2557       Объявляет — int32x4_t VecA = vmovl_s16(vget_low_s16(Data));
2558       Объявляет — int32x4_t VecB = vmovl_high_s16(Data);
2559       Объявляет — float32x4x2_t FloatVec;
2560       Записывает в FloatVec.val[0] значение VectorMultiply(vcvtq_f32_s32(VecA), Multiplier)
2561       Записывает в FloatVec.val[1] значение VectorMultiply(vcvtq_f32_s32(VecB), Multiplier)
2562       Вызывает vst1q_f32_x2(&OutPtr[i], FloatVec)
2564     Ветка препроцессора — #else
2565       Объявляет — AlignedFloat4 FloatArray(GlobalVectorConstants::FloatZero);
2566       Объявляет — const int32 SimdNum = Num & MathIntrinsics::SimdMask;
2567       Цикл — for (; i < SimdNum; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2569         Записывает в FloatArray[0] значение (float)InputPtr[i]
2570         Записывает в FloatArray[1] значение (float)InputPtr[i + 1]
2571         Записывает в FloatArray[2] значение (float)InputPtr[i + 2]
2572         Записывает в FloatArray[3] значение (float)InputPtr[i + 3]
2574         Объявляет — const VectorRegister4Float InVector = FloatArray.ToVectorRegister();
2575         Объявляет — const VectorRegister4Float ScaledVector = VectorMultiply(InVector, Multiplier);
2577         Вызывает VectorStore(ScaledVector, &OutPtr[i])
2581   Цикл — for (; i < Num; i++)
2583     Записывает в OutPtr[i] значение (float)InputPtr[i] * ConversionValue
```

<a id="sym-1551142"></a>

## Audio::CreateByteMask

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2588 · function

```
int Audio::CreateByteMask(uint32 A,uint32 B,uint32 C,uint32 D)
```

AST · строки 2588–2591

```
2590 Возвращает A | (B << 8) | (C << 16) | (D << 24)
```

<a id="sym-1551143"></a>

## Audio::ArrayFloatToPcm24

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2593 · function

```
void Audio::ArrayFloatToPcm24(TArrayView<const float> InView,TArrayView<int8> OutView)
```

AST · строки 2593–2656

```
2595 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFloatToPcm24)
2597 Объявляет — const int32 Num = InView.Num();
2598 Объявляет — const float* InputPtr = InView.GetData();
2599 Объявляет — int8* OutPtr = OutView.GetData();
2601 Объявляет — int32 InIndex = 0;
2602 Объявляет — int32 OutIndex = 0;
2604 Объявляет — constexpr int32 SizeofPCM24 = 3;
2605 Объявляет — constexpr float ConversionValue = static_cast<float>(0x7fffff);
2607 Объявляет — constexpr int32 SimdIndexStride = (4 * SizeofPCM24);
2608 Вызывает check((OutView.Num() / SizeofPCM24) >= InView.Num())
2610 Объявляет — const VectorRegister4Float Multiplier = VectorSetFloat1(ConversionValue);
2614 Объявляет — const int32 ZeroFillMargin = 2;
2615 Объявляет — const int32 SimdNum = (Num - ZeroFillMargin) & MathIntrinsics::SimdMask;
2619 Объявляет — constexpr uint32 ZeroFill = 0x80;
2622 Объявляет — VectorRegister4Int Mask = MakeVectorRegisterInt( CreateByteMask(0, 1, 2, 4), CreateByteMask(5, 6, 8, 9), CreateByteMask(10, 12, 13, 14), CreateByteMask(ZeroFill, ZeroFill, ZeroFill, ZeroFill));
2628 Цикл — for (; InIndex < SimdNum; InIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2630   Объявляет — const VectorRegister4Float InVector = VectorLoad(&InputPtr[InIndex]);
2631   Объявляет — const VectorRegister4Float ScaledVector = VectorMultiply(InVector, Multiplier);
2632   Объявляет — const VectorRegister4Int IntVector = VectorFloatToInt(ScaledVector);
2634   Объявляет — const VectorRegister4Int OutVector = VectorShuffleByte4(IntVector, Mask);
2635   Вызывает VectorIntStore(OutVector, &OutPtr[OutIndex])
2636   Обновляет OutIndex операцией += с SimdIndexStride
2639 Цикл — for (; InIndex < Num; InIndex++)
2645   Объявляет — const int32 ConvertedValue = InputPtr[InIndex] * ConversionValue;
2646   Объявляет — const uint32 UnsignedValue = uint32(ConvertedValue);
2648   Объявляет — uint8* UnsignedOutPtr = (uint8*)&OutPtr[OutIndex];
2650   Записывает в UnsignedOutPtr[0] значение UnsignedValue & 0xFF
2651   Записывает в UnsignedOutPtr[1] значение UnsignedValue >> 8 & 0xFF
2652   Записывает в UnsignedOutPtr[2] значение UnsignedValue >> 16 & 0xFF
2654   Обновляет OutIndex операцией += с SizeofPCM24
```

<a id="sym-1551144"></a>

## Audio::ArrayFloatToPcm32

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2658 · function

```
void Audio::ArrayFloatToPcm32(TArrayView<const float> InView,TArrayView<int32> OutView)
```

AST · строки 2658–2691

```
2660 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFloatToPcm32)
2662 Вызывает check(OutView.Num() >= InView.Num())
2664 Объявляет — const int32 Num = InView.Num();
2665 Объявляет — const float* InputPtr = InView.GetData();
2666 Объявляет — int32* OutPtr = OutView.GetData();
2668 Объявляет — int32 Index = 0;
2671 Объявляет — constexpr double ConversionValue = static_cast<double>(TNumericLimits<int32>::Max());
2673 Объявляет — const VectorRegister4Double Multiplier = VectorSetFloat1(ConversionValue);
2675 Объявляет — const int32 SimdNum = Num & MathIntrinsics::SimdMask;
2676 Цикл — for (; Index < SimdNum; Index += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2678   Объявляет — const VectorRegister4Float InputVectorFloat = VectorLoad(&InputPtr[Index]);
2679   Объявляет — const VectorRegister4Double InputVector = MakeVectorRegisterDouble(InputVectorFloat);
2680   Объявляет — const VectorRegister4Double ScaledVector = VectorMultiply(InputVector, Multiplier);
2682   Объявляет — const VectorRegister4Int OutVector = VectorDoubleToInt(ScaledVector);
2683   Вызывает VectorIntStore(OutVector, &OutPtr[Index])
2686 Цикл — for (; Index < Num; Index++)
2688   Объявляет — const double Value = InputPtr[Index];
2689   Записывает в OutPtr[Index] значение static_cast<int32>(Value * ConversionValue)
```

<a id="sym-1551145"></a>

## Audio::ArrayFloatToPcmDouble

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2693 · function

```
void Audio::ArrayFloatToPcmDouble(TArrayView<const float> InView,TArrayView<double> OutView)
```

AST · строки 2693–2718

```
2695 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFloatToPcmDouble)
2697 Вызывает check(OutView.Num() >= InView.Num())
2699 Объявляет — const int32 Num = InView.Num();
2701 Объявляет — const float* InputPtr = InView.GetData();
2702 Объявляет — double* OutPtr = OutView.GetData();
2704 Объявляет — int32 Index = 0;
2705 Объявляет — const int32 SimdNum = Num & MathIntrinsics::SimdMask;
2706 Цикл — for (; Index < SimdNum; Index += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2708   Объявляет — const VectorRegister4Float InputVectorFloat = VectorLoad(&InputPtr[Index]);
2709   Объявляет — const VectorRegister4Double OutVector = MakeVectorRegisterDouble(InputVectorFloat);
2711   Вызывает VectorStore(OutVector, &OutPtr[Index])
2714 Цикл — for (; Index < Num; ++Index)
2716   Записывает в OutPtr[Index] значение (double)InputPtr[Index]
```

<a id="sym-1551146"></a>

## Audio::ArrayInterleave

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2720 · function

```
void Audio::ArrayInterleave(const TArray<FAlignedFloatBuffer> & InBuffers,FAlignedFloatBuffer & OutBuffer)
```

AST · строки 2720–2743

```
2722 Если (InBuffers.Num() == 0)
2724   Завершает вызов без значения
2726 Объявляет — const int32 NumChannels = InBuffers.Num();
2727 Объявляет — const int32 NumFrames = InBuffers[0].Num();
2729 Вызывает OutBuffer.SetNumUninitialized(NumChannels * NumFrames)
2731 Объявляет — TArray<const float*> BufferPtrArray;
2732 Вызывает BufferPtrArray.Reset(NumChannels)
2734 Перебор — for(const FAlignedFloatBuffer& Buffer : InBuffers)
2736   Объявляет — const float* BufferPtr = Buffer.GetData();
2737   Вызывает BufferPtrArray.Add(BufferPtr)
2740 Объявляет — const float** InBufferPtr = BufferPtrArray.GetData();
2742 Вызывает ArrayInterleave(InBufferPtr, OutBuffer.GetData(), NumFrames, NumChannels)
```

<a id="sym-1551147"></a>

## Audio::ArrayInterleave

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2745 · function

```
void Audio::ArrayInterleave(const float * const * RESTRICT InBuffers,float * RESTRICT OutBuffer,const int32 InFrames,const int32 InChannels)
```

AST · строки 2745–2759

```
2747 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayInterleave)
2748 Цикл — for(int32 ChannelIdx = 0; ChannelIdx < InChannels; ChannelIdx++)
2750   Объявляет — const float* InPtr = InBuffers[ChannelIdx];
2751   Объявляет — float* OutPtr = &OutBuffer[ChannelIdx];
2753   Цикл — for(int32 SampleIdx = 0; SampleIdx < InFrames; SampleIdx++)
2755     Записывает в *OutPtr значение *InPtr++
2756     Обновляет OutPtr операцией += с InChannels
```

<a id="sym-1551148"></a>

## Audio::ArrayDeinterleave

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2761 · function

```
void Audio::ArrayDeinterleave(const FAlignedFloatBuffer & InBuffer,TArray<FAlignedFloatBuffer> & OutBuffers,const int32 InChannels)
```

AST · строки 2761–2768

```
2763 Вызывает check(InChannels > 0)
2765 Объявляет — const int32 NumFrames = InBuffer.Num() / InChannels;
2767 Вызывает ArrayDeinterleave(TArrayView<const float>(InBuffer.GetData(), NumFrames), OutBuffers, InChannels)
```

<a id="sym-1551149"></a>

## Audio::ArrayDeinterleave

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2770 · function

```
void Audio::ArrayDeinterleave(const TArrayView<const float> InView,TArray<FAlignedFloatBuffer> & OutBuffers,const int32 InChannels)
```

AST · строки 2770–2792

```
2772 Вызывает check(InChannels > 0)
2774 Объявляет — const int32 NumFrames = InView.Num();
2776 Объявляет — TArray<float*> BufferPtrArray;
2777 Вызывает BufferPtrArray.Reset(InChannels)
2779 Вызывает OutBuffers.SetNum(InChannels)
2781 Перебор — for(FAlignedFloatBuffer& Buffer : OutBuffers)
2783   Вызывает Buffer.SetNumUninitialized(NumFrames)
2785   Объявляет — float* BufferPtr = Buffer.GetData();
2786   Вызывает BufferPtrArray.Add(BufferPtr)
2789 Объявляет — float** OutBufferPtr = BufferPtrArray.GetData();
2791 Вызывает ArrayDeinterleave(InView.GetData(), OutBufferPtr, NumFrames, InChannels)
```

<a id="sym-1551150"></a>

## Audio::ArrayDeinterleave

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2794 · function

```
void Audio::ArrayDeinterleave(const float * RESTRICT InBuffer,float * const * RESTRICT OutBuffers,const int32 InFrames,const int32 InChannels)
```

AST · строки 2794–2809

```
2796 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayDeinterleave)
2798 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < InChannels; ChannelIdx++)
2800   Объявляет — const float* InPtr = &InBuffer[ChannelIdx];
2801   Объявляет — float* OutPtr = OutBuffers[ChannelIdx];
2803   Цикл — for (int32 SampleIdx = 0; SampleIdx < InFrames; SampleIdx++)
2805     Записывает в *OutPtr++ значение *InPtr
2806     Обновляет InPtr операцией += с InChannels
```

<a id="sym-1551151"></a>

## Audio::ArrayInterpolate

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2811 · function

```
void Audio::ArrayInterpolate(const float * InBuffer,float * OutBuffer,const int32 NumInSamples,const int32 NumOutSamples)
```

AST · строки 2811–2892

```
2813 Если (NumOutSamples <= 0 || NumInSamples <= 0)
2815   Завершает вызов без значения
2818 Объявляет — const float SampleStride = (float)NumInSamples / (float)NumOutSamples;
2820 Объявляет — const int32 NumToSimd = NumOutSamples & MathIntrinsics::SimdMask;
2821 Объявляет — const int32 NumNotToSimd = NumOutSamples & MathIntrinsics::NotSimdMask;
2823 Если (NumToSimd)
2825   Объявляет — VectorRegister4Float Strides = VectorSet( 4.f * SampleStride, 4.f * SampleStride, 4.f * SampleStride, 4.f * SampleStride );
2832   Объявляет — VectorRegister4Float Indeces = VectorSet( 0.f * SampleStride, 1.f * SampleStride, 2.f * SampleStride, 3.f * SampleStride );
2839   Цикл — for (int32 OutputIndex = 0; OutputIndex < NumToSimd; OutputIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
2841     Объявляет — alignas(16) int32 LeftIndecesRaw[4];
2842     Объявляет — alignas(16) int32 RightIndecesRaw[4];
2844     Объявляет — VectorRegister4Float LeftIndeces = VectorFloor(Indeces);
2845     Объявляет — VectorRegister4Float Fractions = VectorSubtract(Indeces, LeftIndeces);
2846     Объявляет — VectorRegister4Float InvFractions = VectorSubtract(GlobalVectorConstants::FloatOne, Fractions);
2848     Объявляет — VectorRegister4Int LeftIndecesInt = VectorFloatToInt(LeftIndeces);
2851     Вызывает VectorIntStoreAligned(LeftIndecesInt, LeftIndecesRaw)
2852     Вызывает VectorIntStoreAligned(VectorIntAdd(LeftIndecesInt, GlobalVectorConstants::IntOne), RightIndecesRaw)
2854     Объявляет — VectorRegister4Float LowerSamples = VectorSet( InBuffer[LeftIndecesRaw[0]], InBuffer[LeftIndecesRaw[1]], InBuffer[LeftIndecesRaw[2]], InBuffer[LeftIndecesRaw[3]] );
2860     Объявляет — VectorRegister4Float UpperSamples = VectorSet( InBuffer[RightIndecesRaw[0]], InBuffer[RightIndecesRaw[1]], InBuffer[RightIndecesRaw[2]], InBuffer[RightIndecesRaw[3]] );
2867     Объявляет — VectorRegister4Float VOut = VectorMultiplyAdd( LowerSamples, Fractions, VectorMultiply(UpperSamples, InvFractions));
2871     Вызывает VectorStore(VOut, &OutBuffer[OutputIndex])
2873     Записывает в Indeces значение VectorAdd(Indeces, Strides)
2877 Если (NumNotToSimd)
2879   Объявляет — float SampleIndex = (float)(NumToSimd)*SampleStride;
2881   Цикл — for (int32 OutputIndex = NumToSimd; OutputIndex < NumOutSamples; OutputIndex++)
2883     Объявляет — const int32 LeftSample = FMath::FloorToInt32(SampleIndex);
2884     Объявляет — int32 RightSample = FMath::CeilToInt32(SampleIndex);
2886     Объявляет — const float Frac = SampleIndex - LeftSample;
2887     Записывает в OutBuffer[OutputIndex] значение (Frac * InBuffer[LeftSample]) + ((1.f - Frac) * InBuffer[RightSample])
2889     Обновляет SampleIndex операцией += с SampleStride
```

<a id="sym-1551152"></a>

## Audio::ArrayInt16SwapBytes

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2894 · function

```
void Audio::ArrayInt16SwapBytes(TArrayView<int16> InView)
```

AST · строки 2894–2924

```
2896 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayInt16SwapBytes)
2898 Объявляет — const int32 Num = InView.Num();
2899 Объявляет — int16* InputPtr = InView.GetData();
2901 Объявляет — int32 Index = 0;
2902 Объявляет — const int32 SimdNum = Num & MathIntrinsics::Simd8Mask;
2903 Объявляет — constexpr int32 NumInt16PerVectorRegister = sizeof(VectorRegister4Int) / sizeof(int16);
2905 Объявляет — const VectorRegister4Int LeftMask = VectorIntSet1(0x00ff00ff);
2906 Объявляет — const VectorRegister4Int RightMask = VectorIntSet1(0xff00ff00);
2908 Цикл — for (; Index < SimdNum; Index += NumInt16PerVectorRegister)
2910   Объявляет — VectorRegister4Int InputVector = VectorIntLoad(&InputPtr[Index]);
2912   Объявляет — const VectorRegister4Int LeftVector = VectorShiftLeftImm(VectorIntAnd(InputVector, LeftMask), 8);
2913   Объявляет — const VectorRegister4Int RightVector = VectorShiftRightImmLogical(VectorIntAnd(InputVector, RightMask), 8);
2915   Записывает в InputVector значение VectorIntOr(LeftVector, RightVector)
2917   Вызывает VectorIntStore(InputVector, &InputPtr[Index])
2920 Цикл — for (; Index < Num; Index++)
2922   Записывает в InputPtr[Index] значение BYTESWAP_ORDER16(InputPtr[Index])
```

<a id="sym-1551153"></a>

## Audio::ArrayInt24SwapBytes

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2926 · function

```
void Audio::ArrayInt24SwapBytes(TArrayView<int8> InView)
```

AST · строки 2926–2963

```
2928 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayInt24SwapBytes)
2930 Объявляет — const int32 NumBytes = InView.Num();
2931 Объявляет — int8* InputPtr = InView.GetData();
2933 Объявляет — int32 Index = 0;
2934 Объявляет — constexpr int32 SizeofPCM24 = 3;
2937 Объявляет — constexpr int32 NumPCM24PerVectorRegister = sizeof(VectorRegister4Int) / SizeofPCM24;
2938 Объявляет — constexpr int32 SimdIndexStride = (NumPCM24PerVectorRegister * SizeofPCM24);
2940 Объявляет — const int32 MaxSimdBytes = NumBytes - sizeof(VectorRegister4Int);
2942 Объявляет — VectorRegister4Int Mask = MakeVectorRegisterInt( CreateByteMask(2, 1, 0, 5), CreateByteMask(4, 3, 8, 7), CreateByteMask(6, 11, 10, 9), CreateByteMask(14, 13, 12, 15));
2948 Цикл — for (; Index < MaxSimdBytes; Index += SimdIndexStride)
2950   Объявляет — const VectorRegister4Int InputVector = VectorIntLoad(&InputPtr[Index]);
2951   Объявляет — const VectorRegister4Int OutVector = VectorShuffleByte4(InputVector, Mask);
2953   Вызывает VectorIntStore(OutVector, &InputPtr[Index])
2956 Цикл — for (; Index < NumBytes; Index += SizeofPCM24)
2958   Объявляет — int8 TempValue = InputPtr[Index];
2960   Записывает в InputPtr[Index] значение InputPtr[Index + 2]
2961   Записывает в InputPtr[Index + 2] значение TempValue
```

<a id="sym-1551154"></a>

## Audio::ArrayInt32SwapBytes

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2965 · function

```
void Audio::ArrayInt32SwapBytes(TArrayView<int32> InView)
```

AST · строки 2965–2997

```
2967 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayInt32SwapBytes)
2969 Объявляет — const int32 Num = InView.Num();
2970 Объявляет — int32* InputPtr = InView.GetData();
2972 Объявляет — int32 Index = 0;
2974 Объявляет — const int32 SimdNum = Num & MathIntrinsics::SimdMask;
2975 Объявляет — constexpr int32 NumInt32PerVectorRegister = sizeof(VectorRegister4Int) / sizeof(int32);
2977 Объявляет — VectorRegister4Int Mask = MakeVectorRegisterInt( CreateByteMask(3, 2, 1, 0), CreateByteMask(7, 6, 5, 4), CreateByteMask(11, 10, 9, 8), CreateByteMask(15, 14, 13, 12));
2983 Цикл — for (; Index < SimdNum; Index += NumInt32PerVectorRegister)
2985   Объявляет — const VectorRegister4Int InputVector = VectorIntLoad(&InputPtr[Index]);
2988   Объявляет — const VectorRegister4Int OutVector = VectorShuffleByte4(InputVector, Mask);
2990   Вызывает VectorIntStore(OutVector, &InputPtr[Index])
2993 Цикл — for (; Index < Num; Index++)
2995   Записывает в InputPtr[Index] значение BYTESWAP_ORDER32(InputPtr[Index])
```

<a id="sym-1551155"></a>

## Audio::ArrayFloatSwapBytes

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 2999 · function

```
void Audio::ArrayFloatSwapBytes(TArrayView<float> InView)
```

AST · строки 2999–3004

```
3001 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayFloatSwapBytes)
3003 Вызывает ArrayInt32SwapBytes(TArrayView<int32>((int32*)InView.GetData(), InView.Num()))
```

<a id="sym-1551156"></a>

## Audio::ArrayDoubleSwapBytes

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3006 · function

```
void Audio::ArrayDoubleSwapBytes(TArrayView<double> InView)
```

AST · строки 3006–3040

```
3008 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, ArrayDoubleSwapBytes)
3010 Объявляет — const int32 Num = InView.Num();
3011 Объявляет — double* InputPtr = InView.GetData();
3013 Объявляет — int32 Index = 0;
3015 Объявляет — const int32 SimdNum = Num & MathIntrinsics::SimdMask;
3016 Объявляет — constexpr int32 NumDoublePerVectorRegister = sizeof(VectorRegister4Double) / sizeof(double);
3018 Объявляет — VectorRegister4Int Mask = MakeVectorRegisterInt( CreateByteMask(7, 6, 5, 4), CreateByteMask(3, 2, 1, 0), CreateByteMask(15, 14, 13, 12), CreateByteMask(11, 10, 9, 8));
3024 Цикл — for (; Index < SimdNum; Index += NumDoublePerVectorRegister)
3026   Объявляет — const VectorRegister4Double InputVector = VectorLoad(&InputPtr[Index]);
3028   Объявляет — const VectorRegister4Int OutVectorXY = VectorShuffleByte4(VectorCastDoubleToInt(InputVector.XY), Mask);
3029   Объявляет — const VectorRegister4Int OutVectorZW = VectorShuffleByte4(VectorCastDoubleToInt(InputVector.ZW), Mask);
3031   Объявляет — const VectorRegister4Double OutVector(VectorCastIntToDouble(OutVectorXY), VectorCastIntToDouble(OutVectorZW));
3033   Вызывает VectorStore(OutVector, &InputPtr[Index])
3036 Цикл — for (; Index < Num; Index++)
3038   Записывает в InputPtr[Index] значение BYTESWAP_ORDERD(InputPtr[Index])
```

<a id="sym-1551157"></a>

## Audio::ArrayAPFLongDelayProcess

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3042 · function

```
void Audio::ArrayAPFLongDelayProcess(const float * InSamples,const float * InDelaySamples,const int32 InNum,float * OutSamples,float * OutDelaySamples,const float Gain)
```

AST · строки 3042–3083

```
3044 Если (bAudio_FloatArrayMath_ISPC_Enabled)
3046   Ветка препроцессора — #if INTEL_ISPC
3047     Вызывает ispc::ArrayAPFLongDelayProcess(InSamples, InDelaySamples, InNum, OutSamples, OutDelaySamples, Gain)
3055 Иначе
3058   Объявляет — int32 NumToSIMD = InNum - (InNum % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER);
3060   Объявляет — VectorRegister4Float VG = MakeVectorRegisterFloat(Gain, Gain, Gain, Gain);
3061   Объявляет — VectorRegister4Float VNG = MakeVectorRegisterFloat(-Gain, -Gain, -Gain, -Gain);
3063   Цикл — for (int32 i = 0; i < InNum; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
3065     Объявляет — VectorRegister4Float VInDelay = VectorLoadAligned(&InDelaySamples[i]);
3066     Объявляет — VectorRegister4Float VInSamples = VectorLoadAligned(&InSamples[i]);
3068     Объявляет — VectorRegister4Float VOutDelay = VectorMultiplyAdd(VInDelay, VG, VInSamples);
3069     Вызывает VectorStoreAligned(VOutDelay, &OutDelaySamples[i])
3072     Объявляет — VectorRegister4Float VOut = VectorMultiplyAdd(VOutDelay, VNG, VInDelay);
3073     Вызывает VectorStoreAligned(VOut, &OutSamples[i])
3077   Цикл — for (int32 i = NumToSIMD; i < InNum; i++)
3079     Записывает в OutDelaySamples[i] значение InDelaySamples[i] * Gain + InSamples[i]
3080     Записывает в OutSamples[i] значение OutDelaySamples[i] * -Gain + InDelaySamples[i]
```

<a id="sym-1551158"></a>

## Audio::ArrayLerpFractionalDelay

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3085 · function

```
void Audio::ArrayLerpFractionalDelay(const float * InSamples,const float * InDelays,const float * DelayData,const int * IntegerDelays,int * UpperDelayPos,int * LowerDelayPos,const int32 InNum,float * OutSamples,const float MaxDelay)
```

AST · строки 3085–3147

```
3087 Если (bAudio_FloatArrayMath_ISPC_Enabled)
3089   Ветка препроцессора — #if INTEL_ISPC
3090     Вызывает ispc::ArrayLerpFractionalDelay(InSamples, InDelays, DelayData, IntegerDelays, InNum, OutSamples, MaxDelay)
3099 Иначе
3101   Объявляет — const VectorRegister4Float VMaxDelay = MakeVectorRegister(MaxDelay, MaxDelay, MaxDelay, MaxDelay);
3102   Цикл — for (int32 i = 0; i < InNum; i += 4)
3104     Объявляет — VectorRegister4Float VFractionalDelays = VectorLoad(&InDelays[i]);
3106     Записывает в VFractionalDelays значение VectorMax(VFractionalDelays, GlobalVectorConstants::FloatZero)
3107     Записывает в VFractionalDelays значение VectorMin(VFractionalDelays, VMaxDelay)
3110     Объявляет — VectorRegister4Float VFloorDelays = VectorFloor(VFractionalDelays);
3113     Объявляет — VectorRegister4Float VUpperCoefficients = VectorSubtract(VFractionalDelays, VFloorDelays);
3114     Объявляет — VectorRegister4Float VLowerCoefficients = VectorSubtract(GlobalVectorConstants::FloatOne, VUpperCoefficients);
3118     Объявляет — VectorRegister4Int VIntegerDelays = VectorFloatToInt(VFloorDelays);
3119     Объявляет — VectorRegister4Int VIntegerDelayOffset = VectorIntLoadAligned(&IntegerDelays[i]);
3120     Записывает в VIntegerDelays значение VectorIntSubtract(VIntegerDelayOffset, VIntegerDelays)
3123     Вызывает VectorIntStoreAligned(VIntegerDelays, UpperDelayPos)
3124     Вызывает VectorIntStoreAligned(VectorIntAdd(VIntegerDelays, GlobalVectorConstants::IntOne), LowerDelayPos)
3126     Объявляет — VectorRegister4Float VLowerSamples = MakeVectorRegister( DelayData[LowerDelayPos[0]], DelayData[LowerDelayPos[1]], DelayData[LowerDelayPos[2]], DelayData[LowerDelayPos[3]] );
3132     Объявляет — VectorRegister4Float VUpperSamples = MakeVectorRegister( DelayData[UpperDelayPos[0]], DelayData[UpperDelayPos[1]], DelayData[UpperDelayPos[2]], DelayData[UpperDelayPos[3]] );
3140     Объявляет — VectorRegister4Float VOut = VectorMultiplyAdd( VLowerSamples, VLowerCoefficients, VectorMultiply(VUpperSamples, VUpperCoefficients));
3144     Вызывает VectorStore(VOut, &OutSamples[i])
```

<a id="sym-1551159"></a>

## Audio::ArrayScaledComplexConjugate

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3149 · function

```
void Audio::ArrayScaledComplexConjugate(const float * RESTRICT InValues,const int32 Num,float * RESTRICT OutValues,const float Scale)
```

AST · строки 3149–3186

```
3151 Если (bAudio_FloatArrayMath_ISPC_Enabled)
3153   Ветка препроцессора — #if INTEL_ISPC
3154     Вызывает ispc::ArrayScaledComplexConjugate(InValues, Num, OutValues, Scale)
3160 Иначе
3163   Объявляет — const int32 SIMD_MASK = 0xFFFFFFFC;
3164   Объявляет — const int32 NumToSimd = SIMD_MASK & Num;
3169   Объявляет — const VectorRegister4Float SignFlipImag = MakeVectorRegisterFloat(Scale, -Scale, Scale, -Scale);
3172   Цикл — for (int32 i = 0; i < NumToSimd; i += 4)
3174     Объявляет — VectorRegister4Float Value = VectorLoad(&InValues[i]);
3175     Записывает в Value значение VectorMultiply(SignFlipImag, Value)
3176     Вызывает VectorStore(Value, &OutValues[i])
3180   Цикл — for (int32 i = NumToSimd; i < Num; i += 2)
3182     Записывает в OutValues[i] значение Scale * InValues[i]
3183     Записывает в OutValues[i + 1] значение -Scale * InValues[i + 1]
```

<a id="sym-1551160"></a>

## Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3188 · function

```
Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform(const int32 NumInElements,const int32 NumOutElements)
```

AST с фрагментами · строки 3188–3199

```
3189 Инициализирует — : NumIn(NumInElements) , NumOut(NumOutElements)
3192 Вызывает check(NumIn >= 0)
3193 Вызывает check(NumOut >= 0)
3194 Объявляет — FRow EmptyRow;
3195 Записывает в EmptyRow.StartIndex значение 0
3198 Вызывает Kernel.Init(EmptyRow, NumOut)
```

<a id="sym-1551161"></a>

## Audio::FContiguousSparse2DKernelTransform::~FContiguousSparse2DKernelTransform

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3201 · function

```
Audio::FContiguousSparse2DKernelTransform::~FContiguousSparse2DKernelTransform()
```

AST · строки 3201–3203

```
3202 Пустое тело функции.
```

<a id="sym-1551162"></a>

## Audio::FContiguousSparse2DKernelTransform::GetNumInElements

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3205 · function

```
int32 Audio::FContiguousSparse2DKernelTransform::GetNumInElements() const
```

AST · строки 3205–3208

```
3207 Возвращает NumIn
```

<a id="sym-1551163"></a>

## Audio::FContiguousSparse2DKernelTransform::GetNumOutElements

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3211 · function

```
int32 Audio::FContiguousSparse2DKernelTransform::GetNumOutElements() const
```

AST · строки 3211–3214

```
3213 Возвращает NumOut
```

<a id="sym-1551164"></a>

## Audio::FContiguousSparse2DKernelTransform::SetRow

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3216 · function

```
void Audio::FContiguousSparse2DKernelTransform::SetRow(const int32 RowIndex,const int32 StartIndex,TArrayView<const float> OffsetValues)
```

AST · строки 3216–3223

```
3218 Вызывает check((StartIndex + OffsetValues.Num()) <= NumIn)
3221 Записывает в Kernel[RowIndex].StartIndex значение StartIndex
3222 Записывает в Kernel[RowIndex].OffsetValues значение TArray<float>(OffsetValues.GetData(), OffsetValues.Num())
```

<a id="sym-1551165"></a>

## Audio::FContiguousSparse2DKernelTransform::TransformArray

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3225 · function

```
void Audio::FContiguousSparse2DKernelTransform::TransformArray(TArrayView<const float> InView,TArray<float> & OutArray) const
```

AST · строки 3225–3237

```
3227 Вызывает check(InView.Num() == NumIn)
3230 Вызывает OutArray.Reset(NumOut)
3231 Если (NumOut > 0)
3233   Вызывает OutArray.AddUninitialized(NumOut)
3236 Вызывает TransformArray(InView.GetData(), OutArray.GetData())
```

<a id="sym-1551166"></a>

## Audio::FContiguousSparse2DKernelTransform::TransformArray

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3239 · function

```
void Audio::FContiguousSparse2DKernelTransform::TransformArray(TArrayView<const float> InView,FAlignedFloatBuffer & OutArray) const
```

AST · строки 3239–3251

```
3241 Вызывает check(InView.Num() == NumIn)
3244 Вызывает OutArray.Reset(NumOut)
3245 Если (NumOut > 0)
3247   Вызывает OutArray.AddUninitialized(NumOut)
3250 Вызывает TransformArray(InView.GetData(), OutArray.GetData())
```

<a id="sym-1551167"></a>

## Audio::FContiguousSparse2DKernelTransform::TransformArray

Source/Runtime/SignalProcessing/Private/FloatArrayMath.cpp, строка 3253 · function

```
void Audio::FContiguousSparse2DKernelTransform::TransformArray(const float * InArray,float * OutArray) const
```

AST · строки 3253–3291

```
3255 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Dsp, TransformArray)
3257 Вызывает check(nullptr != InArray)
3258 Вызывает check(nullptr != OutArray)
3261 Вызывает FMemory::Memset(OutArray, 0, sizeof(float) * NumOut)
3264 Объявляет — const FRow* KernelData = Kernel.GetData();
3265 Цикл — for (int32 RowIndex = 0; RowIndex < Kernel.Num(); RowIndex++)
3267   Объявляет — const FRow& Row = KernelData[RowIndex];
3270   Объявляет — const float* OffsetInData = &InArray[Row.StartIndex];
3272   Объявляет — const float* RowValuePtr = Row.OffsetValues.GetData();
3275   Объявляет — int32 NumToMult = Row.OffsetValues.Num();
3277   Если (bAudio_FloatArrayMath_ISPC_Enabled)
3279     Ветка препроцессора — #if INTEL_ISPC
3280       Вызывает ispc::TransformArrayRow(OffsetInData, RowValuePtr, OutArray, RowIndex, NumToMult)
3283   Иначе
3285     Цикл — for (int32 i = 0; i < NumToMult; i++)
3287       Обновляет OutArray[RowIndex] операцией += с OffsetInData[i] * RowValuePtr[i]
```

<a id="sym-1551168"></a>

## Audio::FFoldbackDistortion::FFoldbackDistortion

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 8 · function

```
Audio::FFoldbackDistortion::FFoldbackDistortion()
```

AST · строки 8–15

```
9 Инициализирует — : Threshold(0.5f) , Threshold2(2.0f * Threshold) , Threshold4(4.0f * Threshold) , OutputGain(1.0f) , NumChannels(0)
14 Пустое тело функции.
```

<a id="sym-1551169"></a>

## Audio::FFoldbackDistortion::~FFoldbackDistortion

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 17 · function

```
Audio::FFoldbackDistortion::~FFoldbackDistortion()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1551170"></a>

## Audio::FFoldbackDistortion::Init

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 21 · function

```
void Audio::FFoldbackDistortion::Init(const float InSampleRate,const int32 InNumChannels)
```

Выполняет присваивание NumChannels из InNumChannels. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в NumChannels значение InNumChannels
```

<a id="sym-1551171"></a>

## Audio::FFoldbackDistortion::SetThresholdDb

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 26 · function

```
void Audio::FFoldbackDistortion::SetThresholdDb(const float InThresholdDb)
```

AST · строки 26–31

```
28 Записывает в Threshold значение Audio::ConvertToLinear(InThresholdDb)
29 Записывает в Threshold2 значение 2.0f * Threshold
30 Записывает в Threshold4 значение 4.0f * Threshold
```

<a id="sym-1551172"></a>

## Audio::FFoldbackDistortion::SetInputGainDb

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 33 · function

```
void Audio::FFoldbackDistortion::SetInputGainDb(const float InInputGainDb)
```

AST · строки 33–36

```
35 Записывает в InputGain значение Audio::ConvertToLinear(InInputGainDb)
```

<a id="sym-1551173"></a>

## Audio::FFoldbackDistortion::SetOutputGainDb

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 38 · function

```
void Audio::FFoldbackDistortion::SetOutputGainDb(const float InOutputGainDb)
```

AST · строки 38–41

```
40 Записывает в OutputGain значение Audio::ConvertToLinear(InOutputGainDb)
```

<a id="sym-1551174"></a>

## Audio::FFoldbackDistortion::ProcessAudioSample

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 43 · function

```
float Audio::FFoldbackDistortion::ProcessAudioSample(const float InSample)
```

AST · строки 43–58

```
45 Объявляет — const float Sample = InputGain * InSample;
46 Объявляет — float OutSample = 0.0f;
48 Если (Sample > Threshold || Sample < -Threshold)
50   Записывает в OutSample значение FMath::Abs(FMath::Abs(FMath::Fmod(Sample - Threshold, Threshold4)) - Threshold2) - Threshold
52 Иначе
54   Записывает в OutSample значение Sample
57 Возвращает OutSample * OutputGain
```

<a id="sym-1551175"></a>

## Audio::FFoldbackDistortion::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 60 · function

```
void Audio::FFoldbackDistortion::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 60–66

```
62 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
64   Записывает в OutFrame[Channel] значение ProcessAudioSample(InFrame[Channel])
```

<a id="sym-1551176"></a>

## Audio::FFoldbackDistortion::ProcessAudio

Source/Runtime/SignalProcessing/Private/FoldbackDistortion.cpp, строка 68 · function

```
void Audio::FFoldbackDistortion::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

AST · строки 68–74

```
70 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
72   Вызывает ProcessAudioFrame(&InBuffer[SampleIndex], &OutBuffer[SampleIndex])
```

<a id="sym-1551177"></a>

## Audio::GrainDelay::FGrainDelay::FGrainDelay

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 13 · function

```
Audio::GrainDelay::FGrainDelay::FGrainDelay(const float InSampleRate,const float InMaxDelaySeconds)
```

AST · строки 13–31

```
14 Инициализирует — : SampleRate(InSampleRate) , MaxDelaySeconds(FMath::Max(InMaxDelaySeconds, 0.0f))
22 Объявляет — const float RoundingErrorBufferInSeconds = 1.f / InSampleRate;
23 Объявляет — const float MaxTapDelayInSeconds = (FTapDelayPitchShifter::MaxDelayLength + 1.f) / 1000.f;
24 Объявляет — const float DelayLineSizeInSeconds = MaxDelaySeconds + MaxTapDelayInSeconds + RoundingErrorBufferInSeconds;
25 Вызывает GrainDelayLine.Init(SampleRate, DelayLineSizeInSeconds)
28 Вызывает GenerateEnvelopeData(GrainEnvelope, GrainEnvelopeSampleCount, GrainEnvelopeType)
30 Вызывает InitDynamicsProcessor()
```

<a id="sym-1551178"></a>

## Audio::GrainDelay::FGrainDelay::~FGrainDelay

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 33 · function

```
Audio::GrainDelay::FGrainDelay::~FGrainDelay()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1551179"></a>

## Audio::GrainDelay::FGrainDelay::Reset

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 37 · function

```
void Audio::GrainDelay::FGrainDelay::Reset()
```

AST · строки 37–46

```
39 Вызывает GrainDelayLine.Reset()
41 Вызывает InitDynamicsProcessor()
44 Вызывает FreeGrains.Append(ActiveGrains)
45 Вызывает ActiveGrains.Reset()
```

<a id="sym-1551180"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainDelayClamped

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 48 · function

```
float Audio::GrainDelay::FGrainDelay::GetGrainDelayClamped(const float InDelay) const
```

Возвращает результат FMath::Clamp с аргументами InDelay, 0.0f, 1000.0f * MaxDelaySeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FMath::Clamp(InDelay, 0.0f, 1000.0f * MaxDelaySeconds)
```

<a id="sym-1551181"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainDurationClamped

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 53 · function

```
float Audio::GrainDelay::FGrainDelay::GetGrainDurationClamped(const float InDuration) const
```

Возвращает результат FMath::Clamp с аргументами InDuration, 0.0f, 1000.0f * MaxDelaySeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FMath::Clamp(InDuration, 0.0f, 1000.0f * MaxDelaySeconds)
```

<a id="sym-1551182"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainDelayRatioClamped

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 58 · function

```
float Audio::GrainDelay::FGrainDelay::GetGrainDelayRatioClamped(const float InGrainDelayRatio) const
```

Возвращает результат FMath::Clamp с аргументами InGrainDelayRatio, -1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FMath::Clamp(InGrainDelayRatio, -1.0f, 1.0f)
```

<a id="sym-1551183"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftClamped

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 63 · function

```
float Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftClamped(const float InPitchShift) const
```

Возвращает результат FMath::Clamp с аргументами InPitchShift, -12.0f * MaxAbsPitchShiftInOctaves, 12.0f * MaxAbsPitchShiftInOctaves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FMath::Clamp(InPitchShift, -12.0f * MaxAbsPitchShiftInOctaves, 12.0f * MaxAbsPitchShiftInOctaves)
```

<a id="sym-1551184"></a>

## Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftFrameRatio

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 68 · function

```
float Audio::GrainDelay::FGrainDelay::GetGrainPitchShiftFrameRatio(const float InPitchShift) const
```

Возвращает результат FMath::Pow с аргументами 2.0f, InPitchShift / 12.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FMath::Pow(2.0f, InPitchShift / 12.0f)
```

<a id="sym-1551185"></a>

## Audio::GrainDelay::FGrainDelay::SetMaxGrains

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 73 · function

```
void Audio::GrainDelay::FGrainDelay::SetMaxGrains(const int32 InMaxGrains)
```

AST · строки 73–76

```
75 Записывает в MaxGrains значение FMath::Clamp(InMaxGrains, 1, 100)
```

<a id="sym-1551186"></a>

## Audio::GrainDelay::FGrainDelay::SetGrainEnvelope

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 78 · function

```
void Audio::GrainDelay::FGrainDelay::SetGrainEnvelope(const Audio::Grain::EEnvelope InGrainEnvelope)
```

AST · строки 78–85

```
80 Если (GrainEnvelopeType != InGrainEnvelope)
82   Записывает в GrainEnvelopeType значение InGrainEnvelope
83   Вызывает GenerateEnvelopeData(GrainEnvelope, 1024, GrainEnvelopeType)
```

<a id="sym-1551187"></a>

## Audio::GrainDelay::FGrainDelay::SetFeedbackAmount

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 87 · function

```
void Audio::GrainDelay::FGrainDelay::SetFeedbackAmount(float InFeedbackAmount)
```

AST · строки 87–90

```
89 Записывает в FeedbackAmount значение FMath::Clamp(InFeedbackAmount, 0.0f, 0.95f)
```

<a id="sym-1551188"></a>

## Audio::GrainDelay::FGrainDelay::SetGrainBasePitchShiftRatio

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 92 · function

```
void Audio::GrainDelay::FGrainDelay::SetGrainBasePitchShiftRatio(const float InPitchRatioBase)
```

AST · строки 92–106

```
94 Если (!FMath::IsNearlyEqual(InPitchRatioBase, PitchShiftRatioBase))
96   Записывает в PitchShiftRatioBase значение InPitchRatioBase
97   Перебор — for (const int32 ActiveGrainId : ActiveGrains)
99     Объявляет — FGrain& Grain = GrainPool[ActiveGrainId];
103     Вызывает Grain.SetGrainPitchShiftRatio(InPitchRatioBase, SampleRate)
```

<a id="sym-1551189"></a>

## Audio::GrainDelay::FGrainDelay::SpawnGrain

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 108 · function

```
void Audio::GrainDelay::FGrainDelay::SpawnGrain(const float InDelay,const float InDuration,const float InPitchShiftRatioOffset)
```

AST · строки 108–141

```
110 Если (ActiveGrains.Num() >= FMath::Max(MaxGrains, 1))
113   Завершает вызов без значения
117 Объявляет — int32 NewGrainId = INDEX_NONE;
118 Если (FreeGrains.Num() == 0)
120   Записывает в NewGrainId значение GrainPool.Num()
121   Вызывает GrainPool.Add(FGrain())
123 Иначе
125   Записывает в NewGrainId значение FreeGrains.Pop()
129 Объявляет — const float DurationSeconds = 0.001f * InDuration;
131 Объявляет — FGrain& NewGrain = GrainPool[NewGrainId];
132 Записывает в NewGrain.NumFramesRendered значение 0.0f
133 Записывает в NewGrain.DelayTapPositionMilliseconds значение InDelay
134 Записывает в NewGrain.DurationFrames значение FMath::Max(DurationSeconds * SampleRate, 1.0f)
135 Записывает в NewGrain.PitchShiftRatioOffset значение InPitchShiftRatioOffset
136 Вызывает NewGrain.PitchShifter.Init(SampleRate, 0.0f, 1000.0f * DurationSeconds)
137 Вызывает NewGrain.SetGrainPitchShiftRatio(PitchShiftRatioBase, SampleRate)
140 Вызывает ActiveGrains.Add(NewGrainId)
```

<a id="sym-1551190"></a>

## Audio::GrainDelay::FGrainDelay::SynthesizeFrame

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 143 · function

```
float Audio::GrainDelay::FGrainDelay::SynthesizeFrame(const Audio::FDelay & InDelayLine)
```

AST · строки 143–181

```
145 Объявляет — float OutFrame = 0.0f;
148 Цикл — for (int32 ActiveGrainIndex = ActiveGrains.Num() - 1; ActiveGrainIndex >= 0; --ActiveGrainIndex)
151   Объявляет — const int32 GrainId = ActiveGrains[ActiveGrainIndex];
152   Объявляет — FGrain& Grain = GrainPool[GrainId];
156   Вызывает check(!FMath::IsNearlyZero(Grain.DurationFrames))
157   Объявляет — const float Fraction = FMath::Min(Grain.NumFramesRendered / Grain.DurationFrames, 1.0f);
158   Объявляет — const float GrainVolume = Grain::GetValue(GrainEnvelope, Fraction);
160   Объявляет — const float PitchShiftedSample = Grain.PitchShifter.ReadDopplerShiftedTapFromDelay(InDelayLine, Grain.DelayTapPositionMilliseconds);
161   Обновляет OutFrame операцией += с GrainVolume * PitchShiftedSample
164   Обновляет Grain.NumFramesRendered операцией += с 1.0f
167   Если (Grain.NumFramesRendered >= Grain.DurationFrames)
170     Вызывает FreeGrains.Add(GrainId)
173     Вызывает ActiveGrains.RemoveAtSwap(ActiveGrainIndex, EAllowShrinking::No)
178 Вызывает DynamicsProcessor.ProcessAudio(&OutFrame,1, &OutFrame)
180 Возвращает OutFrame
```

<a id="sym-1551191"></a>

## Audio::GrainDelay::FGrainDelay::SynthesizeAudio

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 183 · function

```
void Audio::GrainDelay::FGrainDelay::SynthesizeAudio(const int32 StartFrame,const int32 EndFrame,const float * InAudioBuffer,float * OutAudioBuffer)
```

AST · строки 183–194

```
185 Объявляет — int32 NumFramesProcessed = 0;
186 Цикл — for (int32 FrameIndex = StartFrame; FrameIndex < EndFrame + 1; ++FrameIndex)
188   Операция — ++NumFramesProcessed
189   Вызывает GrainDelayLine.WriteDelayAndInc(InAudioBuffer[FrameIndex] + FeedbackAmount * LastFrame)
190   Записывает в LastFrame значение SynthesizeFrame(GrainDelayLine)
192   Записывает в OutAudioBuffer[FrameIndex] значение LastFrame
```

<a id="sym-1551192"></a>

## Audio::GrainDelay::FGrainDelay::InitDynamicsProcessor

Source/Runtime/SignalProcessing/Private/GrainDelay.cpp, строка 196 · function

```
void Audio::GrainDelay::FGrainDelay::InitDynamicsProcessor()
```

AST · строки 196–210

```
199 Вызывает DynamicsProcessor.Init(SampleRate, 1)
200 Вызывает DynamicsProcessor.SetLookaheadMsec(3.0f)
201 Вызывает DynamicsProcessor.SetAttackTime(0.0f)
202 Вызывает DynamicsProcessor.SetReleaseTime(10.0f)
203 Вызывает DynamicsProcessor.SetThreshold(-6.0f)
204 Вызывает DynamicsProcessor.SetKneeBandwidth(3.0f)
205 Вызывает DynamicsProcessor.SetInputGain(0.0f)
206 Вызывает DynamicsProcessor.SetOutputGain(0.0f)
207 Вызывает DynamicsProcessor.SetAnalogMode(false)
208 Вызывает DynamicsProcessor.SetPeakMode(EPeakMode::Peak)
209 Вызывает DynamicsProcessor.SetProcessingMode(EDynamicsProcessingMode::Limiter)
```

<a id="sym-1551193"></a>

## Audio::FGrainEnvelope::FGrainEnvelope

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 7 · function

```
Audio::FGrainEnvelope::FGrainEnvelope()
```

AST · строки 7–10

```
8 Инициализирует — : CurrentType(EGrainEnvelopeType::Count)
9 Пустое тело функции.
```

<a id="sym-1551194"></a>

## Audio::FGrainEnvelope::~FGrainEnvelope

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 12 · function

```
Audio::FGrainEnvelope::~FGrainEnvelope()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1551195"></a>

## Audio::FGrainEnvelope::GenerateEnvelope

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 16 · function

```
void Audio::FGrainEnvelope::GenerateEnvelope(const EGrainEnvelopeType EnvelopeType,const int32 NumFrames)
```

AST · строки 16–183

```
18 Вызывает check(EnvelopeType != EGrainEnvelopeType::Count)
19 Вызывает check(NumFrames > 1)
21 Если (CurrentType != EnvelopeType)
23   Записывает в CurrentType значение EnvelopeType
25   Вызывает GrainEnvelope.Reset()
26   Вызывает GrainEnvelope.AddUninitialized(NumFrames)
29   Объявляет — const float N = (float)NumFrames;
30   Объявляет — const float N_1 = N - 1.0f;
31   Объявляет — float n = 0.0f;
33   Выбор ветви — switch (EnvelopeType)
35     Ветка EGrainEnvelopeType::Rectangular
37       Цикл — for (int32 i = 0; i < NumFrames; ++i)
39         Записывает в GrainEnvelope[i] значение 1.0f
42       Выходит из ближайшего цикла или switch — break;
44     Ветка EGrainEnvelopeType::Triangle
46       Объявляет — const float A = 0.5f * N_1;
47       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
49         Записывает в GrainEnvelope[i] значение 1.0f - FMath::Abs((n - A) / A)
52       Выходит из ближайшего цикла или switch — break;
54     Ветка EGrainEnvelopeType::DownwardTriangle
56       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
58         Записывает в GrainEnvelope[i] значение 1.0f - n / N_1
61       Выходит из ближайшего цикла или switch — break;
63     Ветка EGrainEnvelopeType::UpwardTriangle
65       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
67         Записывает в GrainEnvelope[i] значение n / N_1
70       Выходит из ближайшего цикла или switch — break;
72     Ветка EGrainEnvelopeType::ExponentialDecay
74       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
76         Записывает в GrainEnvelope[i] значение FMath::Pow((n - N + 1.0f) / N_1, 4.0f)
79       Выходит из ближайшего цикла или switch — break;
81     Ветка EGrainEnvelopeType::ExponentialIncrease
83       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
85         Записывает в GrainEnvelope[i] значение FMath::Pow(n / N_1, 4.0f)
88       Выходит из ближайшего цикла или switch — break;
90     Ветка EGrainEnvelopeType::Gaussian
92       Объявляет — const float Denom = 0.3f * N_1 / 2.0f;
93       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
95         Записывает в GrainEnvelope[i] значение FMath::Exp(-0.5f * FMath::Pow((n - 0.5f * N_1) / Denom, 2.0f))
98       Выходит из ближайшего цикла или switch — break;
100     Ветка EGrainEnvelopeType::Hanning
102       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
104         Записывает в GrainEnvelope[i] значение 0.5f - 0.5f * FMath::Cos(2.0f * PI * n / N_1)
107       Выходит из ближайшего цикла или switch — break;
109     Ветка EGrainEnvelopeType::Lanczos
111       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
114         Объявляет — float Arg = PI * (2.0f * n / N_1 - 1.0f);
115         Записывает в Arg значение FMath::Max(SMALL_NUMBER, Arg)
116         Записывает в GrainEnvelope[i] значение FMath::Sin(Arg) / Arg
119       Выходит из ближайшего цикла или switch — break;
121     Ветка EGrainEnvelopeType::Cosine
123       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
125         Записывает в GrainEnvelope[i] значение FMath::Sin(n * PI / N_1)
128       Выходит из ближайшего цикла или switch — break;
130     Ветка EGrainEnvelopeType::CosineSquared
132       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
134         Записывает в GrainEnvelope[i] значение FMath::Sin(n * PI / N_1)
135         Обновляет GrainEnvelope[i] операцией *= с GrainEnvelope[i]
138       Выходит из ближайшего цикла или switch — break;
140     Ветка EGrainEnvelopeType::Welch
142       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
144         Объявляет — float Temp = 0.5f * N_1;
145         Записывает в Temp значение (n - Temp) / Temp
146         Обновляет Temp операцией *= с Temp
148         Записывает в GrainEnvelope[i] значение 1.0f - Temp
151       Выходит из ближайшего цикла или switch — break;
153     Ветка EGrainEnvelopeType::Blackman
155       Объявляет — const float A_0 = 0.42659f;
156       Объявляет — const float A_1 = 0.49656f;
157       Объявляет — const float A_2 = 0.076849f;
159       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
161         Объявляет — const float Theta = 2.0f * PI * n / N_1;
162         Записывает в GrainEnvelope[i] значение A_0 - A_1 * FMath::Cos(Theta) + A_2 * FMath::Cos(2.0f * Theta)
165       Выходит из ближайшего цикла или switch — break;
167     Ветка EGrainEnvelopeType::BlackmanHarris
169       Объявляет — const float A_0 = 0.35875f;
170       Объявляет — const float A_1 = 0.48828f;
171       Объявляет — const float A_2 = 0.14158f;
172       Объявляет — const float A_3 = 0.01168f;
174       Цикл — for (int32 i = 0; i < NumFrames; ++i, n += 1.0f)
176         Объявляет — const float Theta = 2.0f * PI * n / N_1;
177         Записывает в GrainEnvelope[i] значение A_0 - A_1 * FMath::Cos(Theta) + A_2 * FMath::Cos(2.0f * Theta) - A_3 * FMath::Cos(4.0f * Theta)
180       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551196"></a>

## Audio::FGrainEnvelope::GetValue

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 185 · function

```
float Audio::FGrainEnvelope::GetValue(const float Fraction) const
```

AST · строки 185–195

```
187 Объявляет — const int32 NumFrames = GrainEnvelope.Num() - 1;
188 Объявляет — const float Index = Fraction * (float)NumFrames;
189 Объявляет — const int32 PrevIndex = (int32)Index;
190 Объявляет — const int32 NextIndex = FMath::Min(NumFrames, PrevIndex + 1);
191 Объявляет — const float AlphaIndex = Index - (float)PrevIndex;
193 Объявляет — const float* GrainEnvelopePtr = GrainEnvelope.GetData();
194 Возвращает FMath::Lerp(GrainEnvelopePtr[PrevIndex], GrainEnvelopePtr[NextIndex], AlphaIndex)
```

<a id="sym-1551197"></a>

## Audio::FGrain::FGrain

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 197 · function

```
Audio::FGrain::FGrain(const int32 InGrainId,FGranularSynth * InParent)
```

AST · строки 197–221

```
198 Инициализирует — : GrainId(InGrainId) , Parent(InParent) , CurrentPitch(0.0f) , CurrentFrequency(0.0f) , CurrentVolumeScale(0.0f) , CurrentPan(0.0f) , DurationScale(1.0f) , CurrentFrameCount(0) , EndFrameCount(0)
208 Объявляет — const int32 SampleRate = Parent->SampleRate;
210 Вызывает SpeakerMap.Add(0.5f)
211 Вызывает SpeakerMap.Add(0.5f)
214 Вызывает Osc.Init(SampleRate)
217 Вызывает SampleBufferReader.Init(SampleRate)
220 Вызывает SampleBufferReader.SetScrubMode(false)
```

<a id="sym-1551198"></a>

## Audio::FGrain::~FGrain

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 223 · function

```
Audio::FGrain::~FGrain()
```

AST · строки 223–225

```
224 Пустое тело функции.
```

<a id="sym-1551199"></a>

## Audio::FGrain::Play

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 227 · function

```
void Audio::FGrain::Play(const FGrainData & InGrainData)
```

AST · строки 227–275

```
230 Вызывает check(Parent)
232 Записывает в GrainData значение InGrainData
235 Если (Parent->Mode == EGranularSynthMode::Synthesis)
237   Вызывает Osc.Reset()
238   Вызывает Osc.SetType(GrainData.OscType)
239   Вызывает Osc.SetFrequency(GrainData.Frequency)
240   Вызывает Osc.Start()
243 Записывает в CurrentVolumeScale значение GrainData.Volume
244 Записывает в CurrentPan значение GrainData.Pan
245 Записывает в CurrentPitch значение GrainData.PitchScale
246 Записывает в CurrentFrequency значение GrainData.Frequency
249 Записывает в CurrentFrameCount значение 0.0f
250 Записывает в EndFrameCount значение GrainData.DurationSeconds * Parent->SampleRate
252 Вызывает Audio::GetStereoPan(CurrentPan, SpeakerMap[0], SpeakerMap[1])
255 Если (Parent->SampleBuffer.GetData() != nullptr)
257   Объявляет — const int16* Buffer = Parent->SampleBuffer.GetData();
258   Объявляет — const int32 NumBufferSamples = Parent->SampleBuffer.GetNumSamples();
259   Объявляет — const int32 BufferChannels = Parent->SampleBuffer.GetNumChannels();
260   Объявляет — const int32 BufferSampleRate = Parent->SampleBuffer.GetSampleRate();
262   Вызывает SampleBufferReader.ClearBuffer()
264   Вызывает SampleBufferReader.SetBuffer(Buffer, NumBufferSamples, BufferChannels, BufferSampleRate)
267   Вызывает SampleBufferReader.SetPitch(CurrentPitch)
270   Вызывает SampleBufferReader.SeekTime(GrainData.BufferSeekTime, ESeekType::FromBeginning)
273 Вызывает FrameScratch.Reset()
274 Вызывает FrameScratch.AddZeroed(2)
```

<a id="sym-1551200"></a>

## Audio::FGrain::SetOscType

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 277 · function

```
void Audio::FGrain::SetOscType(const EOsc::Type InType)
```

Передаёт управление Osc.SetType с аргументами InType. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает Osc.SetType(InType)
```

<a id="sym-1551201"></a>

## Audio::FGrain::SetOscFrequency

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 282 · function

```
void Audio::FGrain::SetOscFrequency(const float InFrequency)
```

Передаёт управление Osc.SetFrequency с аргументами InFrequency. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает Osc.SetFrequency(InFrequency)
```

<a id="sym-1551202"></a>

## Audio::FGrain::SetOscFrequencyModuation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 287 · function

```
void Audio::FGrain::SetOscFrequencyModuation(const float InFrequencyModulation)
```

Передаёт управление Osc.SetFrequencyMod с аргументами InFrequencyModulation. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает Osc.SetFrequencyMod(InFrequencyModulation)
```

<a id="sym-1551203"></a>

## Audio::FGrain::SetPitchModulation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 292 · function

```
void Audio::FGrain::SetPitchModulation(const float InPitchModulation)
```

AST · строки 292–295

```
294 Вызывает SampleBufferReader.SetPitch(GrainData.PitchScale * GetFrequencyMultiplier(InPitchModulation))
```

<a id="sym-1551204"></a>

## Audio::FGrain::SetVolumeModulation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 297 · function

```
void Audio::FGrain::SetVolumeModulation(const float InVolumeModulation)
```

AST · строки 297–300

```
299 Записывает в CurrentVolumeScale значение GrainData.Volume * (1.0f + InVolumeModulation)
```

<a id="sym-1551205"></a>

## Audio::FGrain::SetPanModulation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 302 · function

```
void Audio::FGrain::SetPanModulation(const float InPanModulation)
```

AST · строки 302–317

```
304 Записывает в CurrentPan значение GrainData.Pan * (1.0f + InPanModulation)
306 Если (CurrentPan < -1.0f)
308   Обновляет CurrentPan операцией += с 1.0f
311 Если (CurrentPan > 1.0f)
313   Обновляет CurrentPan операцией -= с 1.0f
316 Вызывает Audio::GetStereoPan(CurrentPan, SpeakerMap[0], SpeakerMap[1])
```

<a id="sym-1551206"></a>

## Audio::FGrain::SetDurationScale

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 319 · function

```
void Audio::FGrain::SetDurationScale(const float InDurationScale)
```

AST · строки 319–322

```
321 Записывает в DurationScale значение FMath::Max(InDurationScale, 0.0f)
```

<a id="sym-1551207"></a>

## Audio::FGrain::IsDone

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 324 · function

```
bool Audio::FGrain::IsDone() const
```

Результат определяет оператор >= для левого операнда CurrentFrameCount и правого операнда EndFrameCount.

AST · строки 324–327

```
326 Возвращает CurrentFrameCount >= EndFrameCount
```

<a id="sym-1551208"></a>

## Audio::FGrain::GetEnvelopeValue

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 329 · function

```
float Audio::FGrain::GetEnvelopeValue()
```

AST · строки 329–344

```
331 Если (CurrentFrameCount <= EndFrameCount)
333   Объявляет — const float DurationFraction = CurrentFrameCount / EndFrameCount;
334   Вызывает check(DurationFraction <= 1.0f)
337   Обновляет CurrentFrameCount операцией += с DurationScale
339   Возвращает CurrentVolumeScale * Parent->GrainEnvelope.GetValue(DurationFraction)
343 Возвращает 0.0f
```

<a id="sym-1551209"></a>

## Audio::FGrain::GenerateFrame

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 346 · function

```
bool Audio::FGrain::GenerateFrame(float * OutStereoFrame)
```

AST · строки 346–373

```
348 Если (Parent->Mode == EGranularSynthMode::Granulation)
351   Вызывает SampleBufferReader.Generate(FrameScratch.GetData(), 1, 2, true)
352   Объявляет — const float EnvelopeValue = GetEnvelopeValue();
354   Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
357     Обновляет OutStereoFrame[Channel] операцией += с EnvelopeValue * FrameScratch[Channel] * SpeakerMap[Channel]
360 Иначе
363   Объявляет — const float NextSample = GetEnvelopeValue() * Osc.Generate();
365   Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
368     Обновляет OutStereoFrame[Channel] операцией += с NextSample * SpeakerMap[Channel]
372 Возвращает CurrentFrameCount > EndFrameCount
```

<a id="sym-1551210"></a>

## Audio::FGranularSynth::FGranularSynth

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 375 · function

```
Audio::FGranularSynth::FGranularSynth()
```

AST · строки 375–392

```
376 Инициализирует — : SampleRate(0) , NumChannels(0) , Mode(EGranularSynthMode::Synthesis) , GrainOscType(EOsc::NumOscTypes) , GrainEnvelopeType(EGrainEnvelopeType::Count) , GrainsPerSecond(1.0f) , GrainProbability(1.0f) , CurrentSpawnFrameCount(0) , NextSpawnFrame(0) , NoteDurationFrameCount(0) , NoteDurationFrameEnd(0) , CurrentPlayHeadFrame(0.0f) , PlaybackSpeed(1.0f) , NumActiveGrains(0) , bScrubMode(false)
391 Пустое тело функции.
```

<a id="sym-1551211"></a>

## Audio::FGranularSynth::~FGranularSynth

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 394 · function

```
Audio::FGranularSynth::~FGranularSynth()
```

AST · строки 394–397

```
395 Пустое тело функции.
```

<a id="sym-1551212"></a>

## Audio::FGranularSynth::Init

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 399 · function

```
void Audio::FGranularSynth::Init(const int32 InSampleRate,const int32 InNumInitialGrains)
```

AST · строки 399–457

```
402 Вызывает check(SampleRate == 0)
405 Записывает в SampleRate значение InSampleRate
408 Записывает в NumChannels значение 2
410 Записывает в Mode значение EGranularSynthMode::Granulation
412 Вызывает GainEnv.Init(SampleRate)
414 Вызывает Amp.Init()
415 Вызывает Amp.SetGain(1.0f)
417 Вызывает DynamicsProcessor.Init(SampleRate, 2)
419 Вызывает DynamicsProcessor.SetLookaheadMsec(3.0f)
420 Вызывает DynamicsProcessor.SetAttackTime(5.0f)
421 Вызывает DynamicsProcessor.SetReleaseTime(100.0f)
422 Вызывает DynamicsProcessor.SetThreshold(-15.0f)
423 Вызывает DynamicsProcessor.SetRatio(5.0f)
424 Вызывает DynamicsProcessor.SetKneeBandwidth(10.0f)
425 Вызывает DynamicsProcessor.SetInputGain(0.0f)
426 Вызывает DynamicsProcessor.SetOutputGain(0.0f)
427 Вызывает DynamicsProcessor.SetChannelLinkMode(EDynamicsProcessorChannelLinkMode::Average)
428 Вызывает DynamicsProcessor.SetAnalogMode(true)
429 Вызывает DynamicsProcessor.SetPeakMode(EPeakMode::Peak)
430 Вызывает DynamicsProcessor.SetProcessingMode(EDynamicsProcessingMode::Compressor)
433 Вызывает SetGrainsPerSecond(20.0f)
434 Вызывает SetGrainProbability(1.0f)
435 Вызывает SetGrainEnvelopeType(EGrainEnvelopeType::Gaussian)
436 Вызывает SetGrainOscType(EOsc::Saw)
437 Вызывает SetGrainDuration(0.1f, {-0.01f, 0.01f})
438 Вызывает SetGrainPitch(1.0f, {0.9f, 1.1f})
439 Вызывает SetGrainFrequency(440.0f)
440 Вызывает SetGrainVolume(1.0f, {0.9f, 1.1f})
441 Вызывает SetGrainPan(0.5f, {0-.1f, 0.1f})
443 Вызывает SetAttackTime(100.0f)
444 Вызывает SetDecayTime(20.0f)
445 Вызывает SetSustainGain(1.0f)
446 Вызывает SetReleaseTime(500.0f)
448 Вызывает SeekingPlayheadTimeFrame.Init(SampleRate)
449 Вызывает SeekingPlayheadTimeFrame.SetValue(CurrentPlayHeadFrame)
452 Цикл — for (int32 i = 0; i < InNumInitialGrains; ++i)
454   Вызывает GrainPool.Add(FGrain(i, this))
455   Вызывает FreeGrains.Add(i)
```

<a id="sym-1551213"></a>

## Audio::FGranularSynth::LoadSampleBuffer

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 459 · function

```
void Audio::FGranularSynth::LoadSampleBuffer(const TSampleBuffer<int16> & InSampleBuffer)
```

Выполняет присваивание SampleBuffer из InSampleBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 459–462

```
461 Записывает в SampleBuffer значение InSampleBuffer
```

<a id="sym-1551214"></a>

## Audio::FGranularSynth::NoteOn

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 464 · function

```
void Audio::FGranularSynth::NoteOn(const uint32 InMidiNote,const float InVelocity,const float InDurationSec)
```

AST · строки 464–488

```
467 Вызывает GainEnv.Start()
468 Вызывает Amp.Reset()
469 Вызывает Amp.SetGain(1.0f)
470 Вызывает Amp.SetVelocity(InVelocity)
471 Вызывает Amp.SetGainEnv(1.0f)
472 Вызывает Amp.Update()
475 Записывает в CurrentSpawnFrameCount значение NextSpawnFrame
477 Если (InDurationSec > 0.0f)
479   Записывает в NoteDurationFrameCount значение 0
480   Записывает в NoteDurationFrameEnd значение (int32)(SampleRate * InDurationSec)
482 Иначе
484   Записывает в NoteDurationFrameEnd значение INDEX_NONE
487 Вызывает SetGrainFrequency(GetFrequencyFromMidi(InMidiNote))
```

<a id="sym-1551215"></a>

## Audio::FGranularSynth::NoteOff

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 490 · function

```
void Audio::FGranularSynth::NoteOff(const uint32 InMidiNote,const bool bKill)
```

AST · строки 490–500

```
492 Если (bKill)
494   Вызывает GainEnv.Kill()
496 Иначе
498   Вызывает GainEnv.Stop()
```

<a id="sym-1551216"></a>

## Audio::FGranularSynth::SetAttackTime

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 502 · function

```
void Audio::FGranularSynth::SetAttackTime(const float InAttackTimeMSec)
```

Передаёт управление GainEnv.SetAttackTime с аргументами InAttackTimeMSec. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает GainEnv.SetAttackTime(InAttackTimeMSec)
```

<a id="sym-1551217"></a>

## Audio::FGranularSynth::SetDecayTime

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 507 · function

```
void Audio::FGranularSynth::SetDecayTime(const float InDecayTimeSec)
```

Передаёт управление GainEnv.SetDecayTime с аргументами InDecayTimeSec. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает GainEnv.SetDecayTime(InDecayTimeSec)
```

<a id="sym-1551218"></a>

## Audio::FGranularSynth::SetReleaseTime

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 512 · function

```
void Audio::FGranularSynth::SetReleaseTime(const float InReleaseTimeSec)
```

Передаёт управление GainEnv.SetReleaseTime с аргументами InReleaseTimeSec. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает GainEnv.SetReleaseTime(InReleaseTimeSec)
```

<a id="sym-1551219"></a>

## Audio::FGranularSynth::SetSustainGain

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 517 · function

```
void Audio::FGranularSynth::SetSustainGain(const float InSustainGain)
```

Передаёт управление GainEnv.SetSustainGain с аргументами InSustainGain. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает GainEnv.SetSustainGain(InSustainGain)
```

<a id="sym-1551220"></a>

## Audio::FGranularSynth::SeekTime

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 522 · function

```
void Audio::FGranularSynth::SeekTime(const float InTimeSec,const float LerpTimeSec,const ESeekType::Type InSeekType)
```

AST · строки 522–557

```
524 Если (SampleBuffer.GetData() != nullptr)
526   Объявляет — float TargetPlayheadFrame = 0.0f;
528   Если (InSeekType == ESeekType::FromBeginning)
530     Записывает в TargetPlayheadFrame значение InTimeSec * SampleRate
532   Иначе
532     Если (InSeekType == ESeekType::FromEnd)
534       Объявляет — float NumFrames = (float)SampleBuffer.GetNumFrames();
535       Вызывает check(NumFrames > 0.0f)
537       Записывает в TargetPlayheadFrame значение NumFrames - InTimeSec * SampleRate
539     Иначе
541       Записывает в TargetPlayheadFrame значение CurrentPlayHeadFrame + InTimeSec * SampleRate
544   Если (LerpTimeSec == 0.0f)
546     Записывает в CurrentPlayHeadFrame значение GetWrappedPlayheadPosition(TargetPlayheadFrame)
547     Вызывает SeekingPlayheadTimeFrame.SetValue(CurrentPlayHeadFrame)
549   Иначе
554     Вызывает SeekingPlayheadTimeFrame.SetValue(TargetPlayheadFrame, LerpTimeSec)
```

<a id="sym-1551221"></a>

## Audio::FGranularSynth::SetScrubMode

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 559 · function

```
void Audio::FGranularSynth::SetScrubMode(const bool bInScrubMode)
```

Выполняет присваивание bScrubMode из bInScrubMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–562

```
561 Записывает в bScrubMode значение bInScrubMode
```

<a id="sym-1551222"></a>

## Audio::FGranularSynth::GetWrappedPlayheadPosition

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 564 · function

```
float Audio::FGranularSynth::GetWrappedPlayheadPosition(float PlayheadFrame)
```

AST · строки 564–579

```
566 Объявляет — float NumFrames = (float)SampleBuffer.GetNumFrames();
567 Вызывает check(NumFrames > 0.0f)
568 Цикл с условием — while (PlayheadFrame < 0.0f)
570   Обновляет PlayheadFrame операцией += с NumFrames
573 Цикл с условием — while (PlayheadFrame >= NumFrames)
575   Обновляет PlayheadFrame операцией -= с NumFrames
578 Возвращает PlayheadFrame
```

<a id="sym-1551223"></a>

## Audio::FGranularSynth::SetPlaybackSpeed

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 581 · function

```
void Audio::FGranularSynth::SetPlaybackSpeed(const float InPlaybackSpeed)
```

Выполняет присваивание PlaybackSpeed из InPlaybackSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 581–584

```
583 Записывает в PlaybackSpeed значение InPlaybackSpeed
```

<a id="sym-1551224"></a>

## Audio::FGranularSynth::SpawnGrain

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 586 · function

```
void Audio::FGranularSynth::SpawnGrain()
```

AST · строки 586–620

```
589 Объявляет — int32 FreeGrainId = INDEX_NONE;
590 Объявляет — FGrain* NewActiveGrain = nullptr;
591 Если (FreeGrains.Num() > 0)
593   Записывает в FreeGrainId значение FreeGrains.Pop()
595 Иначе
598   Записывает в FreeGrainId значение GrainPool.Add(FGrain(GrainPool.Num(), this))
601 Вызывает check(FreeGrainId != INDEX_NONE)
602 Записывает в NewActiveGrain значение &GrainPool[FreeGrainId]
605 Вызывает ActiveGrains.Add(FreeGrainId)
608 Объявляет — FGrainData GrainData;
611 Записывает в GrainData.BufferSeekTime значение CurrentPlayHeadFrame / SampleRate
612 Записывает в GrainData.DurationSeconds значение 0.001f * FMath::Max(5.0f, Duration.GetValue())
613 Записывает в GrainData.Frequency значение Frequency.GetValue()
614 Записывает в GrainData.PitchScale значение Pitch.GetValue()
615 Записывает в GrainData.Pan значение Pan.GetValue()
616 Записывает в GrainData.Volume значение Volume.GetValue()
619 Вызывает NewActiveGrain->Play(GrainData)
```

<a id="sym-1551225"></a>

## Audio::FGranularSynth::SetGrainsPerSecond

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 622 · function

```
void Audio::FGranularSynth::SetGrainsPerSecond(const float NumberOfGrainsPerSecond)
```

AST · строки 622–636

```
624 Записывает в GrainsPerSecond значение FMath::Max(NumberOfGrainsPerSecond, 0.0f)
627 Если (GrainsPerSecond > 0.0f)
630   Записывает в NextSpawnFrame значение (int32)(SampleRate / GrainsPerSecond)
632 Иначе
634   Записывает в NextSpawnFrame значение INDEX_NONE
```

<a id="sym-1551226"></a>

## Audio::FGranularSynth::SetGrainProbability

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 638 · function

```
void Audio::FGranularSynth::SetGrainProbability(const float InGrainProbability)
```

Выполняет присваивание GrainProbability из InGrainProbability. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 638–641

```
640 Записывает в GrainProbability значение InGrainProbability
```

<a id="sym-1551227"></a>

## Audio::FGranularSynth::SetGrainEnvelopeType

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 643 · function

```
void Audio::FGranularSynth::SetGrainEnvelopeType(const EGrainEnvelopeType InGrainEnvelopeType)
```

AST · строки 643–652

```
645 Если (InGrainEnvelopeType != GrainEnvelopeType)
647   Записывает в GrainEnvelopeType значение InGrainEnvelopeType
650   Вызывает GrainEnvelope.GenerateEnvelope(GrainEnvelopeType, 1024)
```

<a id="sym-1551228"></a>

## Audio::FGranularSynth::SetGrainOscType

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 654 · function

```
void Audio::FGranularSynth::SetGrainOscType(const EOsc::Type InGrainOscType)
```

AST · строки 654–665

```
656 Если (InGrainOscType != GrainOscType)
658   Записывает в GrainOscType значение InGrainOscType
660   Перебор — for (int32 GrainId : ActiveGrains)
662     Вызывает GrainPool[GrainId].SetOscType(InGrainOscType)
```

<a id="sym-1551229"></a>

## Audio::FGranularSynth::SetGrainVolume

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 667 · function

```
void Audio::FGranularSynth::SetGrainVolume(const float BaseVolume,const FVector2D VolumeRange)
```

AST · строки 667–671

```
669 Записывает в Volume.Base значение BaseVolume
670 Записывает в Volume.Range значение VolumeRange
```

<a id="sym-1551230"></a>

## Audio::FGranularSynth::SetGrainVolumeModulation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 673 · function

```
void Audio::FGranularSynth::SetGrainVolumeModulation(const float InVolumeModulation)
```

AST · строки 673–684

```
675 Если (InVolumeModulation != Volume.Modulation)
677   Записывает в Volume.Modulation значение InVolumeModulation
679   Перебор — for (int32 GrainId : ActiveGrains)
681     Вызывает GrainPool[GrainId].SetVolumeModulation(InVolumeModulation)
```

<a id="sym-1551231"></a>

## Audio::FGranularSynth::SetGrainPitch

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 686 · function

```
void Audio::FGranularSynth::SetGrainPitch(const float BasePitch,const FVector2D PitchRange)
```

AST · строки 686–690

```
688 Записывает в Pitch.Base значение BasePitch
689 Записывает в Pitch.Range значение PitchRange
```

<a id="sym-1551232"></a>

## Audio::FGranularSynth::SetGrainFrequency

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 692 · function

```
void Audio::FGranularSynth::SetGrainFrequency(const float InFrequency,const FVector2D InFrequencyRange)
```

AST · строки 692–696

```
694 Записывает в Frequency.Base значение InFrequency
695 Записывает в Frequency.Range значение InFrequencyRange
```

<a id="sym-1551233"></a>

## Audio::FGranularSynth::SetGrainFrequencyModulation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 698 · function

```
void Audio::FGranularSynth::SetGrainFrequencyModulation(const float InFrequencyModulation)
```

AST · строки 698–709

```
700 Если (InFrequencyModulation != Frequency.Modulation)
702   Записывает в Frequency.Modulation значение InFrequencyModulation
704   Перебор — for (int32 GrainId : ActiveGrains)
706     Вызывает GrainPool[GrainId].SetOscFrequencyModuation(InFrequencyModulation)
```

<a id="sym-1551234"></a>

## Audio::FGranularSynth::SetGrainPitchModulation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 711 · function

```
void Audio::FGranularSynth::SetGrainPitchModulation(const float InPitchModulation)
```

AST · строки 711–722

```
713 Если (InPitchModulation != Pitch.Modulation)
715   Записывает в Pitch.Modulation значение InPitchModulation
717   Перебор — for (int32 GrainId : ActiveGrains)
719     Вызывает GrainPool[GrainId].SetPitchModulation(InPitchModulation)
```

<a id="sym-1551235"></a>

## Audio::FGranularSynth::SetGrainPan

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 724 · function

```
void Audio::FGranularSynth::SetGrainPan(const float BasePan,const FVector2D PanRange)
```

AST · строки 724–728

```
726 Записывает в Pan.Base значение BasePan
727 Записывает в Pan.Range значение PanRange
```

<a id="sym-1551236"></a>

## Audio::FGranularSynth::SetGrainPanModulation

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 730 · function

```
void Audio::FGranularSynth::SetGrainPanModulation(const float InPanModulation)
```

AST · строки 730–741

```
732 Если (InPanModulation != Pan.Modulation)
734   Записывает в Pan.Modulation значение InPanModulation
736   Перебор — for (int32 GrainId : ActiveGrains)
738     Вызывает GrainPool[GrainId].SetPanModulation(InPanModulation)
```

<a id="sym-1551237"></a>

## Audio::FGranularSynth::SetGrainDuration

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 743 · function

```
void Audio::FGranularSynth::SetGrainDuration(const float BaseDurationMsec,const FVector2D DurationRange)
```

AST · строки 743–747

```
745 Записывает в Duration.Base значение BaseDurationMsec
746 Записывает в Duration.Range значение DurationRange
```

<a id="sym-1551238"></a>

## Audio::FGranularSynth::SetGrainDurationScale

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 749 · function

```
void Audio::FGranularSynth::SetGrainDurationScale(const float InDurationScale)
```

AST · строки 749–760

```
751 Если (InDurationScale != Duration.Modulation)
753   Записывает в Duration.Modulation значение InDurationScale
755   Перебор — for (int32 GrainId : ActiveGrains)
757     Вызывает GrainPool[GrainId].SetDurationScale(InDurationScale)
```

<a id="sym-1551239"></a>

## Audio::FGranularSynth::GetNumActiveGrains

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 762 · function

```
int32 Audio::FGranularSynth::GetNumActiveGrains() const
```

AST · строки 762–765

```
764 Возвращает NumActiveGrains
```

<a id="sym-1551240"></a>

## Audio::FGranularSynth::GetCurrentPlayheadTime

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 767 · function

```
float Audio::FGranularSynth::GetCurrentPlayheadTime() const
```

AST · строки 767–770

```
769 Возвращает CurrentPlayHeadFrame
```

<a id="sym-1551241"></a>

## Audio::FGranularSynth::GetSampleDuration

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 772 · function

```
float Audio::FGranularSynth::GetSampleDuration() const
```

Возвращает результат SampleBuffer.GetSampleDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает SampleBuffer.GetSampleDuration()
```

<a id="sym-1551242"></a>

## Audio::FGranularSynth::Generate

Source/Runtime/SignalProcessing/Private/Granulator.cpp, строка 777 · function

```
void Audio::FGranularSynth::Generate(float * OutAudiobuffer,const int32 NumFrames)
```

AST · строки 777–872

```
779 Вызывает FMemory::Memzero(OutAudiobuffer, NumFrames * sizeof(float))
781 Если (SampleBuffer.GetData() == nullptr)
783   Завершает вызов без значения
787 Если (GainEnv.IsDone())
789   Завершает вызов без значения
792 Записывает в NumActiveGrains значение ActiveGrains.Num()
794 Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
798   Если (GrainsPerSecond > 0.0f && CurrentSpawnFrameCount++ >= NextSpawnFrame)
801     Записывает в CurrentSpawnFrameCount значение 0
804     Если (FMath::FRand() < GrainProbability)
807       Вызывает SpawnGrain()
812   Объявляет — const int32 SampleIndex = 2 * Frame;
813   Объявляет — float* FrameBuffer = &OutAudiobuffer[SampleIndex];
815   Вызывает DeadGrains.Reset()
818   Перебор — for (int32 GrainId : ActiveGrains)
820     Если (GrainPool[GrainId].GenerateFrame(FrameBuffer))
822       Вызывает DeadGrains.Add(GrainId)
827   Вызывает Amp.Update()
828   Вызывает Amp.ProcessAudio(FrameBuffer[0], FrameBuffer[1], &FrameBuffer[0], &FrameBuffer[1])
830   Вызывает DynamicsProcessor.ProcessAudio(FrameBuffer, 2, FrameBuffer)
832   Объявляет — const float NewEnvelopeValue = GainEnv.Generate();
834   Обновляет FrameBuffer[0] операцией *= с NewEnvelopeValue
835   Обновляет FrameBuffer[1] операцией *= с NewEnvelopeValue
838   Перебор — for (int32 DeadGrainId : DeadGrains)
840     Вызывает ActiveGrains.Remove(DeadGrainId)
841     Вызывает FreeGrains.Add(DeadGrainId)
844   Если (Mode == EGranularSynthMode::Granulation)
847     Если (!SeekingPlayheadTimeFrame.IsDone())
849       Объявляет — const float NewPlayheadFrame = SeekingPlayheadTimeFrame.GetNextValue();
851       Записывает в CurrentPlayHeadFrame значение GetWrappedPlayheadPosition(NewPlayheadFrame)
853     Иначе
855       Если (!bScrubMode)
858         Обновляет CurrentPlayHeadFrame операцией += с PlaybackSpeed
861         Записывает в CurrentPlayHeadFrame значение GetWrappedPlayheadPosition(CurrentPlayHeadFrame)
867   Если (NoteDurationFrameEnd != INDEX_NONE && NoteDurationFrameCount++ >= NoteDurationFrameEnd)
869     Вызывает GainEnv.Stop()
```

<a id="sym-1551243"></a>

## Audio::IAudioEncoder::IAudioEncoder

Source/Runtime/SignalProcessing/Private/IAudioEncoder.cpp, строка 5 · function

```
Audio::IAudioEncoder::IAudioEncoder(uint32 AudioBufferSlack,uint32 DataBufferSlack)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-1551244"></a>

## Audio::IAudioEncoder::~IAudioEncoder

Source/Runtime/SignalProcessing/Private/IAudioEncoder.cpp, строка 11 · function

```
Audio::IAudioEncoder::~IAudioEncoder()
```

Границы Ctags · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1551245"></a>

## Audio::IAudioEncoder::PushAudio

Source/Runtime/SignalProcessing/Private/IAudioEncoder.cpp, строка 15 · function

```
bool Audio::IAudioEncoder::PushAudio(const float * InBuffer,int32 NumSamples,bool bEncodeIfPossible)
```

Границы Ctags · строки 15–35

```
17 Если (UncompressedAudioBuffer.Remainder() < (uint32) NumSamples)
19   Вызывает ensureAlwaysMsgf(false, TEXT("Not enough space. Please construct IAudioEncoder with a larager value for AudioBufferSlack"))
20   Возвращает false
22 Иначе
24   Вызывает UncompressedAudioBuffer.Push(InBuffer, NumSamples)
27 Если (bEncodeIfPossible)
29   Возвращает EncodeIfPossible()
31 Иначе
33   Возвращает true
```

<a id="sym-1551246"></a>

## Audio::IAudioEncoder::PopData

Source/Runtime/SignalProcessing/Private/IAudioEncoder.cpp, строка 37 · function

```
int32 Audio::IAudioEncoder::PopData(uint8 * OutData,int32 DataSize)
```

Границы Ctags · строки 37–44

```
39 Объявляет — int32 Result = CompressedDataBuffer.Pop(OutData, DataSize);
43 Возвращает Result
```

<a id="sym-1551247"></a>

## Audio::IAudioEncoder::EncodeIfPossible

Source/Runtime/SignalProcessing/Private/IAudioEncoder.cpp, строка 46 · function

```
bool Audio::IAudioEncoder::EncodeIfPossible()
```

Границы Ctags · строки 46–69

```
48 Цикл с условием — while (UncompressedAudioBuffer.Num() > SamplesRequiredPerEncode())
50   Вызывает CurrentAudioBuffer.Reset()
51   Вызывает CurrentAudioBuffer.AddUninitialized(SamplesRequiredPerEncode())
52   Вызывает UncompressedAudioBuffer.Pop(CurrentAudioBuffer.GetData(), CurrentAudioBuffer.Num())
54   Вызывает CurrentCompressedBuffer.Reset()
55   Если (!EncodeChunk(CurrentAudioBuffer, CurrentCompressedBuffer))
57     Вызывает ensureAlwaysMsgf(false, TEXT("Encode failed!"))
58     Возвращает false
60   Иначе
62     Объявляет — int32 Result = CompressedDataBuffer.Push(CurrentCompressedBuffer.GetData(), CurrentCompressedBuffer.Num());
63     Вызывает ensureAlwaysMsgf(Result == CurrentCompressedBuffer.Num(), TEXT("Compressed Data Buffer full. Please construct IAudioEncoder with a larger value for DataBufferSlack or call PopData more often."))
64     Выходит из ближайшего цикла или switch — break;
68 Возвращает true
```

<a id="sym-1551248"></a>

## Audio::IAudioEncoder::Finalize

Source/Runtime/SignalProcessing/Private/IAudioEncoder.cpp, строка 71 · function

```
int64 Audio::IAudioEncoder::Finalize()
```

Границы Ctags · строки 71–87

```
74 Вызывает EncodeIfPossible()
76 Вызывает CurrentCompressedBuffer.Reset()
77 Вызывает EndFile(CurrentCompressedBuffer)
79 Объявляет — int32 Remainder = CompressedDataBuffer.Push(CurrentCompressedBuffer.GetData(), CurrentCompressedBuffer.Num());
80 Если (Remainder < 0)
82   Вызывает ensureAlwaysMsgf(false, TEXT("Insufficient slack for header! Please use a larger value for DataBufferSlack."))
83   Возвращает Remainder
86 Возвращает CompressedDataBuffer.Num()
```

<a id="sym-1551249"></a>

## Audio::IAudioEncoder::Init

Source/Runtime/SignalProcessing/Private/IAudioEncoder.cpp, строка 89 · function

```
void Audio::IAudioEncoder::Init(const FSoundQualityInfo & InQualityInfo)
```

Границы Ctags · строки 89–94

```
91 Вызывает StartFile(InQualityInfo, CurrentCompressedBuffer)
92 Объявляет — int32 Remainder = CompressedDataBuffer.Push(CurrentCompressedBuffer.GetData(), CurrentCompressedBuffer.Num());
93 Вызывает checkf(Remainder > 0, TEXT("Insufficient slack for header! Please use a larger value for DataBufferSlack."))
```

<a id="sym-1551250"></a>

## Audio::FIntegerDelay::FIntegerDelay

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 8 · function

```
Audio::FIntegerDelay::FIntegerDelay(int32 InMaxNumDelaySamplesSamples,int32 InNumDelaySamples,int32 InNumInternalBufferSamples)
```

AST · строки 8–25

```
9 Инициализирует — : MaxNumDelaySamples(InMaxNumDelaySamplesSamples) , NumDelaySamples(0) , NumDelayLineOffsetSamples(0) , NumBufferOffsetSamples(0) , NumInternalBufferSamples(InNumInternalBufferSamples)
17 Объявляет — const int32 SampleCapacity = (2 * MaxNumDelaySamples) + NumInternalBufferSamples;
18 Объявляет — const int32 MaxNumInspectSamples = MaxNumDelaySamples + NumInternalBufferSamples;
19 Объявляет — const uint32 ByteAlignment = sizeof(float);
20 Записывает в DelayLine значение MakeUnique<FAlignedBlockBuffer>(SampleCapacity, MaxNumInspectSamples, ByteAlignment)
21 Вызывает DelayLine->AddZeros(MaxNumDelaySamples)
24 Вызывает SetDelayLengthSamples(InNumDelaySamples)
```

<a id="sym-1551251"></a>

## Audio::FIntegerDelay::~FIntegerDelay

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 29 · function

```
Audio::FIntegerDelay::~FIntegerDelay()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1551252"></a>

## Audio::FIntegerDelay::SetDelayLengthSamples

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 32 · function

```
void Audio::FIntegerDelay::SetDelayLengthSamples(int32 InNumDelaySamples)
```

AST · строки 32–57

```
34 Вызывает checkf(InNumDelaySamples <= MaxNumDelaySamples, TEXT("InNumDelaySamples must be less than or equal to MaxNumDelaySamples"))
35 Вызывает checkf(InNumDelaySamples >= 0, TEXT("InNumDelaySamples must be greater than or equal to 0"))
37 Если (InNumDelaySamples > MaxNumDelaySamples)
39   Записывает в InNumDelaySamples значение MaxNumDelaySamples
41 Иначе
41   Если (InNumDelaySamples < 0)
43     Записывает в InNumDelaySamples значение 0
46 Записывает в NumDelaySamples значение InNumDelaySamples
50 Записывает в NumDelayLineOffsetSamples значение MaxNumDelaySamples - NumDelaySamples
51 Записывает в NumBufferOffsetSamples значение 0
52 Цикл с условием — while (0 != (NumDelayLineOffsetSamples % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER))
54   Операция — NumDelayLineOffsetSamples--
55   Операция — NumBufferOffsetSamples++
```

<a id="sym-1551253"></a>

## Audio::FIntegerDelay::Reset

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 60 · function

```
void Audio::FIntegerDelay::Reset()
```

AST · строки 60–64

```
62 Вызывает DelayLine->ClearSamples()
63 Вызывает DelayLine->AddZeros(MaxNumDelaySamples)
```

<a id="sym-1551254"></a>

## Audio::FIntegerDelay::GetNumDelaySamples

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 67 · function

```
int32 Audio::FIntegerDelay::GetNumDelaySamples() const
```

AST · строки 67–70

```
69 Возвращает NumDelaySamples
```

<a id="sym-1551255"></a>

## Audio::FIntegerDelay::ProcessAudio

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 72 · function

```
void Audio::FIntegerDelay::ProcessAudio(const Audio::FAlignedFloatBuffer & InSamples,Audio::FAlignedFloatBuffer & OutSamples)
```

AST · строки 72–80

```
75 Объявляет — const int32 Num = InSamples.Num();
76 Вызывает OutSamples.Reset(Num)
77 Вызывает OutSamples.AddUninitialized(Num)
79 Вызывает ProcessAudio(TArrayView<const float>(InSamples.GetData(), InSamples.Num()), TArrayView<float>(OutSamples.GetData(), OutSamples.Num()))
```

<a id="sym-1551256"></a>

## Audio::FIntegerDelay::ProcessAudio

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 82 · function

```
void Audio::FIntegerDelay::ProcessAudio(TArrayView<const float> InSamples,TArrayView<float> OutSamples)
```

AST · строки 82–100

```
84 Вызывает check(InSamples.Num() == OutSamples.Num())
86 Объявляет — const int32 InNum = InSamples.Num();
87 Объявляет — const float* InSampleData = InSamples.GetData();
88 Объявляет — float* OutSampleData = OutSamples.GetData();
91 Объявляет — int32 LeftOver = InNum;
92 Объявляет — int32 BufferPos = 0;
93 Цикл с условием — while (LeftOver > 0)
95   Объявляет — int32 NumToProcess = FMath::Min(LeftOver, NumInternalBufferSamples);
96   Вызывает ProcessAudioBlock(&InSampleData[BufferPos], NumToProcess, &OutSampleData[BufferPos])
97   Обновляет BufferPos операцией += с NumToProcess
98   Обновляет LeftOver операцией -= с NumToProcess
```

<a id="sym-1551257"></a>

## Audio::FIntegerDelay::ProcessAudioBlock

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 102 · function

```
void Audio::FIntegerDelay::ProcessAudioBlock(const float * InSamples,const int32 InNum,float * OutSamples)
```

AST · строки 102–114

```
105 Вызывает DelayLine->AddSamples(InSamples, InNum)
108 Объявляет — const float* DelayData = DelayLine->InspectSamples(InNum + NumBufferOffsetSamples, NumDelayLineOffsetSamples);
110 Вызывает FMemory::Memcpy(OutSamples, &DelayData[NumBufferOffsetSamples], InNum * sizeof(float))
113 Вызывает DelayLine->RemoveSamples(InNum)
```

<a id="sym-1551258"></a>

## Audio::FIntegerDelay::PeekDelayLine

Source/Runtime/SignalProcessing/Private/IntegerDelay.cpp, строка 116 · function

```
void Audio::FIntegerDelay::PeekDelayLine(int32 InNum,Audio::FAlignedFloatBuffer & OutSamples)
```

AST · строки 116–131

```
118 Объявляет — int32 NumToInspect = FMath::Min(DelayLine->GetNumAvailable(), NumDelaySamples);
119 Записывает в NumToInspect значение FMath::Min(InNum, NumToInspect)
121 Объявляет — const float* DelaySamples = DelayLine->InspectSamples(NumToInspect);
122 Если (nullptr == DelaySamples)
124   Вызывает OutSamples.Reset(0)
125   Завершает вызов без значения
128 Вызывает OutSamples.Reset(NumToInspect)
129 Вызывает OutSamples.AddUninitialized(NumToInspect)
130 Вызывает FMemory::Memcpy(OutSamples.GetData(), DelaySamples, NumToInspect * sizeof(float))
```

<a id="sym-1551259"></a>

## Audio::FLinearPitchShifter::FLinearPitchShifter

Source/Runtime/SignalProcessing/Private/InterpolatedLinearPitchShifter.cpp, строка 7 · function

```
Audio::FLinearPitchShifter::FLinearPitchShifter(int32 InNumChannels)
```

Передаёт управление Reset с аргументами InNumChannels, 0.f, 64. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает Reset(InNumChannels, 0.f, 64)
```

<a id="sym-1551260"></a>

## Audio::FLinearPitchShifter::Reset

Source/Runtime/SignalProcessing/Private/InterpolatedLinearPitchShifter.cpp, строка 12 · function

```
void Audio::FLinearPitchShifter::Reset(int32 InNumChannels,float InInitialPitchShiftSemitones,int32 InInterpLengthFrames)
```

AST · строки 12–26

```
14 Записывает в NumChannels значение InNumChannels
15 Записывает в InterpLengthFrames значение InInterpLengthFrames
16 Записывает в InterpFramesRemaining значение 0
17 Вызывает PitchShiftRatio.SetValue(FMath::Pow(2.0f, InInitialPitchShiftSemitones / 12.0f), 0)
19 Вызывает PreviousFrame.Reset()
20 Если (NumChannels > 0)
22   Вызывает PreviousFrame.AddZeroed(NumChannels)
25 Записывает в CurrentIndex значение 0.f
```

<a id="sym-1551261"></a>

## Audio::FLinearPitchShifter::ProcessAudio

Source/Runtime/SignalProcessing/Private/InterpolatedLinearPitchShifter.cpp, строка 28 · function

```
int32 Audio::FLinearPitchShifter::ProcessAudio(const TArrayView<float> InputBuffer,Audio::TCircularAudioBuffer<float> & OutputBuffer)
```

AST · строки 28–108

```
30 Объявляет — const int32 NumInputFrames = InputBuffer.Num() / NumChannels;
31 Объявляет — int32 OutputFramesRendered = 0;
32 Объявляет — const float* InputBufferData = InputBuffer.GetData();
33 Объявляет — float* PreviousFrameData = PreviousFrame.GetData();
35 Если (0 == NumInputFrames)
37   Возвращает 0
43 Вызывает check(CurrentIndex >= -1.f)
44 Вызывает check(PreviousFrame.Num() == NumChannels)
48 Цикл с условием — while (CurrentIndex < 0.0f)
50   Объявляет — const float Alpha = CurrentIndex + 1.f;
51   Цикл — for (int32 Chan = 0; Chan < NumChannels; ++Chan)
53     Объявляет — const float A = PreviousFrameData[Chan];
54     Объявляет — const float B = InputBufferData[Chan];
55     Вызывает OutputBuffer.Push(FMath::Lerp(A, B, Alpha))
58   Обновляет CurrentIndex операцией += с GetNextIndexDelta()
59   Операция — ++OutputFramesRendered
65 Если (!InterpFramesRemaining && FMath::IsNearlyEqual(1.0f, PitchShiftRatio.GetTarget()))
67   Вызывает OutputBuffer.Push(InputBufferData, NumInputFrames * NumChannels)
68   Возвращает (NumInputFrames + OutputFramesRendered)
72 Объявляет — const int32 LastFrameIndex = NumInputFrames - 1;
73 Объявляет — int32 LowerFrameIndex = FMath::FloorToInt(CurrentIndex);
74 Вызывает check(LowerFrameIndex >= 0)
75 Объявляет — int32 UpperFrameIndex = LowerFrameIndex + 1;
77 Цикл с условием — while (UpperFrameIndex < NumInputFrames)
79   Объявляет — int32 LowerSampleIndex = NumChannels * LowerFrameIndex;
80   Объявляет — int32 UpperSampleIndex = NumChannels * UpperFrameIndex;
81   Объявляет — float Alpha = CurrentIndex - (float)LowerFrameIndex;
82   Цикл — for (int32 Chan = 0; Chan < NumChannels; ++Chan)
84     Вызывает OutputBuffer.Push(FMath::Lerp(InputBufferData[LowerSampleIndex], InputBufferData[UpperSampleIndex], Alpha))
85     Операция — LowerSampleIndex++
86     Операция — UpperSampleIndex++
89   Операция — ++OutputFramesRendered
90   Обновляет CurrentIndex операцией += с GetNextIndexDelta()
91   Записывает в LowerFrameIndex значение FMath::FloorToInt(CurrentIndex)
92   Записывает в UpperFrameIndex значение LowerFrameIndex + 1
96 Обновляет CurrentIndex операцией -= с (float)(NumInputFrames)
100 Объявляет — const int32 FinalSampleIndex = LastFrameIndex * NumChannels;
102 Цикл — for (int32 Chan = 0; Chan < NumChannels; ++Chan)
104   Записывает в PreviousFrameData[Chan] значение InputBufferData[FinalSampleIndex + Chan]
107 Возвращает OutputFramesRendered
```

<a id="sym-1551262"></a>

## Audio::FLinearPitchShifter::UpdatePitchShift

Source/Runtime/SignalProcessing/Private/InterpolatedLinearPitchShifter.cpp, строка 110 · function

```
void Audio::FLinearPitchShifter::UpdatePitchShift(float InNewPitchSemitones)
```

AST · строки 110–119

```
112 Записывает в InterpFramesRemaining значение InterpLengthFrames
113 Вызывает PitchShiftRatio.SetValue(FMath::Pow(2.0f, InNewPitchSemitones / 12.0f), InterpLengthFrames)
115 Если (FMath::IsNearlyEqual(PitchShiftRatio.GetValue(), PitchShiftRatio.GetTarget()))
117   Записывает в InterpFramesRemaining значение 0
```

<a id="sym-1551263"></a>

## Audio::FLinearPitchShifter::GetNextIndexDelta

Source/Runtime/SignalProcessing/Private/InterpolatedLinearPitchShifter.cpp, строка 121 · function

```
float Audio::FLinearPitchShifter::GetNextIndexDelta()
```

AST · строки 121–130

```
123 Если (InterpFramesRemaining)
125   Операция — --InterpFramesRemaining
126   Возвращает PitchShiftRatio.Update()
129 Возвращает PitchShiftRatio.GetTarget()
```

<a id="sym-1551264"></a>

## Audio::FInterpolatedMultiTapDelay::Init

Source/Runtime/SignalProcessing/Private/InterpolatedMultiTapDelay.cpp, строка 12 · function

```
void Audio::FInterpolatedMultiTapDelay::Init(const int32 InDelayBufferSamples)
```

AST · строки 12–19

```
14 Записывает в WriteIndex значение 0
15 Вызывает DelayLine.Reset()
16 Вызывает DelayLine.AddZeroed(InDelayBufferSamples)
17 Вызывает WrapBuffer.Reset()
18 Вызывает WrapBuffer.AddZeroed(InDelayBufferSamples)
```

<a id="sym-1551265"></a>

## Audio::FInterpolatedMultiTapDelay::Advance

Source/Runtime/SignalProcessing/Private/InterpolatedMultiTapDelay.cpp, строка 21 · function

```
void Audio::FInterpolatedMultiTapDelay::Advance(TArrayView<const float> InBuffer)
```

AST · строки 21–53

```
23 Вызывает check (InBuffer.Num() % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER == 0)
24 Объявляет — const uint32 InNumSamples = InBuffer.Num();
25 Объявляет — const uint32 DelayBufferNumSamples = DelayLine.Num();
27 Если (InNumSamples <= 0)
29   Завершает вызов без значения
32 Если (InNumSamples + WriteIndex > DelayBufferNumSamples)
34   Объявляет — const int32 FirstHalfSize = DelayBufferNumSamples - WriteIndex;
35   Объявляет — const int32 SecondHalfSize = InNumSamples - FirstHalfSize;
37   Если (FirstHalfSize > 0)
39     Вызывает FMemory::Memcpy(&DelayLine[WriteIndex], InBuffer.GetData(), FirstHalfSize * sizeof(float))
41   Если (SecondHalfSize > 0)
43     Вызывает FMemory::Memcpy(DelayLine.GetData(), &InBuffer[FirstHalfSize], SecondHalfSize * sizeof(float))
45   Записывает в WriteIndex значение SecondHalfSize
47 Иначе
49   Вызывает FMemory::Memcpy(&DelayLine[WriteIndex], InBuffer.GetData(), InNumSamples * sizeof(float))
50   Обновляет WriteIndex операцией += с InNumSamples
51   Записывает в WriteIndex значение FMath::WrapExclusive((uint32)WriteIndex, (uint32)0, (uint32)DelayLine.Num())
```

<a id="sym-1551266"></a>

## Audio::FInterpolatedMultiTapDelay::Read

Source/Runtime/SignalProcessing/Private/InterpolatedMultiTapDelay.cpp, строка 55 · function

```
uint32 Audio::FInterpolatedMultiTapDelay::Read(const uint32 StartNumDelaySamples,const uint32 StartSampleFraction,const uint32 EndNumDelaySamples,TArrayView<float> OutBuffer)
```

AST · строки 55–114

```
57 Объявляет — const int32 OutputNumSamples = OutBuffer.Num();
58 Объявляет — int32 DelayBufferNumSamples = DelayLine.Num();
61 Если (OutputNumSamples > DelayBufferNumSamples)
63   Записывает в DelayBufferNumSamples значение 2 * OutputNumSamples + 1
64   Вызывает DelayLine.SetNumZeroed(DelayBufferNumSamples)
66   Вызывает UE_LOGF(LogSignalProcessing, Warning, "FInterpolatedMultiTapDelay not configured with enough memory to process an output buffer - allocating extra space.")
69 Если (DelayBufferNumSamples <= 0 || OutputNumSamples <= 0)
71   Возвращает 0
74 Объявляет — int32 StartSample = WriteIndex - OutputNumSamples - FMath::Clamp(StartNumDelaySamples, 0, DelayBufferNumSamples - 1);
75 Объявляет — int32 EndSample = WriteIndex - FMath::Clamp(EndNumDelaySamples, 0, DelayBufferNumSamples - 1);
77 Объявляет — const float SampleStride = FMath::Clamp((float)(EndSample - StartSample) / (float)OutputNumSamples, 0.25f, 4.f);
78 Объявляет — const uint32 FixedSampleRate = (uint32)(SampleStride * 65536.f);
80 Записывает в StartSample значение FMath::WrapExclusive(StartSample, 0, DelayBufferNumSamples)
82 Записывает в Resampler.CurrentFrameFraction значение StartSampleFraction
83 Объявляет — const int32 FramesNeeded = (int32)Resampler.SourceFramesNeeded(OutputNumSamples, FixedSampleRate);
85 Объявляет — float* SourceBuffer = &DelayLine[StartSample];
86 Если (StartSample + FramesNeeded >= DelayBufferNumSamples)
88   Объявляет — const int32 NumSamplesToEnd = DelayBufferNumSamples - StartSample;
89   Объявляет — const int32 SecondBufferNumSamples = FramesNeeded - NumSamplesToEnd;
90   Если (FramesNeeded > WrapBuffer.Num())
92     Вызывает WrapBuffer.SetNumUninitialized(FramesNeeded)
95   Вызывает FMemory::Memcpy(WrapBuffer.GetData(), &DelayLine[StartSample], NumSamplesToEnd * sizeof(float))
97   Если (SecondBufferNumSamples > StartSample)
99     Вызывает FMemory::Memcpy(&WrapBuffer[NumSamplesToEnd], DelayLine.GetData(), StartSample * sizeof(float))
101     Объявляет — const int32 FramesRemaining = SecondBufferNumSamples - StartSample;
102     Вызывает FMemory::Memzero(&WrapBuffer[NumSamplesToEnd + SecondBufferNumSamples], FramesRemaining * sizeof(float))
104   Иначе
106     Вызывает FMemory::Memcpy(&WrapBuffer[NumSamplesToEnd], DelayLine.GetData(), SecondBufferNumSamples * sizeof(float))
108   Записывает в SourceBuffer значение WrapBuffer.GetData()
111 Вызывает Resampler.ResampleMono(OutputNumSamples, FixedSampleRate, SourceBuffer, OutBuffer.GetData())
113 Возвращает Resampler.CurrentFrameFraction
```

<a id="sym-1551267"></a>

## Audio::FInterpolatedMultiTapDelay::Reset

Source/Runtime/SignalProcessing/Private/InterpolatedMultiTapDelay.cpp, строка 116 · function

```
void Audio::FInterpolatedMultiTapDelay::Reset()
```

AST · строки 116–121

```
118 Объявляет — const int32 NumElements = DelayLine.Num();
119 Вызывает DelayLine.Reset(NumElements)
120 Вызывает DelayLine.AddZeroed(NumElements)
```

<a id="sym-1551268"></a>

## Audio::FInterpolatedMultiTapDelay::IsInitialized

Source/Runtime/SignalProcessing/Private/InterpolatedMultiTapDelay.cpp, строка 123 · function

```
bool Audio::FInterpolatedMultiTapDelay::IsInitialized() const
```

AST · строки 123–126

```
125 Возвращает DelayLine.GetAllocatedSize() > 0
```

<a id="sym-1551269"></a>

## Audio::FInterpolatedLPF::FInterpolatedLPF

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 13 · function

```
Audio::FInterpolatedLPF::FInterpolatedLPF()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Reset()
```

<a id="sym-1551270"></a>

## Audio::FInterpolatedLPF::Init

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 18 · function

```
void Audio::FInterpolatedLPF::Init(float InSampleRate,int32 InNumChannels)
```

AST · строки 18–26

```
20 Вызывает checkf(InNumChannels > 0, TEXT("FInterpolatedLPF::Init called with InNumChannels <= 0"))
21 Записывает в SampleRate значение InSampleRate
22 Записывает в NumChannels значение InNumChannels
23 Записывает в CutoffFrequency значение -1.0f
24 Вызывает Z1.Init(0.0f, NumChannels)
25 Вызывает Reset()
```

<a id="sym-1551271"></a>

## Audio::FInterpolatedLPF::StartFrequencyInterpolation

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 28 · function

```
void Audio::FInterpolatedLPF::StartFrequencyInterpolation(const float InTargetFrequency,const int32 InInterpLength)
```

AST · строки 28–51

```
30 Записывает в CurrInterpLength значение InInterpLength
32 Если (bIsFirstFrequencyChange)
34   Записывает в CurrInterpLength значение 0
35   Записывает в bIsFirstFrequencyChange значение false
38 Если (!FMath::IsNearlyEqual(InTargetFrequency, CutoffFrequency))
40   Записывает в CutoffFrequency значение InTargetFrequency
42   Объявляет — const float NormalizedFreq = FMath::Clamp(2.0f * GetCutoffFrequency() / SampleRate, 0.0f, 1.0f);
43   Записывает в B1Target значение FMath::Exp(-PI * NormalizedFreq)
44   Записывает в B1Delta значение (CurrInterpLength > 1) ? (B1Target - B1Curr) / static_cast<float>(CurrInterpLength) : 0.0f
47 Если (CurrInterpLength <= 1)
49   Вызывает StopFrequencyInterpolation()
```

<a id="sym-1551272"></a>

## Audio::FInterpolatedLPF::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 53 · function

```
void Audio::FInterpolatedLPF::ProcessAudioFrame(const float * RESTRICT InputFrame,float * RESTRICT OutputFrame)
```

AST · строки 53–77

```
55 Объявляет — float* Z1Data = Z1.GetData();
56 Обновляет B1Curr операцией += с B1Delta
70 Цикл — for (int32 i = 0; i < NumChannels; ++i)
72   Объявляет — const float InputSample = InputFrame[i];
73   Объявляет — const float Yn = InputSample + B1Curr * (Z1Data[i] - InputSample);
74   Записывает в Z1Data[i] значение Yn
75   Записывает в OutputFrame[i] значение Yn
```

<a id="sym-1551273"></a>

## Audio::FInterpolatedLPF::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 79 · function

```
void Audio::FInterpolatedLPF::ProcessAudioBuffer(const float * RESTRICT InputBuffer,float * RESTRICT OutputBuffer,const int32 NumSamples)
```

AST · строки 79–176

```
81 Объявляет — float* Z1Data = Z1.GetData();
82 Если (NumChannels == 1)
85   Объявляет — float B1 = B1Curr;
86   Объявляет — float Z1D = Z1Data[0];
87   Объявляет — float Delta = B1Delta;
88   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
91     Обновляет B1 операцией += с Delta
93     Объявляет — const float InputSample = InputBuffer[SampleIndex];
94     Объявляет — float Yn = InputSample + B1 * (Z1D - InputSample);
95     Записывает в Z1D значение Yn
96     Записывает в OutputBuffer[SampleIndex] значение Yn
99   Записывает в Z1Data[0] значение Z1D
100   Записывает в B1Curr значение B1
102   Завершает вызов без значения
105 Объявляет — int32 SampleIndex = 0;
106 Объявляет — const int32 NumToSimd = NumSamples & Simd4Mask;
107 Если (NumChannels == 2)
109   Объявляет — VectorRegister4Float B1CurrVec = VectorLoadFloat1(&B1Curr);
110   Объявляет — VectorRegister4Float B1DeltaVec = MakeVectorRegister(B1Delta + B1Delta, B1Delta + B1Delta, B1Delta + B1Delta, B1Delta + B1Delta);
111   Объявляет — VectorRegister4Float Z1DataVec = MakeVectorRegister(Z1Data[0], Z1Data[1], Z1Data[0], Z1Data[1]);
113   Если (NumToSimd)
115     Записывает в B1CurrVec значение VectorAdd(B1CurrVec, MakeVectorRegister(B1Delta, B1Delta, B1Delta + B1Delta, B1Delta + B1Delta))
118   Цикл — for (; SampleIndex < NumToSimd; SampleIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
120     Объявляет — VectorRegister4Float InputSample = VectorLoad(&InputBuffer[SampleIndex]);
121     Объявляет — VectorRegister4Float Yn = VectorMultiplyAdd(B1CurrVec, VectorSubtract(Z1DataVec, InputSample), InputSample);
123     Записывает в Z1DataVec значение VectorShuffle(Z1DataVec, Yn, 0, 1, 0, 1)
124     Записывает в Yn значение VectorMultiplyAdd(B1CurrVec, VectorSubtract(Z1DataVec, InputSample), InputSample)
126     Вызывает VectorStore(Yn, &OutputBuffer[SampleIndex])
127     Записывает в Z1DataVec значение VectorSwizzle(Yn, 2, 3, 2, 3)
129     Записывает в B1CurrVec значение VectorAdd(B1CurrVec, B1DeltaVec)
132   Объявляет — float Store[4];
133   Вызывает VectorStore(B1CurrVec, Store)
134   Записывает в B1Curr значение Store[0]
135   Вызывает VectorStore(Z1DataVec, Store)
136   Записывает в Z1Data[0] значение Store[0]
137   Записывает в Z1Data[1] значение Store[1]
139 Иначе
139   Если (NumChannels == 4)
141     Объявляет — VectorRegister4Float B1CurrVec = VectorLoadFloat1(&B1Curr);
142     Объявляет — VectorRegister4Float B1DeltaVec = VectorLoadFloat1(&B1Delta);
143     Объявляет — VectorRegister4Float Z1DataVec = VectorLoad(&Z1Data[0]);
145     Цикл — for (; SampleIndex < NumToSimd; SampleIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
147       Записывает в B1CurrVec значение VectorAdd(B1CurrVec, B1DeltaVec)
149       Объявляет — VectorRegister4Float InputSample = VectorLoad(&InputBuffer[SampleIndex]);
150       Объявляет — VectorRegister4Float Yn = VectorMultiplyAdd(B1CurrVec, VectorSubtract(Z1DataVec, InputSample), InputSample);
152       Вызывает VectorStore(Yn, &OutputBuffer[SampleIndex])
153       Записывает в Z1DataVec значение Yn
156     Объявляет — float Store[4];
157     Вызывает VectorStore(B1CurrVec, Store)
158     Записывает в B1Curr значение Store[0]
159     Вызывает VectorStore(Z1DataVec, &Z1Data[0])
162 Цикл — for (; SampleIndex < NumSamples; ++SampleIndex)
165   Объявляет — const int32 ChannelIndex = SampleIndex % NumChannels;
169   Обновляет B1Curr операцией += с B1Delta * !ChannelIndex
171   Объявляет — const float InputSample = InputBuffer[SampleIndex];
172   Объявляет — const float Yn = InputSample + B1Curr * (Z1Data[ChannelIndex] - InputSample);
173   Записывает в Z1Data[ChannelIndex] значение Yn
174   Записывает в OutputBuffer[SampleIndex] значение Yn
```

<a id="sym-1551274"></a>

## Audio::FInterpolatedLPF::ProcessBufferInPlace

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 178 · function

```
void Audio::FInterpolatedLPF::ProcessBufferInPlace(float * InOutBuffer,const int32 NumSamples)
```

AST · строки 178–275

```
180 Объявляет — float* Z1Data = Z1.GetData();
181 Если (NumChannels == 1)
184   Объявляет — float B1 = B1Curr;
185   Объявляет — float Z1D = Z1Data[0];
186   Объявляет — float Delta = B1Delta;
187   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
190     Обновляет B1 операцией += с Delta
192     Объявляет — const float InputSample = InOutBuffer[SampleIndex];
193     Объявляет — float Yn = InputSample + B1 * (Z1D - InputSample);
194     Записывает в Z1D значение Yn
195     Записывает в InOutBuffer[SampleIndex] значение Yn
198   Записывает в Z1Data[0] значение Z1D
199   Записывает в B1Curr значение B1
201   Завершает вызов без значения
204 Объявляет — int32 SampleIndex = 0;
205 Объявляет — const int32 NumToSimd = NumSamples & Simd4Mask;
206 Если (NumChannels == 2)
208   Объявляет — VectorRegister4Float B1CurrVec = VectorLoadFloat1(&B1Curr);
209   Объявляет — VectorRegister4Float B1DeltaVec = MakeVectorRegister(B1Delta + B1Delta, B1Delta + B1Delta, B1Delta + B1Delta, B1Delta + B1Delta);
210   Объявляет — VectorRegister4Float Z1DataVec = MakeVectorRegister(Z1Data[0], Z1Data[1], Z1Data[0], Z1Data[1]);
212   Если (NumToSimd)
214     Записывает в B1CurrVec значение VectorAdd(B1CurrVec, MakeVectorRegister(B1Delta, B1Delta, B1Delta + B1Delta, B1Delta + B1Delta))
217   Цикл — for (; SampleIndex < NumToSimd; SampleIndex += 4)
219     Объявляет — VectorRegister4Float InputSample = VectorLoad(&InOutBuffer[SampleIndex]);
220     Объявляет — VectorRegister4Float Yn = VectorMultiplyAdd(B1CurrVec, VectorSubtract(Z1DataVec, InputSample), InputSample);
222     Записывает в Z1DataVec значение VectorShuffle(Z1DataVec, Yn, 0, 1, 0, 1)
223     Записывает в Yn значение VectorMultiplyAdd(B1CurrVec, VectorSubtract(Z1DataVec, InputSample), InputSample)
225     Вызывает VectorStore(Yn, &InOutBuffer[SampleIndex])
226     Записывает в Z1DataVec значение VectorSwizzle(Yn, 2, 3, 2, 3)
228     Записывает в B1CurrVec значение VectorAdd(B1CurrVec, B1DeltaVec)
231   Объявляет — float Store[4];
232   Вызывает VectorStore(B1CurrVec, Store)
233   Записывает в B1Curr значение Store[0]
234   Вызывает VectorStore(Z1DataVec, Store)
235   Записывает в Z1Data[0] значение Store[0]
236   Записывает в Z1Data[1] значение Store[1]
238 Иначе
238   Если (NumChannels == 4)
240     Объявляет — VectorRegister4Float B1CurrVec = VectorLoadFloat1(&B1Curr);
241     Объявляет — VectorRegister4Float B1DeltaVec = VectorLoadFloat1(&B1Delta);
242     Объявляет — VectorRegister4Float Z1DataVec = VectorLoad(&Z1Data[0]);
244     Цикл — for (; SampleIndex < NumToSimd; SampleIndex += 4)
246       Записывает в B1CurrVec значение VectorAdd(B1CurrVec, B1DeltaVec)
248       Объявляет — VectorRegister4Float InputSample = VectorLoad(&InOutBuffer[SampleIndex]);
249       Объявляет — VectorRegister4Float Yn = VectorMultiplyAdd(B1CurrVec, VectorSubtract(Z1DataVec, InputSample), InputSample);
251       Вызывает VectorStore(Yn, &InOutBuffer[SampleIndex])
252       Записывает в Z1DataVec значение Yn
255     Объявляет — float Store[4];
256     Вызывает VectorStore(B1CurrVec, Store)
257     Записывает в B1Curr значение Store[0]
258     Вызывает VectorStore(Z1DataVec, &Z1Data[0])
261 Цикл — for (; SampleIndex < NumSamples; ++SampleIndex)
264   Объявляет — const int32 ChannelIndex = SampleIndex % NumChannels;
268   Обновляет B1Curr операцией += с B1Delta * !ChannelIndex
270   Объявляет — const float InputSample = InOutBuffer[SampleIndex];
271   Объявляет — const float Yn = InputSample + B1Curr * (Z1Data[ChannelIndex] - InputSample);
272   Записывает в Z1Data[ChannelIndex] значение Yn
273   Записывает в InOutBuffer[SampleIndex] значение Yn
```

<a id="sym-1551275"></a>

## Audio::FInterpolatedLPF::Reset

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 277 · function

```
void Audio::FInterpolatedLPF::Reset()
```

AST · строки 277–285

```
279 Записывает в B1Curr значение 0.0f
280 Записывает в B1Delta значение 0.0f
281 Записывает в B1Target значение B1Curr
282 Записывает в CurrInterpLength значение 0
283 Вызывает ClearMemory()
284 Записывает в bIsFirstFrequencyChange значение true
```

<a id="sym-1551276"></a>

## Audio::FInterpolatedLPF::ClearMemory

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 287 · function

```
void Audio::FInterpolatedLPF::ClearMemory()
```

AST · строки 287–291

```
289 Вызывает Z1.Reset()
290 Вызывает Z1.AddZeroed(NumChannels)
```

<a id="sym-1551277"></a>

## Audio::FInterpolatedLPF::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 293 · function

```
void Audio::FInterpolatedLPF::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

AST · строки 293–311

```
295 Объявляет — const float B1 = B1Curr;
296 Объявляет — const float A0 = (1.0f - B1Curr);
298 Объявляет — const int32 NumFloats = InOutComplexValues.Num();
299 Вызывает check(NumFloats % 2 == 0)
300 Цикл — for (int32 Index = 0; Index < NumFloats; Index += 2)
302   Объявляет — const float ZReal = InOutComplexValues[Index + 0];
303   Объявляет — const float ZImag = InOutComplexValues[Index + 1];
304   Объявляет — const std::complex<float> Z(ZReal, ZImag);
306   Объявляет — const std::complex<float> LPF = A0 / (1.0f - B1 * (1.0f / Z));
308   Записывает в InOutComplexValues[Index + 0] значение LPF.real()
309   Записывает в InOutComplexValues[Index + 1] значение LPF.imag()
```

<a id="sym-1551278"></a>

## Audio::FInterpolatedHPF::FInterpolatedHPF

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 315 · function

```
Audio::FInterpolatedHPF::FInterpolatedHPF()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает Reset()
```

<a id="sym-1551279"></a>

## Audio::FInterpolatedHPF::Init

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 320 · function

```
void Audio::FInterpolatedHPF::Init(float InSampleRate,int32 InNumChannels)
```

AST · строки 320–329

```
322 Вызывает checkf(InNumChannels > 0, TEXT("FInterpolatedHPF::Init called with InNumChannels <= 0"))
323 Записывает в SampleRate значение InSampleRate
324 Записывает в NyquistLimit значение 0.5f * SampleRate - 1.0f
325 Записывает в NumChannels значение InNumChannels
326 Записывает в CutoffFrequency значение -1.0f
327 Вызывает Z1.Init(0.0f, NumChannels)
328 Вызывает Reset()
```

<a id="sym-1551280"></a>

## Audio::FInterpolatedHPF::StartFrequencyInterpolation

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 331 · function

```
void Audio::FInterpolatedHPF::StartFrequencyInterpolation(const float InTargetFrequency,const int32 InterpLength)
```

AST · строки 331–359

```
333 Записывает в CurrInterpLength значение InterpLength
335 Если (bIsFirstFrequencyChange)
337   Записывает в CurrInterpLength значение 0
338   Записывает в bIsFirstFrequencyChange значение false
341 Если (!FMath::IsNearlyEqual(InTargetFrequency, CutoffFrequency))
343   Записывает в CutoffFrequency значение FMath::Clamp(InTargetFrequency, 0.f, NyquistLimit)
349   Объявляет — const float G = Audio::FastTan(PI * GetCutoffFrequency() / SampleRate);
351   Записывает в A0Target значение G / (1.0f + G)
352   Записывает в A0Delta значение (CurrInterpLength > 1) ? (A0Target - A0Curr) / static_cast<float>(CurrInterpLength) : 0.0f
355 Если (CurrInterpLength <= 1)
357   Вызывает StopFrequencyInterpolation()
```

<a id="sym-1551281"></a>

## Audio::FInterpolatedHPF::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 361 · function

```
void Audio::FInterpolatedHPF::ProcessAudioFrame(const float * RESTRICT InputFrame,float * RESTRICT OutputFrame)
```

AST · строки 361–375

```
363 Объявляет — float* Z1Data = Z1.GetData();
364 Обновляет A0Curr операцией += с A0Delta
366 Цикл — for (int32 i = 0; i < NumChannels; ++i)
368   Объявляет — const float InputSample = InputFrame[i];
369   Объявляет — const float Vn = (InputSample - Z1Data[i]) * A0Curr;
370   Объявляет — const float LPF = Vn + Z1Data[i];
371   Записывает в Z1Data[i] значение Vn + LPF
373   Записывает в OutputFrame[i] значение InputSample - LPF
```

<a id="sym-1551282"></a>

## Audio::FInterpolatedHPF::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 377 · function

```
void Audio::FInterpolatedHPF::ProcessAudioBuffer(const float * RESTRICT InputBuffer,float * RESTRICT OutputBuffer,const int32 NumSamples)
```

AST · строки 377–485

```
379 Объявляет — float* Z1Data = Z1.GetData();
380 Если (NumChannels == 1)
383   Объявляет — float A0 = A0Curr;
384   Объявляет — float Z1D = Z1Data[0];
385   Объявляет — float Delta = A0Delta;
386   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
389     Обновляет A0 операцией += с Delta
391     Объявляет — const float InputSample = InputBuffer[SampleIndex];
392     Объявляет — const float Vn = (InputSample - Z1D) * A0;
393     Объявляет — const float LPF = Vn + Z1D;
394     Записывает в Z1D значение Vn + LPF
396     Записывает в OutputBuffer[SampleIndex] значение InputSample - LPF
399   Записывает в Z1Data[0] значение Z1D
400   Записывает в A0Curr значение A0
402   Завершает вызов без значения
405 Объявляет — int32 SampleIndex = 0;
406 Объявляет — const int32 NumToSimd = NumSamples & Simd4Mask;
407 Если (NumChannels == 2)
409   Объявляет — VectorRegister4Float A0CurrVec = VectorLoadFloat1(&A0Curr);
410   Объявляет — VectorRegister4Float A0DeltaVec = MakeVectorRegister(A0Delta + A0Delta, A0Delta + A0Delta, A0Delta + A0Delta, A0Delta + A0Delta);
411   Объявляет — VectorRegister4Float Z1DataVec = MakeVectorRegister(Z1Data[0], Z1Data[1], Z1Data[0], Z1Data[1]);
413   Если (NumToSimd)
415     Записывает в A0CurrVec значение VectorAdd(A0CurrVec, MakeVectorRegister(A0Delta, A0Delta, A0Delta + A0Delta, A0Delta + A0Delta))
418   Цикл — for (; SampleIndex < NumToSimd; SampleIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
420     Объявляет — VectorRegister4Float InputSample = VectorLoad(&InputBuffer[SampleIndex]);
421     Объявляет — VectorRegister4Float Vn = VectorMultiply(VectorSubtract(InputSample, Z1DataVec), A0CurrVec);
422     Объявляет — VectorRegister4Float LPF = VectorAdd(Vn, Z1DataVec);
424     Объявляет — VectorRegister4Float VnLPFSum = VectorAdd(Vn, LPF);
425     Записывает в Z1DataVec значение VectorShuffle(Z1DataVec, VnLPFSum, 0, 1, 0, 1)
426     Записывает в Vn значение VectorMultiply(VectorSubtract(InputSample, Z1DataVec), A0CurrVec)
427     Записывает в LPF значение VectorAdd(Vn, Z1DataVec)
429     Записывает в VnLPFSum значение VectorAdd(Vn, LPF)
430     Записывает в Z1DataVec значение VectorSwizzle(VnLPFSum, 2, 3, 2, 3)
432     Вызывает VectorStore(VectorSubtract(InputSample, LPF), &OutputBuffer[SampleIndex])
434     Записывает в A0CurrVec значение VectorAdd(A0CurrVec, A0DeltaVec)
437   Объявляет — float Store[4];
438   Вызывает VectorStore(A0CurrVec, Store)
439   Записывает в A0Curr значение Store[0]
440   Вызывает VectorStore(Z1DataVec, Store)
441   Записывает в Z1Data[0] значение Store[0]
442   Записывает в Z1Data[1] значение Store[1]
444 Иначе
444   Если (NumChannels == 4)
446     Объявляет — VectorRegister4Float A0CurrVec = VectorLoadFloat1(&A0Curr);
447     Объявляет — VectorRegister4Float A0DeltaVec = VectorLoadFloat1(&A0Delta);
448     Объявляет — VectorRegister4Float Z1DataVec = VectorLoad(&Z1Data[0]);
450     Цикл — for (; SampleIndex < NumToSimd; SampleIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
452       Записывает в A0CurrVec значение VectorAdd(A0CurrVec, A0DeltaVec)
454       Объявляет — VectorRegister4Float InputSample = VectorLoad(&InputBuffer[SampleIndex]);
455       Объявляет — VectorRegister4Float Vn = VectorMultiply(VectorSubtract(InputSample, Z1DataVec), A0CurrVec);
456       Объявляет — VectorRegister4Float LPF = VectorAdd(Vn, Z1DataVec);
458       Записывает в Z1DataVec значение VectorAdd(Vn, LPF)
460       Вызывает VectorStore(VectorSubtract(InputSample, LPF), &OutputBuffer[SampleIndex])
463     Объявляет — float Store[4];
464     Вызывает VectorStore(A0CurrVec, Store)
465     Записывает в A0Curr значение Store[0]
466     Вызывает VectorStore(Z1DataVec, &Z1Data[0])
469 Цикл — for (; SampleIndex < NumSamples; ++SampleIndex)
472   Объявляет — const int32 ChannelIndex = SampleIndex % NumChannels;
476   Обновляет A0Curr операцией += с A0Delta * !ChannelIndex
478   Объявляет — const float InputSample = InputBuffer[SampleIndex];
479   Объявляет — const float Vn = (InputSample - Z1Data[ChannelIndex]) * A0Curr;
480   Объявляет — const float LPF = Vn + Z1Data[ChannelIndex];
481   Записывает в Z1Data[ChannelIndex] значение Vn + LPF
483   Записывает в OutputBuffer[SampleIndex] значение InputSample - LPF
```

<a id="sym-1551283"></a>

## Audio::FInterpolatedHPF::ProcessBufferInPlace

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 487 · function

```
void Audio::FInterpolatedHPF::ProcessBufferInPlace(float * InOutBuffer,const int32 NumSamples)
```

AST · строки 487–594

```
489 Объявляет — float* Z1Data = Z1.GetData();
490 Если (NumSamples <= 0 || NumChannels <= 0)
492   Завершает вызов без значения
495 Если (NumChannels == 1)
497   Объявляет — float A0 = A0Curr;
498   Объявляет — float Z1D = Z1Data[0];
499   Объявляет — float Delta = A0Delta;
500   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
502     Обновляет A0 операцией += с Delta
504     Объявляет — const float InputSample = InOutBuffer[SampleIndex];
505     Объявляет — const float Vn = (InputSample - Z1D) * A0;
506     Объявляет — const float LPF = Vn + Z1D;
507     Записывает в Z1D значение Vn + LPF
509     Записывает в InOutBuffer[SampleIndex] значение InputSample - LPF
512   Записывает в Z1Data[0] значение Z1D
513   Записывает в A0Curr значение A0
515   Завершает вызов без значения
518 Объявляет — int32 SampleIndex = 0;
519 Объявляет — const int32 NumToSimd = NumSamples & Simd4Mask;
520 Если (NumChannels == 2)
522   Объявляет — VectorRegister4Float A0CurrVec = VectorLoadFloat1(&A0Curr);
523   Объявляет — VectorRegister4Float A0DeltaVec = MakeVectorRegister(A0Delta + A0Delta, A0Delta + A0Delta, A0Delta + A0Delta, A0Delta + A0Delta);
524   Объявляет — VectorRegister4Float Z1DataVec = MakeVectorRegister(Z1Data[0], Z1Data[1], Z1Data[0], Z1Data[1]);
526   Если (NumToSimd)
528     Записывает в A0CurrVec значение VectorAdd(A0CurrVec, MakeVectorRegister(A0Delta, A0Delta, A0Delta + A0Delta, A0Delta + A0Delta))
531   Цикл — for (; SampleIndex < NumToSimd; SampleIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
533     Объявляет — VectorRegister4Float InputSample = VectorLoad(&InOutBuffer[SampleIndex]);
534     Объявляет — VectorRegister4Float Vn = VectorMultiply(VectorSubtract(InputSample, Z1DataVec), A0CurrVec);
535     Объявляет — VectorRegister4Float LPF = VectorAdd(Vn, Z1DataVec);
537     Объявляет — VectorRegister4Float VnLPFSum = VectorAdd(Vn, LPF);
538     Записывает в Z1DataVec значение VectorShuffle(Z1DataVec, VnLPFSum, 0, 1, 0, 1)
539     Записывает в Vn значение VectorMultiply(VectorSubtract(InputSample, Z1DataVec), A0CurrVec)
540     Записывает в LPF значение VectorAdd(Vn, Z1DataVec)
542     Записывает в VnLPFSum значение VectorAdd(Vn, LPF)
543     Записывает в Z1DataVec значение VectorSwizzle(VnLPFSum, 2, 3, 2, 3)
545     Вызывает VectorStore(VectorSubtract(InputSample, LPF), &InOutBuffer[SampleIndex])
547     Записывает в A0CurrVec значение VectorAdd(A0CurrVec, A0DeltaVec)
550   Объявляет — float Store[4];
551   Вызывает VectorStore(A0CurrVec, Store)
552   Записывает в A0Curr значение Store[0]
553   Вызывает VectorStore(Z1DataVec, Store)
554   Записывает в Z1Data[0] значение Store[0]
555   Записывает в Z1Data[1] значение Store[1]
557 Иначе
557   Если (NumChannels == 4)
559     Объявляет — VectorRegister4Float A0CurrVec = VectorLoadFloat1(&A0Curr);
560     Объявляет — VectorRegister4Float A0DeltaVec = VectorLoadFloat1(&A0Delta);
561     Объявляет — VectorRegister4Float Z1DataVec = VectorLoad(&Z1Data[0]);
563     Цикл — for (; SampleIndex < NumToSimd; SampleIndex += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
565       Записывает в A0CurrVec значение VectorAdd(A0CurrVec, A0DeltaVec)
567       Объявляет — VectorRegister4Float InputSample = VectorLoad(&InOutBuffer[SampleIndex]);
568       Объявляет — VectorRegister4Float Vn = VectorMultiply(VectorSubtract(InputSample, Z1DataVec), A0CurrVec);
569       Объявляет — VectorRegister4Float LPF = VectorAdd(Vn, Z1DataVec);
571       Записывает в Z1DataVec значение VectorAdd(Vn, LPF)
573       Вызывает VectorStore(VectorSubtract(InputSample, LPF), &InOutBuffer[SampleIndex])
576     Объявляет — float Store[4];
577     Вызывает VectorStore(A0CurrVec, Store)
578     Записывает в A0Curr значение Store[0]
579     Вызывает VectorStore(Z1DataVec, &Z1Data[0])
582 Цикл — for (; SampleIndex < NumSamples; ++SampleIndex)
584   Объявляет — const int32 ChannelIndex = SampleIndex % NumChannels;
585   Обновляет A0Curr операцией += с A0Delta * !ChannelIndex
587   Объявляет — const float InputSample = InOutBuffer[SampleIndex];
588   Объявляет — const float Vn = (InputSample - Z1Data[ChannelIndex]) * A0Curr;
589   Объявляет — const float LPF = Vn + Z1Data[ChannelIndex];
590   Записывает в Z1Data[ChannelIndex] значение Vn + LPF
592   Записывает в InOutBuffer[SampleIndex] значение InputSample - LPF
```

<a id="sym-1551284"></a>

## Audio::FInterpolatedHPF::Reset

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 596 · function

```
void Audio::FInterpolatedHPF::Reset()
```

AST · строки 596–603

```
598 Записывает в A0Curr значение 0.0f
599 Записывает в A0Delta значение 0.0f
600 Записывает в CurrInterpLength значение 0
601 Вызывает ClearMemory()
602 Записывает в bIsFirstFrequencyChange значение true
```

<a id="sym-1551285"></a>

## Audio::FInterpolatedHPF::ClearMemory

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 605 · function

```
void Audio::FInterpolatedHPF::ClearMemory()
```

AST · строки 605–609

```
607 Вызывает Z1.Reset()
608 Вызывает Z1.AddZeroed(NumChannels)
```

<a id="sym-1551286"></a>

## Audio::FInterpolatedHPF::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Private/InterpolatedOnePole.cpp, строка 611 · function

```
void Audio::FInterpolatedHPF::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

AST · строки 611–631

```
613 Объявляет — const float A0 = A0Curr;
614 Объявляет — const float A1 = A0Curr;
615 Объявляет — const float B1 = 2.0f * A0 - 1.0f;
617 Объявляет — const int32 NumFloats = InOutComplexValues.Num();
618 Вызывает check(NumFloats % 2 == 0)
619 Цикл — for (int32 Index = 0; Index < NumFloats; Index += 2)
621   Объявляет — const float ZReal = InOutComplexValues[Index + 0];
622   Объявляет — const float ZImag = InOutComplexValues[Index + 1];
623   Объявляет — const std::complex<float> Z(ZReal, ZImag);
625   Объявляет — const std::complex<float> LPF = (A0 * Z + A1) / (B1 + Z);
626   Объявляет — const std::complex<float> HPF = 1.0f - LPF;
628   Записывает в InOutComplexValues[Index + 0] значение HPF.real()
629   Записывает в InOutComplexValues[Index + 1] значение HPF.imag()
```

<a id="sym-1551287"></a>

## Audio::FLFO::FLFO

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 9 · function

```
Audio::FLFO::FLFO()
```

AST · строки 9–23

```
10 Инициализирует — : LFOType(ELFO::Sine) , LFOMode(ELFOMode::Sync) , ExponentialFactor(3.5f) , RSHCounter(INDEX_NONE) , RSHValue(0.0f) , ModScale(1.0f) , ModAdd(0.0f) , LastOutput(0.0f) , LoopCount(0.0f) , QuadLastOutput(0.0f) , PhaseOffset(0.0f) , bBipolar(true)
22 Пустое тело функции.
```

<a id="sym-1551288"></a>

## Audio::FLFO::~FLFO

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 25 · prototype

```
Audio::FLFO::~FLFO()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1551289"></a>

## Audio::FLFO::Init

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 27 · function

```
void Audio::FLFO::Init(const float InSampleRate,const int32 InVoiceId,FModulationMatrix * InMatrix,const int32 ModMatrixStage)
```

AST · строки 27–41

```
29 Вызывает IOscBase::Init(InSampleRate, InVoiceId, InMatrix, ModMatrixStage)
31 Если (ModMatrix)
33   Записывает в ModNormalPhase значение ModMatrix->CreatePatchSource(InVoiceId)
34   Записывает в ModQuadPhase значение ModMatrix->CreatePatchSource(InVoiceId)
36   Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
37     Записывает в ModNormalPhase.Name значение TEXT("ModNormalPhase")
38     Записывает в ModQuadPhase.Name значение TEXT("ModQuadPhase")
```

<a id="sym-1551290"></a>

## Audio::FLFO::Start

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 43 · function

```
void Audio::FLFO::Start()
```

AST · строки 43–55

```
45 Если (LFOMode == ELFOMode::Sync || LFOMode == ELFOMode::OneShot)
47   Вызывает Reset()
49 Иначе
49   Если (!bIsPlaying)
51     Вызывает ResetPhase()
54 Записывает в bIsPlaying значение true
```

<a id="sym-1551291"></a>

## Audio::FLFO::Stop

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 57 · function

```
void Audio::FLFO::Stop()
```

Выполняет присваивание bIsPlaying из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в bIsPlaying значение false
```

<a id="sym-1551292"></a>

## Audio::FLFO::Reset

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 62 · function

```
void Audio::FLFO::Reset()
```

AST · строки 62–71

```
65 Вызывает IOscBase::Reset()
67 Вызывает ResetPhase()
69 Записывает в RSHValue значение 0.0f
70 Записывает в RSHCounter значение INDEX_NONE
```

<a id="sym-1551293"></a>

## Audio::FLFO::ResetPhase

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 73 · function

```
void Audio::FLFO::ResetPhase()
```

AST · строки 73–112

```
76 Записывает в LoopCount значение 0.0f
81 Выбор ветви — switch (LFOType)
83   Ветка ELFO::Sine
84   Ветка ELFO::Triangle
86     Записывает в Phase значение bBipolar ? 0.25f : 0.0f
88     Выходит из ближайшего цикла или switch — break;
90   Ветка ELFO::DownSaw
91   Ветка ELFO::UpSaw
93     Записывает в Phase значение bBipolar ? 0.5f : 0.0f
95     Выходит из ближайшего цикла или switch — break;
97   Ветка ELFO::Exponential
99     Записывает в Phase значение bBipolar ? FMath::Pow(0.5f, 1.0f / ExponentialFactor) : 0.0f
101     Выходит из ближайшего цикла или switch — break;
103   Ветка ELFO::RandomSampleHold
104   Ветка ELFO::Square
105   Ветка default
107     Операция — static_assert(static_cast<int32>(ELFO::NumLFOTypes) == 7, "Possible missing switch case coverage");
108     Записывает в Phase значение 0.0f
110     Выходит из ближайшего цикла или switch — break;
111 Операция — ;
```

<a id="sym-1551294"></a>

## Audio::FLFO::SetBipolar

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 114 · function

```
void Audio::FLFO::SetBipolar(const bool bInBipolar)
```

Выполняет присваивание bBipolar из bInBipolar. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в bBipolar значение bInBipolar
```

<a id="sym-1551295"></a>

## Audio::FLFO::SetPhaseOffset

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 119 · function

```
void Audio::FLFO::SetPhaseOffset(const float InOffset)
```

AST · строки 119–122

```
121 Записывает в PhaseOffset значение FMath::Fmod(FMath::Max(0.0f, InOffset), 1.0f)
```

<a id="sym-1551296"></a>

## Audio::FLFO::SetType

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 124 · function

```
void Audio::FLFO::SetType(const ELFO::Type InLFOType)
```

Выполняет присваивание LFOType из InLFOType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в LFOType значение InLFOType
```

<a id="sym-1551297"></a>

## Audio::FLFO::GetType

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 129 · function

```
ELFO::Type Audio::FLFO::GetType() const
```

AST · строки 129–132

```
131 Возвращает LFOType
```

<a id="sym-1551298"></a>

## Audio::FLFO::SetMode

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 134 · function

```
void Audio::FLFO::SetMode(const ELFOMode::Type InLFOMode)
```

Выполняет присваивание LFOMode из InLFOMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в LFOMode значение InLFOMode
```

<a id="sym-1551299"></a>

## Audio::FLFO::GetMode

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 139 · function

```
ELFOMode::Type Audio::FLFO::GetMode() const
```

AST · строки 139–142

```
141 Возвращает LFOMode
```

<a id="sym-1551300"></a>

## Audio::FLFO::SetExponentialFactor

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 144 · function

```
void Audio::FLFO::SetExponentialFactor(const float InExpFactor)
```

AST · строки 144–147

```
146 Записывает в ExponentialFactor значение FMath::Max(InExpFactor, UE_SMALL_NUMBER)
```

<a id="sym-1551301"></a>

## Audio::FLFO::GetModSourceNormalPhase

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 149 · function

```
FPatchSource Audio::FLFO::GetModSourceNormalPhase() const
```

AST · строки 149–152

```
151 Возвращает ModNormalPhase
```

<a id="sym-1551302"></a>

## Audio::FLFO::GetModSourceQuadPhase

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 154 · function

```
FPatchSource Audio::FLFO::GetModSourceQuadPhase() const
```

AST · строки 154–157

```
156 Возвращает ModQuadPhase
```

<a id="sym-1551303"></a>

## Audio::FLFO::Generate

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 159 · function

```
float Audio::FLFO::Generate(float * QuadPhaseOutput)
```

AST · строки 159–191

```
162 Если (!bIsPlaying)
164   Если (QuadPhaseOutput)
166     Записывает в *QuadPhaseOutput значение QuadLastOutput
169   Возвращает LastOutput
172 Вызывает WrapPhase()
173 Записывает в LastOutput значение ComputeLFO(GetPhase(), QuadPhaseOutput)
176 Обновляет LoopCount операцией += с PhaseInc
177 Вызывает UpdatePhase()
180 Если (LFOMode == ELFOMode::OneShot)
182   Если (LoopCount >= 1.0f)
184     Записывает в bIsPlaying значение false
185     Записывает в LoopCount значение 0.0f
190 Возвращает LastOutput
```

<a id="sym-1551304"></a>

## Audio::FLFO::ComputeLFO

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 193 · function

```
float Audio::FLFO::ComputeLFO(const float InPhase,float * OutQuad)
```

AST · строки 193–308

```
195 Объявляет — float Output = 0.0f;
196 Объявляет — float QuadOutput = 0.0f;
198 Объявляет — const float CurPhase = FMath::Fmod(InPhase + PhaseOffset, 1.0f);
199 Объявляет — const float QuadPhase = FMath::Fmod(InPhase + PhaseOffset + 0.25f , 1.0f);
201 Выбор ветви — switch (LFOType)
203   Ветка ELFO::Sine
207     Объявляет — auto ComputeSine = [](float InputPhase) { if (InputPhase > 0.5f) { InputPhase -= 1.0f; } const float Angle = 2.0f * InputPhase * PI; return 0.5f * Audio::FastSin(Angle) + 0.5f; };
216     Записывает в Output значение ComputeSine(CurPhase)
217     Записывает в QuadOutput значение ComputeSine(QuadPhase)
219     Выходит из ближайшего цикла или switch — break;
221   Ветка ELFO::UpSaw
223     Записывает в Output значение CurPhase
224     Записывает в QuadOutput значение QuadPhase
226     Выходит из ближайшего цикла или switch — break;
228   Ветка ELFO::DownSaw
230     Записывает в Output значение 1.0f - CurPhase
231     Записывает в QuadOutput значение 1.0f - QuadPhase
233     Выходит из ближайшего цикла или switch — break;
235   Ветка ELFO::Square
237     Записывает в Output значение CurPhase > PulseWidth ? 0.0f : 1.0f
238     Записывает в QuadOutput значение QuadPhase > PulseWidth ? 0.0f : 1.0f
240     Выходит из ближайшего цикла или switch — break;
242   Ветка ELFO::Triangle
244     Записывает в Output значение 1.0f - FMath::Abs(GetBipolar(CurPhase))
245     Записывает в QuadOutput значение 1.0f - FMath::Abs(GetBipolar(QuadPhase))
247     Выходит из ближайшего цикла или switch — break;
249   Ветка ELFO::Exponential
251     Записывает в Output значение FMath::Pow(CurPhase, ExponentialFactor)
252     Записывает в QuadOutput значение FMath::Pow(QuadPhase, ExponentialFactor)
254     Выходит из ближайшего цикла или switch — break;
256   Ветка ELFO::RandomSampleHold
258     Объявляет — const float FrequencyThreshold = SampleRate / Freq;
259     Если (RSHCounter > (uint32)FrequencyThreshold)
261       Записывает в RSHCounter значение 0
262       Записывает в RSHValue значение FMath::FRand()
264     Иначе
266       Операция — ++RSHCounter
269     Записывает в Output значение RSHValue
270     Записывает в QuadOutput значение RSHValue
272     Выходит из ближайшего цикла или switch — break;
275 Если (bBipolar)
277   Записывает в Output значение GetBipolar(Output)
278   Записывает в QuadOutput значение GetBipolar(QuadOutput)
281 Объявляет — const float MaxGain = Gain * ExternalGainMod;
282 Записывает в Output значение Output * MaxGain
283 Записывает в QuadOutput значение QuadOutput * MaxGain
287 Если (ModMatrix)
289   Вызывает ModMatrix->GetDestinationValue(VoiceId, ModScaleDest, ModAdd)
290   Вызывает ModMatrix->GetDestinationValue(VoiceId, ModAddDest, ModScale)
292   Записывает в Output значение Output * ModScale + ModAdd
293   Записывает в QuadOutput значение QuadOutput * ModScale + ModAdd
296   Вызывает ModMatrix->SetSourceValue(VoiceId, ModNormalPhase, Output)
297   Вызывает ModMatrix->SetSourceValue(VoiceId, ModQuadPhase, QuadOutput)
300 Записывает в QuadLastOutput значение QuadOutput
302 Если (OutQuad)
304   Записывает в *OutQuad значение QuadOutput
307 Возвращает Output
```

<a id="sym-1551305"></a>

## Audio::FLFO::ComputeLFO::__anonf5ee985e0102

Source/Runtime/SignalProcessing/Private/LFO.cpp, строка 208 · function

```
Audio::FLFO::ComputeLFO::__anonf5ee985e0102(float InputPhase)
```

Лямбда AST · строки 208–215

```
207 Захват лямбды — []
209 Если (InputPhase > 0.5f)
211   Обновляет InputPhase операцией -= с 1.0f
213 Объявляет — const float Angle = 2.0f * InputPhase * PI;
214 Возвращает 0.5f * Audio::FastSin(Angle) + 0.5f
```

<a id="sym-1551306"></a>

## Audio::LKFSAnalyzerPrivate::LKFSToEnergy

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 12 · function

```
float Audio::LKFSAnalyzerPrivate::LKFSToEnergy(float InLKFS)
```

AST · строки 12–15

```
14 Возвращает FMath::Pow(10, (InLKFS + 0.691f) / 10.f)
```

<a id="sym-1551307"></a>

## Audio::LKFSAnalyzerPrivate::CalculateAverageFromHistory

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 18 · function

```
float Audio::LKFSAnalyzerPrivate::CalculateAverageFromHistory(const TCircularBuffer<float> & InHistory,int32 InStartIndex,int32 InEndIndex,int32 InStride)
```

AST · строки 18–33

```
20 Объявляет — const int32 Num = (InEndIndex - InStartIndex) / InStride;
21 Если (Num <= 0)
23   Возвращает 0.0f
26 Объявляет — float Accum = 0.0f;
27 Цикл — for (int32 Index = InStartIndex; Index < InEndIndex; Index += InStride)
29   Обновляет Accum операцией += с InHistory[Index]
32 Возвращает Accum /= Num
```

<a id="sym-1551308"></a>

## Audio::LKFSAnalyzerPrivate::CalculateGatedAverageFromHistory

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 36 · function

```
float Audio::LKFSAnalyzerPrivate::CalculateGatedAverageFromHistory(const TCircularBuffer<float> & InHistory,int32 InStartIndex,int32 InEndIndex,int32 InStride,float InGate)
```

AST · строки 36–53

```
38 Объявляет — float Accum = 0.0f;
39 Объявляет — int32 Num = 0;
41 Цикл — for (int32 Index = InStartIndex; Index < InEndIndex; Index += InStride)
43   Объявляет — const float Val = InHistory[Index];
45   Если (Val > InGate)
47     Обновляет Accum операцией += с Val
48     Операция — ++Num
52 Возвращает (Num > 0) ? Accum /= Num : 0.0f
```

<a id="sym-1551309"></a>

## Audio::LKFSAnalyzerPrivate::CalculateGatedLoudnessFromHistory

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 55 · function

```
float Audio::LKFSAnalyzerPrivate::CalculateGatedLoudnessFromHistory(const TCircularBuffer<float> & InHistory,int32 InStartIndex,int32 InEndIndex,int32 InStride)
```

AST · строки 55–71

```
62 Объявляет — constexpr float InitLoudnessThreshold = -70.0f;
64 Объявляет — float InitEnergyThreshold = LKFSToEnergy(InitLoudnessThreshold);
65 Объявляет — const float GatedEnergyPass1 = CalculateGatedAverageFromHistory(InHistory, InStartIndex, InEndIndex, InStride, InitEnergyThreshold);
67 Объявляет — const float NewThreshold = GatedEnergyPass1 * 0.1f;
68 Объявляет — const float GatedEnergyPass2 = CalculateGatedAverageFromHistory(InHistory, InStartIndex, InEndIndex, InStride, NewThreshold);
70 Возвращает FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(GatedEnergyPass2)
```

<a id="sym-1551310"></a>

## Audio::LKFSAnalyzerPrivate::GetPercentileValue

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 74 · function

```
float Audio::LKFSAnalyzerPrivate::GetPercentileValue(TArray<float> & Samples,int32 Percentile)
```

AST · строки 74–139

```
76 Вызывает ensure(Percentile >= 0 && Percentile <= 100)
78 Объявляет — int32 Left = 0;
79 Объявляет — int32 Right = Samples.Num() - 1;
81 Если (Right < 0)
83   Возвращает -1.0f
86 Объявляет — const int32 PercentileClamped = FMath::Clamp(Percentile, 0, 100);
87 Объявляет — const int32 PercentileOrdinal = FMath::RoundToInt32((float(PercentileClamped) * Right) / 100);
90 Цикл с условием — while (Right != Left)
93   Объявляет — int32 MovingLeft = Left - 1;
94   Объявляет — int32 MovingRight = Right;
95   Объявляет — float Pivot = Samples[MovingRight];
96   Цикл — for (; ; )
98     Цикл с условием — while (Samples[++MovingLeft] < Pivot)
98       Операция — ;
99     Цикл с условием — while (Samples[--MovingRight] > Pivot)
101       Если (MovingRight == Left)
103         Выходит из ближайшего цикла или switch — break;
107     Если (MovingLeft >= MovingRight)
109       Выходит из ближайшего цикла или switch — break;
112     Объявляет — const float Temp = Samples[MovingLeft];
113     Записывает в Samples[MovingLeft] значение Samples[MovingRight]
114     Записывает в Samples[MovingRight] значение Temp
117   Объявляет — const float Temp = Samples[MovingLeft];
118   Записывает в Samples[MovingLeft] значение Samples[Right]
119   Записывает в Samples[Right] значение Temp
123   Если (MovingLeft > PercentileOrdinal)
125     Записывает в Right значение MovingLeft - 1
127   Иначе
127     Если (MovingLeft < PercentileOrdinal)
129       Записывает в Left значение MovingLeft + 1
131     Иначе
134       Выходит из ближайшего цикла или switch — break;
138 Возвращает Samples[PercentileOrdinal]
```

<a id="sym-1551311"></a>

## Audio::FLKFSAnalyzer::FLKFSAnalyzer

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 146 · function

```
Audio::FLKFSAnalyzer::FLKFSAnalyzer(int32 InNumChannels,float InSampleRate,const FLKFSAnalyzerSettings & InSettings)
```

AST · строки 146–213

```
147 Инициализирует — : Settings(InSettings) , NumChannels(InNumChannels) , SampleRate(InSampleRate) , ChannelEnergyHistory(1) , OverallEnergyHistory(1) , LoudnessAnalyzer(InSampleRate, InSettings.LoudnessAnalyzerSettings)
154 Вызывает check(NumChannels > 0)
155 Вызывает check(SampleRate > 0.f)
156 Вызывает check(InSettings.ShortTermLoudnessDuration > 0.f)
157 Вызывает check(InSettings.IntegratedLoudnessDuration > 0.f)
158 Вызывает check(InSettings.IntegratedLoudnessAnalysisPeriod> 0.f)
160 Объявляет — int32 NumSlidingWindowFrames = LoudnessAnalyzer.GetSettings().WindowSize;
162 Объявляет — int32 NumAnalysisFrames = FMath::CeilToInt(InSettings.AnalysisWindowDuration * SampleRate);
163 Объявляет — int32 NumAnalysisHopFrames = FMath::CeilToInt(InSettings.AnalysisPeriod * SampleRate);
169 Вызывает LKFSUtils::TuneSlidingWindowHopSize(NumAnalysisHopFrames, NumSlidingWindowFrames, NumSlidingWindowHopFrames, NumAnalysisHopWindows)
172 Записывает в NumAnalysisWindows значение FMath::Max(1, ((NumAnalysisFrames - (NumSlidingWindowFrames / 2)) / NumSlidingWindowHopFrames) + 1)
176 Объявляет — int32 NumSlidingWindowSamples = NumSlidingWindowFrames * NumChannels;
177 Объявляет — int32 NumSlidingWindowHopSamples = NumSlidingWindowHopFrames * NumChannels;
179 Записывает в InternalBuffer значение TSlidingBuffer<float>(NumSlidingWindowSamples, NumSlidingWindowHopSamples)
180 Вызывает InternalWindow.AddUninitialized(NumSlidingWindowSamples)
181 Вызывает ChannelPerceptualEnergy.AddZeroed(NumChannels * NumAnalysisWindows)
182 Вызывает OverallPerceptualEnergy.AddZeroed(NumAnalysisWindows)
185 Объявляет — const int32 NumResultHopFrames = NumAnalysisHopWindows * NumSlidingWindowHopFrames;
186 Записывает в NumShortTermHistoryResults значение FMath::Max(1, FMath::DivideAndRoundUp(static_cast<int32>(InSettings.ShortTermLoudnessDuration * SampleRate), NumResultHopFrames))
187 Записывает в NumIntegratedHistoryResults значение FMath::Max(1, FMath::DivideAndRoundUp(static_cast<int32>(InSettings.IntegratedLoudnessDuration * SampleRate), NumResultHopFrames))
188 Записывает в NumIntegratedHopHistoryResults значение FMath::Max(1, FMath::DivideAndRoundUp(static_cast<int32>(InSettings.IntegratedLoudnessAnalysisPeriod * SampleRate), NumResultHopFrames))
190 Объявляет — const int32 MaxHistory = FMath::Max(NumIntegratedHistoryResults, NumShortTermHistoryResults);
191 Записывает в ChannelEnergyHistory значение TCircularBuffer<float>(MaxHistory * NumChannels)
192 Записывает в OverallEnergyHistory значение TCircularBuffer<float>(MaxHistory)
194 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
196   Вызывает AggregateLoudnessStats.Add(ChannelIdx)
199 Вызывает AggregateLoudnessStats.Add(FLKFSAnalyzerResults::ChannelIndexOverall)
201 Если (InSettings.bCalculatePerChannelLoudnessRange)
203   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
205     Вызывает LoudnessRangeStatePerChannel.Emplace(ChannelIdx, static_cast<uint32>(NumIntegratedHistoryResults))
209 Если (InSettings.bCalculateOverallLoudnessRange)
211   Вызывает LoudnessRangeStatePerChannel.Emplace(FLKFSAnalyzerResults::ChannelIndexOverall, static_cast<uint32>(NumIntegratedHistoryResults))
```

<a id="sym-1551312"></a>

## Audio::FLKFSAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 215 · function

```
const FLKFSAnalyzerSettings & Audio::FLKFSAnalyzer::GetSettings() const
```

Границы Ctags · строки 215–218

```
217 Возвращает Settings
```

<a id="sym-1551313"></a>

## Audio::FLKFSAnalyzer::Analyze

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 220 · function

```
void Audio::FLKFSAnalyzer::Analyze(TArrayView<const float> InAudio,FLKFSAnalyzerResults & OutLKFSResults)
```

AST · строки 220–225

```
222 Объявляет — TAutoSlidingWindow<float> SlidingWindow(InternalBuffer, InAudio, InternalWindow);
224 Вызывает AnalyzeSlidingWindow(SlidingWindow, OutLKFSResults)
```

<a id="sym-1551314"></a>

## Audio::FLKFSAnalyzer::AnalyzeSlidingWindow

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 227 · function

```
void Audio::FLKFSAnalyzer::AnalyzeSlidingWindow(TAutoSlidingWindow<float> & InSlidingWindow,FLKFSAnalyzerResults & OutResult)
```

AST · строки 227–241

```
229 Вызывает check(NumAnalysisWindows > 0)
230 Вызывает check(NumAnalysisHopWindows > 0)
232 Перебор — for (const TArray<float>& Window : InSlidingWindow)
234   Вызывает AnalyzeWindow(Window)
236   Если ((NumAnalyzedBuffers >= NumAnalysisWindows) && ((NumAnalyzedBuffers - NumAnalysisWindows) % NumAnalysisHopWindows) == 0)
238     Вызывает AddCurrentLoudnessDataToResult(OutResult)
```

<a id="sym-1551315"></a>

## Audio::FLKFSAnalyzer::AnalyzeWindow

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 243 · function

```
void Audio::FLKFSAnalyzer::AnalyzeWindow(TArrayView<const float> InWindow)
```

AST · строки 243–253

```
245 Объявляет — const int32 WrappedWindowIdx = (NumAnalyzedBuffers % NumAnalysisWindows);
246 Объявляет — const int32 ChannelPerceptualEnergyWritePos = WrappedWindowIdx * NumChannels;
249 Записывает в OverallPerceptualEnergy[WrappedWindowIdx] значение LoudnessAnalyzer.CalculatePerceptualEnergy(InWindow, NumChannels, MakeArrayView<float>(ChannelPerceptualEnergy.GetData() + ChannelPerceptualEnergyWritePos, NumChannels))
252 Операция — NumAnalyzedBuffers++
```

<a id="sym-1551316"></a>

## Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToResult

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 255 · function

```
void Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToResult(FLKFSAnalyzerResults & OutResult)
```

AST · строки 255–306

```
257 Вызывает AddCurrentLoudnessDataToHistory()
258 Вызывает UpdateAggregateLoudnessStats()
261 Объявляет — const int32 CenterFramePos = ((2 * NumAnalyzedBuffers - NumAnalysisWindows) * NumSlidingWindowHopFrames + LoudnessAnalyzer.GetSettings().WindowSize) / 2;
262 Объявляет — const float Timestamp = CenterFramePos / SampleRate;
265 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
267   Объявляет — const int32 HistoryIndex = ((NumEnergyHistory - 1) * NumChannels) + ChannelIdx;
268   Объявляет — const float Energy = ChannelEnergyHistory[HistoryIndex];
269   Объявляет — const FAggregateLoudnessStats& Stats = AggregateLoudnessStats[ChannelIdx];
271   Вызывает OutResult.Add( FLKFSResult { .Channel = ChannelIdx, .Timestamp = Timestamp, .Energy = Energy, .Loudness = FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(Energy), .ShortTermLoudness = Stats.ShortTermLoudness, .IntegratedLoudness = Stats.IntegratedLoudness, .GatedLoudness = Stats.GatedLoudness, .LoudnessRange = Stats.LoudnessRange, } )
288 Объявляет — const int32 HistoryIndex = (NumEnergyHistory - 1);
289 Объявляет — const float Energy = OverallEnergyHistory[HistoryIndex];
290 Объявляет — const FAggregateLoudnessStats& Stats = AggregateLoudnessStats[FLKFSAnalyzerResults::ChannelIndexOverall];
292 Вызывает OutResult.Add( FLKFSResult { .Channel = FLKFSAnalyzerResults::ChannelIndexOverall, .Timestamp = Timestamp, .Energy = Energy, .Loudness = FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(Energy), .ShortTermLoudness = Stats.ShortTermLoudness, .IntegratedLoudness = Stats.IntegratedLoudness, .GatedLoudness = Stats.GatedLoudness, .LoudnessRange = Stats.LoudnessRange, } )
```

<a id="sym-1551317"></a>

## Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToHistory

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 308 · function

```
void Audio::FLKFSAnalyzer::AddCurrentLoudnessDataToHistory()
```

AST · строки 308–338

```
311 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
314   Объявляет — float PerceptualEnergy = 0.f;
315   Цикл — for (int32 Pos = ChannelIdx; Pos < ChannelPerceptualEnergy.Num(); Pos += NumChannels)
317     Обновляет PerceptualEnergy операцией += с ChannelPerceptualEnergy[Pos]
319   Обновляет PerceptualEnergy операцией /= с (float) NumAnalysisWindows
322   Записывает в ChannelEnergyHistory[(NumChannels * NumEnergyHistory) + ChannelIdx] значение PerceptualEnergy
327 Объявляет — float PerceptualEnergy = 0.f;
328 Цикл — for (int32 Pos = 0; Pos < OverallPerceptualEnergy.Num(); Pos++)
330   Обновляет PerceptualEnergy операцией += с OverallPerceptualEnergy[Pos]
332 Обновляет PerceptualEnergy операцией /= с (float) NumAnalysisWindows
334 Записывает в OverallEnergyHistory[NumEnergyHistory] значение PerceptualEnergy
337 Операция — NumEnergyHistory++
```

<a id="sym-1551318"></a>

## Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 340 · function

```
void Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats()
```

AST · строки 340–361

```
344 Объявляет — bool bUpdateIntegratedLoudness = (NumEnergyHistory == 1) || (NumEnergyHistory % NumIntegratedHopHistoryResults) == 0;
348 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
350   Объявляет — FAggregateLoudnessStats& Stats = AggregateLoudnessStats[ChannelIdx];
351   Объявляет — FLoudnessRange* LoudnessRange = LoudnessRangeStatePerChannel.Find(ChannelIdx);
352   Вызывает UpdateAggregateLoudnessStats(ChannelEnergyHistory, ChannelIdx, NumChannels, bUpdateIntegratedLoudness, Stats, LoudnessRange)
357 Объявляет — FAggregateLoudnessStats& Stats = AggregateLoudnessStats[FLKFSAnalyzerResults::ChannelIndexOverall];
358 Объявляет — FLoudnessRange* LoudnessRange = LoudnessRangeStatePerChannel.Find(FLKFSAnalyzerResults::ChannelIndexOverall);
359 Вызывает UpdateAggregateLoudnessStats(OverallEnergyHistory, 0 /*offset*/, 1/*stride*/, bUpdateIntegratedLoudness, Stats, LoudnessRange)
```

<a id="sym-1551319"></a>

## Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 363 · function

```
void Audio::FLKFSAnalyzer::UpdateAggregateLoudnessStats(const TCircularBuffer<float> & InHistory,int32 InOffset,int32 InStride,bool bInUpdateIntegratedLoudness,FAggregateLoudnessStats & OutStats,FLoudnessRange * LoudnessRange) const
```

AST · строки 363–392

```
365 Объявляет — const int32 EndIndex = (NumEnergyHistory * InStride) + InOffset;
368 Объявляет — const int32 ShortTermLoudnessStartIndex = InOffset + FMath::Max(0, (NumEnergyHistory - NumShortTermHistoryResults) * InStride);
369 Объявляет — const float ShortTermAverageEnergy = LKFSAnalyzerPrivate::CalculateAverageFromHistory(InHistory, ShortTermLoudnessStartIndex, EndIndex, InStride);
370 Записывает в OutStats.ShortTermLoudness значение FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(ShortTermAverageEnergy)
373 Если (bInUpdateIntegratedLoudness)
375   Объявляет — const int32 LongTermLoudnessStartIndex = InOffset + FMath::Max(0, (NumEnergyHistory - NumIntegratedHistoryResults * InStride));
377   Объявляет — float IntegratedEnergy = LKFSAnalyzerPrivate::CalculateAverageFromHistory(InHistory, LongTermLoudnessStartIndex, EndIndex, InStride);
378   Записывает в OutStats.IntegratedLoudness значение FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(IntegratedEnergy)
379   Записывает в OutStats.GatedLoudness значение LKFSAnalyzerPrivate::CalculateGatedLoudnessFromHistory(InHistory, LongTermLoudnessStartIndex, EndIndex, InStride)
383 Если (LoudnessRange)
385   Вызывает LoudnessRange->AddShortTermEnergyMeasurement(ShortTermAverageEnergy)
387   Если (bInUpdateIntegratedLoudness)
389     Записывает в OutStats.LoudnessRange значение LoudnessRange->CalculateLoudnessRange()
```

<a id="sym-1551320"></a>

## Audio::FLKFSAnalyzerResults::GetNumChannels

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 398 · function

```
int32 Audio::FLKFSAnalyzerResults::GetNumChannels() const
```

AST · строки 398–408

```
400 Объявляет — const int32 Num = ChannelResults.Num();
402 Если (Num > 0)
404   Возвращает Num - 1
407 Возвращает 0
```

<a id="sym-1551321"></a>

## Audio::FLKFSAnalyzerResults::Add

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 410 · function

```
void Audio::FLKFSAnalyzerResults::Add(FLKFSResult InDatum)
```

AST · строки 410–414

```
412 Объявляет — TArray<FLKFSResult>& ChannelData = ChannelResults.FindOrAdd(InDatum.Channel);
413 Вызывает ChannelData.Add(MoveTemp(InDatum))
```

<a id="sym-1551322"></a>

## Audio::FLKFSAnalyzerResults::GetChannelLoudnessResults

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 416 · function

```
const TArray<FLKFSResult> & Audio::FLKFSAnalyzerResults::GetChannelLoudnessResults(int32 ChannelIdx) const
```

Границы Ctags · строки 416–423

```
418 Объявляет — static const TArray<FLKFSResult> EmptyArray;
420 Объявляет — const TArray<FLKFSResult>* ChannelData = ChannelResults.Find(ChannelIdx);
422 Возвращает ChannelData ? *ChannelData : EmptyArray
```

<a id="sym-1551323"></a>

## Audio::FLKFSAnalyzerResults::GetLoudnessResults

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 425 · function

```
const TArray<FLKFSResult> & Audio::FLKFSAnalyzerResults::GetLoudnessResults() const
```

Возвращает результат GetChannelLoudnessResults с аргументами ChannelIndexOverall. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 425–428

```
427 Возвращает GetChannelLoudnessResults(ChannelIndexOverall)
```

<a id="sym-1551324"></a>

## Audio::FLKFSAnalyzer::FLoudnessRange::AddShortTermEnergyMeasurement

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 434 · function

```
void Audio::FLKFSAnalyzer::FLoudnessRange::AddShortTermEnergyMeasurement(float InShortTermEnergy)
```

Границы Ctags · строки 434–438

```
436 Записывает в ShortTermEnergyHistory[ShortTermWriteIndex++] значение InShortTermEnergy
437 Записывает в ShortTermHistorySize значение FMath::Min<uint32>(ShortTermHistorySize + 1, MaxShortTermHistorySize)
```

<a id="sym-1551325"></a>

## Audio::FLKFSAnalyzer::FLoudnessRange::CalculateLoudnessRange

Source/Runtime/SignalProcessing/Private/LKFSAnalyzer.cpp, строка 440 · function

```
TOptional<FFloatInterval> Audio::FLKFSAnalyzer::FLoudnessRange::CalculateLoudnessRange() const
```

Границы Ctags · строки 440–492

```
443 Если (ShortTermHistorySize == 0)
445   Возвращает NullOpt
448 Объявляет — constexpr float AbsoluteThresholdEnergy = 1.17246636e-7f;
449 Объявляет — constexpr float RelativeThresholdEnergy = 0.01f;
451 Объявляет — const uint32 LoudnessRangeStartIndex = ShortTermWriteIndex - ShortTermHistorySize;
452 Объявляет — const uint32 LoudnessRangeEndIndex = ShortTermWriteIndex;
455 Объявляет — const float RefEnergy = LKFSAnalyzerPrivate::CalculateGatedAverageFromHistory( ShortTermEnergyHistory, static_cast<int32>(LoudnessRangeStartIndex), static_cast<int32>(LoudnessRangeEndIndex), 1 /*Stride*/, AbsoluteThresholdEnergy );
464 Объявляет — const float RelGateEnergy = FMath::Max(RefEnergy * RelativeThresholdEnergy, AbsoluteThresholdEnergy);
466 Объявляет — TArray<float> ShortTermLoudnessRelGated;
467 Вызывает ShortTermLoudnessRelGated.Reserve(ShortTermHistorySize)
469 Цикл — for (uint32 Index = LoudnessRangeStartIndex; Index < LoudnessRangeEndIndex; ++Index)
471   Объявляет — const float ShortTermEnergy = ShortTermEnergyHistory[Index];
473   Если (ShortTermEnergy >= RelGateEnergy)
475     Вызывает ShortTermLoudnessRelGated.Emplace(FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(ShortTermEnergy))
479 Если (ShortTermLoudnessRelGated.IsEmpty())
481   Возвращает NullOpt
485 Объявляет — static constexpr int32 LowerPercentile = 10;
486 Объявляет — static constexpr int32 UpperPercentile = 95;
488 Объявляет — const float LoudnessRangeMin = LKFSAnalyzerPrivate::GetPercentileValue(ShortTermLoudnessRelGated, LowerPercentile);
489 Объявляет — const float LoudnessRangeMax = LKFSAnalyzerPrivate::GetPercentileValue(ShortTermLoudnessRelGated, UpperPercentile);
491 Возвращает FFloatInterval(LoudnessRangeMin, LoudnessRangeMax)
```

<a id="sym-1551326"></a>

## Audio::LKFSUtils::TuneSlidingWindowHopSize

Source/Runtime/SignalProcessing/Private/LKFSUtils.cpp, строка 9 · function

```
void Audio::LKFSUtils::TuneSlidingWindowHopSize(int32 InAnalysisHopFrames,int32 InWindowFrames,int32 & OutBestWindowHopFrames,int32 & OutBestAnalysisHopWindows)
```

AST · строки 9–52

```
14 Объявляет — int32 MinNumSlidingWindowHopFrames = FMath::Max(1, InWindowFrames / 4);
15 Если (MinNumSlidingWindowHopFrames > InAnalysisHopFrames)
17   Записывает в MinNumSlidingWindowHopFrames значение InAnalysisHopFrames
23 Объявляет — int32 MaxNumSlidingWindowHopFrames = FMath::Max(1, (3 * InWindowFrames) / 4);
24 Если (MaxNumSlidingWindowHopFrames > InAnalysisHopFrames)
26   Записывает в MaxNumSlidingWindowHopFrames значение InAnalysisHopFrames
30 Объявляет — int32 BestWindowHopFrames = -1;
31 Объявляет — int32 BestAnalysisHopWindows = -1;
32 Объявляет — int32 BestMismatch = InAnalysisHopFrames + 2;
34 Цикл — for (int32 CandidateWindowHopFrames = MinNumSlidingWindowHopFrames; CandidateWindowHopFrames <= MaxNumSlidingWindowHopFrames; CandidateWindowHopFrames++)
36   Объявляет — int32 CandidateAnalysisHopWindows = InAnalysisHopFrames / CandidateWindowHopFrames;
38   Объявляет — int32 CandidateMismatch = FMath::Abs<int32>(InAnalysisHopFrames - (CandidateWindowHopFrames * CandidateAnalysisHopWindows));
39   Если (CandidateMismatch < BestMismatch)
41     Записывает в BestMismatch значение CandidateMismatch
42     Записывает в BestWindowHopFrames значение CandidateWindowHopFrames
43     Записывает в BestAnalysisHopWindows значение CandidateAnalysisHopWindows
48 Вызывает check(BestWindowHopFrames != -1)
50 Записывает в OutBestWindowHopFrames значение BestWindowHopFrames
51 Записывает в OutBestAnalysisHopWindows значение BestAnalysisHopWindows
```

<a id="sym-1551327"></a>

## Audio::LateReflectionsGetDelaySamples

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 13 · function

```
int32 Audio::LateReflectionsGetDelaySamples(float InSampleRate,float InPresetValue)
```

AST · строки 13–16

```
15 Возвращает (int32)((float)InSampleRate / 29761.f * InPresetValue)
```

<a id="sym-1551328"></a>

## Audio::FLateReflectionsFastSettings::FLateReflectionsFastSettings

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 18 · function

```
Audio::FLateReflectionsFastSettings::FLateReflectionsFastSettings()
```

AST · строки 18–26

```
19 Инициализирует — : LateDelayMsec(0.0f) , LateGainDB(0.0f) , Bandwidth(0.5f) , Diffusion(0.5f) , Dampening(0.5f) , Decay(0.5f) , Density(0.5f)
26 Пустое тело функции.
```

<a id="sym-1551329"></a>

## Audio::FLateReflectionsFastSettings::operator ==

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 28 · function

```
bool Audio::FLateReflectionsFastSettings::operator ==(const FLateReflectionsFastSettings & Other) const
```

AST · строки 28–40

```
30 Объявляет — bool bIsEqual = ( (Other.LateDelayMsec == LateDelayMsec) && (Other.LateGainDB == LateGainDB) && (Other.Bandwidth == Bandwidth) && (Other.Diffusion == Diffusion) && (Other.Dampening == Dampening) && (Other.Decay == Decay) && (Other.Density == Density));
39 Возвращает bIsEqual
```

<a id="sym-1551330"></a>

## Audio::FLateReflectionsFastSettings::operator !=

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 42 · function

```
bool Audio::FLateReflectionsFastSettings::operator !=(const FLateReflectionsFastSettings & Other) const
```

AST · строки 42–45

```
44 Возвращает !(*this == Other)
```

<a id="sym-1551331"></a>

## Audio::FLateReflectionsPlateOutputs::ResizeAndZero

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 47 · function

```
void Audio::FLateReflectionsPlateOutputs::ResizeAndZero(int32 InNumSamples)
```

AST · строки 47–59

```
49 Цикл — for (int32 i = 0; i < NumTaps; i++)
51   Вызывает Taps[i].Reset(InNumSamples)
52   Вызывает Taps[i].AddUninitialized(InNumSamples)
53   Вызывает FMemory::Memset(Taps[i].GetData(), 0, sizeof(float) * InNumSamples)
56 Вызывает Output.Reset(InNumSamples)
57 Вызывает Output.AddUninitialized(InNumSamples)
58 Вызывает FMemory::Memset(Output.GetData(), 0, sizeof(float) * InNumSamples)
```

<a id="sym-1551332"></a>

## Audio::FLateReflectionsPlateDelays::DefaultLeftDelays

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 62 · function

```
FLateReflectionsPlateDelays Audio::FLateReflectionsPlateDelays::DefaultLeftDelays(float InSampleRate)
```

AST · строки 62–83

```
64 Объявляет — FLateReflectionsPlateDelays Delays;
66 Записывает в Delays.NumSamplesModulatedBase значение LateReflectionsGetDelaySamples(InSampleRate, 908)
67 Записывает в Delays.NumSamplesModulatedDelta значение LateReflectionsGetDelaySamples(InSampleRate, 16)
69 Записывает в Delays.NumSamplesDelayA значение LateReflectionsGetDelaySamples(InSampleRate, 353)
70 Записывает в Delays.NumSamplesDelayB значение LateReflectionsGetDelaySamples(InSampleRate, 837)
71 Записывает в Delays.NumSamplesDelayC значение LateReflectionsGetDelaySamples(InSampleRate, 2437)
72 Записывает в Delays.NumSamplesDelayD значение LateReflectionsGetDelaySamples(InSampleRate, 590)
73 Записывает в Delays.NumSamplesAPF значение LateReflectionsGetDelaySamples(InSampleRate, 2656)
75 Записывает в Delays.NumSamplesDelayE значение LateReflectionsGetDelaySamples(InSampleRate, 187)
76 Записывает в Delays.NumSamplesDelayF значение LateReflectionsGetDelaySamples(InSampleRate, 1041)
78 Записывает в Delays.NumSamplesDelayG значение LateReflectionsGetDelaySamples(InSampleRate, 1066)
79 Записывает в Delays.NumSamplesDelayH значение LateReflectionsGetDelaySamples(InSampleRate, 1607)
80 Записывает в Delays.NumSamplesDelayI значение LateReflectionsGetDelaySamples(InSampleRate, 463)
82 Возвращает Delays
```

<a id="sym-1551333"></a>

## Audio::FLateReflectionsPlateDelays::DefaultRightDelays

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 85 · function

```
FLateReflectionsPlateDelays Audio::FLateReflectionsPlateDelays::DefaultRightDelays(float InSampleRate)
```

AST · строки 85–106

```
87 Объявляет — FLateReflectionsPlateDelays Delays;
89 Записывает в Delays.NumSamplesModulatedBase значение LateReflectionsGetDelaySamples(InSampleRate, 672)
90 Записывает в Delays.NumSamplesModulatedDelta значение LateReflectionsGetDelaySamples(InSampleRate, 16)
92 Записывает в Delays.NumSamplesDelayA значение LateReflectionsGetDelaySamples(InSampleRate, 266)
93 Записывает в Delays.NumSamplesDelayB значение LateReflectionsGetDelaySamples(InSampleRate, 1845)
94 Записывает в Delays.NumSamplesDelayC значение LateReflectionsGetDelaySamples(InSampleRate, 863)
95 Записывает в Delays.NumSamplesDelayD значение LateReflectionsGetDelaySamples(InSampleRate, 1479)
96 Записывает в Delays.NumSamplesAPF значение LateReflectionsGetDelaySamples(InSampleRate, 1800)
98 Записывает в Delays.NumSamplesDelayE значение LateReflectionsGetDelaySamples(InSampleRate, 335)
99 Записывает в Delays.NumSamplesDelayF значение LateReflectionsGetDelaySamples(InSampleRate, 1578)
101 Записывает в Delays.NumSamplesDelayG значение LateReflectionsGetDelaySamples(InSampleRate, 121)
102 Записывает в Delays.NumSamplesDelayH значение LateReflectionsGetDelaySamples(InSampleRate, 1875)
103 Записывает в Delays.NumSamplesDelayI значение LateReflectionsGetDelaySamples(InSampleRate, 1724)
105 Возвращает Delays
```

<a id="sym-1551334"></a>

## Audio::FLateReflectionsPlate::FLateReflectionsPlate

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 109 · function

```
Audio::FLateReflectionsPlate::FLateReflectionsPlate(float InSampleRate,int32 InMaxNumInternalBufferSamples,const FLateReflectionsPlateDelays & InDelays)
```

AST · строки 109–151

```
113 Инициализирует — : SampleRate(InSampleRate) , NumInternalBufferSamples(InMaxNumInternalBufferSamples) , Dampening(0.0005f) , Decay(0.50f) , Density(0.0f) , PlateDelays(InDelays)
121 Если (NumInternalBufferSamples > PlateDelays.NumSamplesDelayI)
122   Записывает в NumInternalBufferSamples значение PlateDelays.NumSamplesDelayI
124 Обновляет NumInternalBufferSamples операцией -= с (NumInternalBufferSamples % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
126 Вызывает checkf(NumInternalBufferSamples > 0, TEXT("InDelays.DelaySample2C too small"))
131 Записывает в ModulatedAPF значение MakeUnique<FDynamicDelayAPF>( -Density, PlateDelays.NumSamplesModulatedBase - PlateDelays.NumSamplesModulatedDelta, PlateDelays.NumSamplesModulatedBase + PlateDelays.NumSamplesModulatedDelta, NumInternalBufferSamples, SampleRate)
137 Записывает в DelayA значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayA, PlateDelays.NumSamplesDelayA)
138 Записывает в DelayB значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayB, PlateDelays.NumSamplesDelayB)
139 Записывает в DelayC значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayC, PlateDelays.NumSamplesDelayC)
140 Записывает в DelayD значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayD, PlateDelays.NumSamplesDelayD)
141 Записывает в LPF значение MakeUnique<FBufferOnePoleLPF>(Dampening)
142 Записывает в APF значение MakeUnique<FLongDelayAPF>( Density - 0.15f, PlateDelays.NumSamplesAPF, NumInternalBufferSamples)
146 Записывает в DelayE значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayE, PlateDelays.NumSamplesDelayE)
147 Записывает в DelayF значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayF, PlateDelays.NumSamplesDelayF)
148 Записывает в DelayG значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayG, PlateDelays.NumSamplesDelayG)
149 Записывает в DelayH значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayH, PlateDelays.NumSamplesDelayH)
150 Записывает в DelayI значение MakeUnique<FIntegerDelay>(PlateDelays.NumSamplesDelayI, PlateDelays.NumSamplesDelayI)
```

<a id="sym-1551335"></a>

## Audio::FLateReflectionsPlate::~FLateReflectionsPlate

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 153 · function

```
Audio::FLateReflectionsPlate::~FLateReflectionsPlate()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-1551336"></a>

## Audio::FLateReflectionsPlate::ProcessAudioFrames

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 158 · function

```
void Audio::FLateReflectionsPlate::ProcessAudioFrames(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InFeedbackSamples,const FAlignedFloatBuffer & InDelayModulations,FLateReflectionsPlateOutputs & OutPlateSamples)
```

AST · строки 158–222

```
166 Объявляет — const int32 InNum = InSamples.Num();
167 Вызывает OutPlateSamples.ResizeAndZero(InNum)
169 Вызывает checkf(InNum == InFeedbackSamples.Num(), TEXT("InSamples and InFeedbackSamples must have equal length"))
170 Вызывает checkf(InNum == InDelayModulations.Num(), TEXT("InSamples and InDelayModulations must have equal length"))
173 Если (InNum != InFeedbackSamples.Num())
175   Завершает вызов без значения
177 Если (InNum != InDelayModulations.Num())
179   Завершает вызов без значения
182 Объявляет — float* DataPtr = nullptr;
185 Вызывает WorkBufferA.Reset(InNum)
186 Вызывает WorkBufferA.AddUninitialized(InNum)
187 Вызывает WorkBufferB.Reset(InNum)
188 Вызывает WorkBufferB.AddUninitialized(InNum)
189 Вызывает WorkBufferC.Reset(InNum)
190 Вызывает WorkBufferC.AddUninitialized(InNum)
193 Вызывает ArrayWeightedSum(InFeedbackSamples, 1.0 - Decay, InSamples, WorkBufferA)
196 Вызывает ModulatedAPF->ProcessAudio(WorkBufferA, InDelayModulations, WorkBufferB)
199 Вызывает DelayA->ProcessAudio(WorkBufferB, OutPlateSamples.Taps[0])
200 Вызывает DelayB->ProcessAudio(OutPlateSamples.Taps[0], OutPlateSamples.Taps[1])
201 Вызывает DelayC->ProcessAudio(OutPlateSamples.Taps[1], OutPlateSamples.Taps[2])
202 Вызывает DelayD->ProcessAudio(OutPlateSamples.Taps[2], WorkBufferA)
205 Вызывает ArrayMultiplyByConstantInPlace(WorkBufferA, 1.0f - Dampening)
208 Вызывает LPF->ProcessAudio(WorkBufferA, WorkBufferB)
211 Вызывает ArrayMultiplyByConstantInPlace(WorkBufferB, 1.0f - Decay)
214 Вызывает APF->ProcessAudio(WorkBufferB, WorkBufferA, WorkBufferC)
215 Вызывает DelayE->ProcessAudio(WorkBufferC, OutPlateSamples.Taps[3])
216 Вызывает DelayF->ProcessAudio(OutPlateSamples.Taps[3], OutPlateSamples.Taps[4])
219 Вызывает DelayG->ProcessAudio(WorkBufferA, OutPlateSamples.Taps[5])
220 Вызывает DelayH->ProcessAudio(OutPlateSamples.Taps[5], OutPlateSamples.Taps[6])
221 Вызывает DelayI->ProcessAudio(OutPlateSamples.Taps[6], OutPlateSamples.Output)
```

<a id="sym-1551337"></a>

## Audio::FLateReflectionsPlate::FlushAudio

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 224 · function

```
void Audio::FLateReflectionsPlate::FlushAudio()
```

AST · строки 224–240

```
226 Вызывает DelayA->Reset()
227 Вызывает DelayB->Reset()
228 Вызывает DelayC->Reset()
229 Вызывает DelayD->Reset()
230 Вызывает DelayE->Reset()
231 Вызывает DelayF->Reset()
232 Вызывает DelayG->Reset()
233 Вызывает DelayH->Reset()
234 Вызывает DelayI->Reset()
236 Вызывает LPF->FlushAudio()
238 Вызывает ModulatedAPF->Reset()
239 Вызывает APF->Reset()
```

<a id="sym-1551338"></a>

## Audio::FLateReflectionsPlate::SetDampening

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 242 · function

```
void Audio::FLateReflectionsPlate::SetDampening(float InDampening)
```

AST · строки 242–246

```
244 Записывает в Dampening значение InDampening
245 Вызывает LPF->SetG(Dampening)
```

<a id="sym-1551339"></a>

## Audio::FLateReflectionsPlate::SetDecay

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 248 · function

```
void Audio::FLateReflectionsPlate::SetDecay(float InDecay)
```

Выполняет присваивание Decay из InDecay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в Decay значение InDecay
```

<a id="sym-1551340"></a>

## Audio::FLateReflectionsPlate::SetDensity

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 253 · function

```
void Audio::FLateReflectionsPlate::SetDensity(float InDensity)
```

AST · строки 253–258

```
255 Записывает в Density значение InDensity
256 Вызывает ModulatedAPF->SetG(FMath::Clamp(-Density, -0.9f, 0.9f))
257 Вызывает APF->SetG(Density - 0.15f)
```

<a id="sym-1551341"></a>

## Audio::FLateReflectionsPlate::GetNumInternalBufferSamples

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 260 · function

```
int32 Audio::FLateReflectionsPlate::GetNumInternalBufferSamples() const
```

AST · строки 260–263

```
262 Возвращает NumInternalBufferSamples
```

<a id="sym-1551342"></a>

## Audio::FLateReflectionsPlate::PeekDelayLine

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 265 · function

```
void Audio::FLateReflectionsPlate::PeekDelayLine(int32 InNum,FAlignedFloatBuffer & OutSamples)
```

Передаёт управление DelayI->PeekDelayLine с аргументами InNum, OutSamples. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает DelayI->PeekDelayLine(InNum, OutSamples)
```

<a id="sym-1551343"></a>

## Audio::FLateReflectionsFast::FLateReflectionsFast

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 287 · function

```
Audio::FLateReflectionsFast::FLateReflectionsFast(float InSampleRate,int32 InMaxNumInternalBufferSamples,const FLateReflectionsFastSettings & InSettings)
```

AST · строки 287–345

```
288 Инициализирует — : SampleRate(InSampleRate) , Gain(1.0f) , ModulationPhase(0.0f) , ModulationQuadPhase(PI / 2.0f) , ModulationPhaseIncrement(0.0f) , NumInternalBufferSamples(0) , Settings(InSettings) , LeftPlateDelays(FLateReflectionsPlateDelays::DefaultLeftDelays(InSampleRate)) , RightPlateDelays(FLateReflectionsPlateDelays::DefaultRightDelays(InSampleRate))
300 Записывает в Settings значение InSettings
301 Вызывает ClampSettings(Settings)
304 Записывает в LeftPlate значение MakeUnique<FLateReflectionsPlate>(SampleRate, InMaxNumInternalBufferSamples, LeftPlateDelays)
305 Записывает в RightPlate значение MakeUnique<FLateReflectionsPlate>(SampleRate, InMaxNumInternalBufferSamples, RightPlateDelays)
309 Записывает в NumInternalBufferSamples значение FMath::Min(LeftPlate->GetNumInternalBufferSamples(), RightPlate->GetNumInternalBufferSamples())
313 Объявляет — int32 MaxDelay = (int32)(SampleRate * FLateReflectionsFast::MaxLateDelayMsec / 1000.0f) + 8;
314 Записывает в PreDelay значение MakeUnique<FIntegerDelay>(MaxDelay, 0, NumInternalBufferSamples)
316 Записывает в InputLPF значение MakeUnique<FBufferOnePoleLPF>(1.0f - Settings.Bandwidth)
319 Записывает в APF1 значение MakeUnique<FLongDelayAPF>(Settings.Diffusion, LateReflectionsGetDelaySamples(SampleRate, 142), NumInternalBufferSamples)
320 Записывает в APF2 значение MakeUnique<FLongDelayAPF>(Settings.Diffusion, LateReflectionsGetDelaySamples(SampleRate, 107), NumInternalBufferSamples)
321 Записывает в APF3 значение MakeUnique<FLongDelayAPF>(Settings.Diffusion - 0.125f, LateReflectionsGetDelaySamples(SampleRate, 379), NumInternalBufferSamples)
322 Записывает в APF4 значение MakeUnique<FLongDelayAPF>(Settings.Diffusion - 0.125f, LateReflectionsGetDelaySamples(SampleRate, 277), NumInternalBufferSamples)
325 Записывает в ModulationPhaseIncrement значение 2.0 * PI / SampleRate
328 Вызывает WorkBufferA.Reset(NumInternalBufferSamples)
329 Вызывает WorkBufferB.Reset(NumInternalBufferSamples)
330 Вызывает WorkBufferC.Reset(NumInternalBufferSamples)
331 Вызывает LeftDelayModSamples.Reset(NumInternalBufferSamples)
332 Вызывает RightDelayModSamples.Reset(NumInternalBufferSamples)
334 Вызывает WorkBufferA.AddUninitialized(NumInternalBufferSamples)
335 Вызывает WorkBufferB.AddUninitialized(NumInternalBufferSamples)
336 Вызывает WorkBufferC.AddUninitialized(NumInternalBufferSamples)
337 Вызывает LeftDelayModSamples.AddUninitialized(NumInternalBufferSamples)
338 Вызывает RightDelayModSamples.AddUninitialized(NumInternalBufferSamples)
340 Вызывает LeftPlateOutputs.ResizeAndZero(NumInternalBufferSamples)
341 Вызывает RightPlateOutputs.ResizeAndZero(NumInternalBufferSamples)
344 Вызывает ApplySettings()
```

<a id="sym-1551344"></a>

## Audio::FLateReflectionsFast::~FLateReflectionsFast

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 347 · function

```
Audio::FLateReflectionsFast::~FLateReflectionsFast()
```

AST · строки 347–348

```
348 Пустое тело функции.
```

<a id="sym-1551345"></a>

## Audio::FLateReflectionsFast::ClampSettings

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 350 · function

```
void Audio::FLateReflectionsFast::ClampSettings(FLateReflectionsFastSettings & InOutSettings)
```

AST · строки 350–360

```
353 Записывает в InOutSettings.LateDelayMsec значение FMath::Clamp(InOutSettings.LateDelayMsec, MinLateDelayMsec, MaxLateDelayMsec)
354 Записывает в InOutSettings.LateGainDB значение FMath::Min(InOutSettings.LateGainDB, FLateReflectionsFast::MaxLateGainDB)
355 Записывает в InOutSettings.Bandwidth значение FMath::Clamp(InOutSettings.Bandwidth, MinBandwidth, MaxBandwidth)
356 Записывает в InOutSettings.Dampening значение FMath::Clamp(InOutSettings.Dampening, MinDampening, MaxDampening)
357 Записывает в InOutSettings.Diffusion значение FMath::Clamp(InOutSettings.Diffusion, MinDiffusion, MaxDiffusion)
358 Записывает в InOutSettings.Decay значение FMath::Clamp(InOutSettings.Decay, MinDecay, MaxDecay)
359 Записывает в InOutSettings.Density значение FMath::Clamp(InOutSettings.Density, MinDensity, MaxDensity)
```

<a id="sym-1551346"></a>

## Audio::FLateReflectionsFast::SetSettings

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 363 · function

```
void Audio::FLateReflectionsFast::SetSettings(const FLateReflectionsFastSettings & InSettings)
```

AST · строки 363–368

```
365 Записывает в Settings значение InSettings
366 Вызывает ClampSettings(Settings)
367 Вызывает ApplySettings()
```

<a id="sym-1551347"></a>

## Audio::FLateReflectionsFast::ProcessAudio

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 370 · function

```
void Audio::FLateReflectionsFast::ProcessAudio(const FAlignedFloatBuffer & InSamples,const int32 InNumChannels,FAlignedFloatBuffer & OutLeftSamples,FAlignedFloatBuffer & OutRightSamples)
```

AST · строки 370–400

```
372 Вызывает checkf((InNumChannels == 1) || (InNumChannels == 2), TEXT("FLateReflections only supports 1 or 2 channel input audio"))
374 Объявляет — const int32 InNum = InSamples.Num();
375 Объявляет — const int32 InNumFrames = InNum / InNumChannels;
377 Вызывает OutLeftSamples.Reset(InNumFrames)
378 Вызывает OutRightSamples.Reset(InNumFrames)
380 Вызывает OutLeftSamples.AddUninitialized(InNumFrames)
381 Вызывает OutRightSamples.AddUninitialized(InNumFrames)
383 Объявляет — const float* InSampleData = InSamples.GetData();
384 Объявляет — float* OutLeftSampleData = OutLeftSamples.GetData();
385 Объявляет — float* OutRightSampleData = OutRightSamples.GetData();
387 Объявляет — int32 FramesLeftOver = InNumFrames;
388 Объявляет — int32 InPos = 0;
389 Объявляет — int32 OutPos = 0;
390 Цикл с условием — while (FramesLeftOver > 0)
392   Объявляет — int32 FramesToProcess = FMath::Min(NumInternalBufferSamples, FramesLeftOver);
394   Вызывает ProcessAudioBuffer(&InSampleData[InPos], FramesToProcess, InNumChannels, &OutLeftSampleData[OutPos], &OutRightSampleData[OutPos])
396   Обновляет FramesLeftOver операцией -= с FramesToProcess
397   Обновляет InPos операцией += с FramesToProcess * InNumChannels
398   Обновляет OutPos операцией += с FramesToProcess
```

<a id="sym-1551348"></a>

## Audio::FLateReflectionsFast::FlushAudio

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 402 · function

```
void Audio::FLateReflectionsFast::FlushAudio()
```

AST · строки 402–415

```
404 Вызывает PreDelay->Reset()
406 Вызывает InputLPF->FlushAudio()
408 Вызывает APF1->Reset()
409 Вызывает APF2->Reset()
410 Вызывает APF3->Reset()
411 Вызывает APF4->Reset()
413 Вызывает LeftPlate->FlushAudio()
414 Вызывает RightPlate->FlushAudio()
```

<a id="sym-1551349"></a>

## Audio::FLateReflectionsFast::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 418 · function

```
void Audio::FLateReflectionsFast::ProcessAudioBuffer(const float * InSampleData,const int32 InNumFrames,const int32 InNumChannels,float * OutLeftSampleData,float * OutRightSampleData)
```

AST · строки 418–526

```
420 Вызывает checkf((1 == InNumChannels) || (2 == InNumChannels), TEXT("FLateReflections only supports 1 and 2 channel input audio"))
423 Вызывает WorkBufferA.Reset(InNumFrames)
424 Вызывает WorkBufferB.Reset(InNumFrames)
425 Вызывает LeftDelayModSamples.Reset(InNumFrames)
426 Вызывает RightDelayModSamples.Reset(InNumFrames)
428 Вызывает WorkBufferA.AddUninitialized(InNumFrames)
429 Вызывает WorkBufferB.AddUninitialized(InNumFrames)
430 Вызывает LeftDelayModSamples.AddUninitialized(InNumFrames)
431 Вызывает RightDelayModSamples.AddUninitialized(InNumFrames)
434 Если (InNumChannels == 1)
436   Вызывает FMemory::Memcpy(WorkBufferA.GetData(), InSampleData, sizeof(float) * InNumFrames)
438 Иначе
438   Если (InNumChannels == 2)
440     Вызывает BufferSum2ChannelToMonoFast(InSampleData, WorkBufferA.GetData(), InNumFrames)
442   Иначе
445     Вызывает FMemory::Memset(OutLeftSampleData, 0, sizeof(float) * InNumFrames)
446     Вызывает FMemory::Memset(OutRightSampleData, 0, sizeof(float) * InNumFrames)
447     Завершает вызов без значения
451 Вызывает ArrayMultiplyByConstantInPlace(WorkBufferA, Settings.Bandwidth * Gain / InNumChannels)
454 Вызывает PreDelay->ProcessAudio(WorkBufferA, WorkBufferB)
457 Вызывает InputLPF->ProcessAudio(WorkBufferB, WorkBufferA)
458 Вызывает APF1->ProcessAudio(WorkBufferA, WorkBufferB)
459 Вызывает APF2->ProcessAudio(WorkBufferB, WorkBufferA)
460 Вызывает APF3->ProcessAudio(WorkBufferA, WorkBufferB)
461 Вызывает APF4->ProcessAudio(WorkBufferB, WorkBufferA)
466 Вызывает LeftPlate->PeekDelayLine(InNumFrames, WorkBufferB)
467 Вызывает RightPlate->PeekDelayLine(InNumFrames, WorkBufferC)
470 Вызывает GeneraterPlateModulations(InNumFrames, LeftDelayModSamples, RightDelayModSamples)
473 Вызывает LeftPlate->ProcessAudioFrames(WorkBufferA, WorkBufferC, LeftDelayModSamples, LeftPlateOutputs)
474 Вызывает RightPlate->ProcessAudioFrames(WorkBufferA, WorkBufferB, RightDelayModSamples, RightPlateOutputs)
476 Объявляет — TArrayView<float> OutLeftSampleDataView(OutLeftSampleData, InNumFrames);
477 Объявляет — TArrayView<float> OutRightSampleDataView(OutRightSampleData, InNumFrames);
479 Объявляет — TArrayView<const float> LeftTaps1View(LeftPlateOutputs.Taps[1].GetData(), InNumFrames);
480 Объявляет — TArrayView<const float> LeftTaps2View(LeftPlateOutputs.Taps[2].GetData(), InNumFrames);
481 Объявляет — TArrayView<const float> LeftTaps3View(LeftPlateOutputs.Taps[3].GetData(), InNumFrames);
482 Объявляет — TArrayView<const float> LeftTaps4View(LeftPlateOutputs.Taps[4].GetData(), InNumFrames);
483 Объявляет — TArrayView<const float> LeftTaps5View(LeftPlateOutputs.Taps[5].GetData(), InNumFrames);
484 Объявляет — TArrayView<const float> LeftTaps6View(LeftPlateOutputs.Taps[6].GetData(), InNumFrames);
486 Объявляет — TArrayView<const float> RightTaps1View(RightPlateOutputs.Taps[1].GetData(), InNumFrames);
487 Объявляет — TArrayView<const float> RightTaps2View(RightPlateOutputs.Taps[2].GetData(), InNumFrames);
488 Объявляет — TArrayView<const float> RightTaps3View(RightPlateOutputs.Taps[3].GetData(), InNumFrames);
489 Объявляет — TArrayView<const float> RightTaps4View(RightPlateOutputs.Taps[4].GetData(), InNumFrames);
490 Объявляет — TArrayView<const float> RightTaps5View(RightPlateOutputs.Taps[5].GetData(), InNumFrames);
491 Объявляет — TArrayView<const float> RightTaps6View(RightPlateOutputs.Taps[6].GetData(), InNumFrames);
502 Вызывает FMemory::Memcpy(OutLeftSampleData, RightPlateOutputs.Taps[0].GetData(), InNumFrames * sizeof(float))
503 Вызывает ArrayMixIn(RightTaps2View, OutLeftSampleDataView)
504 Вызывает ArraySubtractInPlace2(OutLeftSampleDataView, RightTaps4View)
505 Вызывает ArrayMixIn(RightTaps6View, OutLeftSampleDataView)
506 Вызывает ArraySubtractInPlace2(OutLeftSampleDataView, LeftTaps1View)
507 Вызывает ArraySubtractInPlace2(OutLeftSampleDataView, LeftTaps3View)
508 Вызывает ArraySubtractInPlace2(OutLeftSampleDataView, LeftTaps5View)
519 Вызывает FMemory::Memcpy(OutRightSampleData, LeftPlateOutputs.Taps[0].GetData(), InNumFrames * sizeof(float))
520 Вызывает ArrayMixIn(LeftTaps2View, OutRightSampleDataView)
521 Вызывает ArraySubtractInPlace2(OutRightSampleDataView, LeftTaps4View)
522 Вызывает ArrayMixIn(LeftTaps6View, OutRightSampleDataView)
523 Вызывает ArraySubtractInPlace2(OutRightSampleDataView, RightTaps1View)
524 Вызывает ArraySubtractInPlace2(OutRightSampleDataView, RightTaps3View)
525 Вызывает ArraySubtractInPlace2(OutRightSampleDataView, RightTaps5View)
```

<a id="sym-1551350"></a>

## Audio::FLateReflectionsFast::ApplySettings

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 528 · function

```
void Audio::FLateReflectionsFast::ApplySettings()
```

AST · строки 528–550

```
531 Записывает в Gain значение FMath::Pow(10.0f, Settings.LateGainDB/ 20.0f)
534 Вызывает PreDelay->SetDelayLengthSamples((int32)(Settings.LateDelayMsec * SampleRate / 1000.0f))
536 Вызывает InputLPF->SetG(1.0f - Settings.Bandwidth)
538 Вызывает APF1->SetG(Settings.Diffusion)
539 Вызывает APF2->SetG(Settings.Diffusion)
540 Вызывает APF3->SetG(Settings.Diffusion - 0.125f)
541 Вызывает APF4->SetG(Settings.Diffusion - 0.125f)
543 Вызывает LeftPlate->SetDensity(Settings.Density)
544 Вызывает LeftPlate->SetDampening(Settings.Dampening)
545 Вызывает LeftPlate->SetDecay(Settings.Decay)
547 Вызывает RightPlate->SetDensity(Settings.Density)
548 Вызывает RightPlate->SetDampening(Settings.Dampening)
549 Вызывает RightPlate->SetDecay(Settings.Decay)
```

<a id="sym-1551351"></a>

## Audio::FLateReflectionsFast::GeneraterPlateModulations

Source/Runtime/SignalProcessing/Private/LateReflectionsFast.cpp, строка 553 · function

```
void Audio::FLateReflectionsFast::GeneraterPlateModulations(const int32 InNum,FAlignedFloatBuffer & OutLeftDelays,FAlignedFloatBuffer & OutRightDelays)
```

AST · строки 553–583

```
555 Вызывает OutLeftDelays.Reset(InNum)
556 Вызывает OutRightDelays.Reset(InNum)
557 Вызывает OutLeftDelays.AddUninitialized(InNum)
558 Вызывает OutRightDelays.AddUninitialized(InNum)
561 Объявляет — float* LeftModData = OutLeftDelays.GetData();
562 Объявляет — float* RightModData = OutRightDelays.GetData();
563 Цикл — for (int32 i = 0; i < InNum; i++)
565   Объявляет — float NormalPhaseOut = 0.5f * FastSin(ModulationPhase) + 0.5f;
566   Объявляет — float QuadPhaseOut = 0.5f * FastSin(ModulationQuadPhase) + 0.5f;
567   Обновляет ModulationPhase операцией += с ModulationPhaseIncrement
569   Если (ModulationPhase > PI)
571     Обновляет ModulationPhase операцией -= с 2 * PI
574   Обновляет ModulationQuadPhase операцией += с ModulationPhaseIncrement
575   Если (ModulationQuadPhase > PI)
577     Обновляет ModulationQuadPhase операцией -= с 2 * PI
580   Записывает в LeftModData[i] значение LeftPlateDelays.NumSamplesModulatedBase + (NormalPhaseOut * LeftPlateDelays.NumSamplesModulatedDelta)
581   Записывает в RightModData[i] значение RightPlateDelays.NumSamplesModulatedBase + (QuadPhaseOut * RightPlateDelays.NumSamplesModulatedDelta)
```

<a id="sym-1551352"></a>

## Audio::FLinearInterpFractionalDelay::FLinearInterpFractionalDelay

Source/Runtime/SignalProcessing/Private/LinearInterpFractionalDelay.cpp, строка 10 · function

```
Audio::FLinearInterpFractionalDelay::FLinearInterpFractionalDelay(int32 InMaxDelay,int32 InMaxNumInternalBufferSamples)
```

AST · строки 10–45

```
11 Инициализирует — : MaxDelay(InMaxDelay) , NumInternalBufferSamples(InMaxNumInternalBufferSamples) , UpperDelayPos(nullptr) , LowerDelayPos(nullptr)
16 Вызывает checkf(MaxDelay > 0, TEXT("InMaxDelay must be greater than zero"))
17 Если (MaxDelay < 1)
19   Записывает в MaxDelay значение 1
22 Цикл с условием — while (0 != (NumInternalBufferSamples % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER))
24   Операция — NumInternalBufferSamples--
26 Если (NumInternalBufferSamples < 1)
28   Записывает в NumInternalBufferSamples значение AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER
32 Записывает в DelayLine значение MakeUnique<FAlignedBlockBuffer>((2 * (MaxDelay + 1)) + NumInternalBufferSamples, MaxDelay + NumInternalBufferSamples + 1)
33 Вызывает DelayLine->AddZeros(MaxDelay + 1)
35 Вызывает IntegerDelayOffsets.Reset(NumInternalBufferSamples)
36 Вызывает IntegerDelayOffsets.AddUninitialized(NumInternalBufferSamples)
38 Цикл — for (int32 i = 0; i < NumInternalBufferSamples; i++)
40   Записывает в IntegerDelayOffsets[i] значение i + MaxDelay
43 Записывает в UpperDelayPos значение (int*)FMemory::Malloc(4 * sizeof(int), AUDIO_BUFFER_ALIGNMENT)
44 Записывает в LowerDelayPos значение (int*)FMemory::Malloc(4 * sizeof(int), AUDIO_BUFFER_ALIGNMENT)
```

<a id="sym-1551353"></a>

## Audio::FLinearInterpFractionalDelay::~FLinearInterpFractionalDelay

Source/Runtime/SignalProcessing/Private/LinearInterpFractionalDelay.cpp, строка 49 · function

```
Audio::FLinearInterpFractionalDelay::~FLinearInterpFractionalDelay()
```

AST · строки 49–53

```
51 Вызывает FMemory::Free(UpperDelayPos)
52 Вызывает FMemory::Free(LowerDelayPos)
```

<a id="sym-1551354"></a>

## Audio::FLinearInterpFractionalDelay::Reset

Source/Runtime/SignalProcessing/Private/LinearInterpFractionalDelay.cpp, строка 57 · function

```
void Audio::FLinearInterpFractionalDelay::Reset()
```

AST · строки 57–61

```
59 Вызывает DelayLine->ClearSamples()
60 Вызывает DelayLine->AddZeros(MaxDelay + 1)
```

<a id="sym-1551355"></a>

## Audio::FLinearInterpFractionalDelay::ProcessAudio

Source/Runtime/SignalProcessing/Private/LinearInterpFractionalDelay.cpp, строка 64 · function

```
void Audio::FLinearInterpFractionalDelay::ProcessAudio(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InDelays,FAlignedFloatBuffer & OutSamples)
```

AST · строки 64–98

```
66 Объявляет — const int32 InNum = InSamples.Num();
67 Вызывает checkf(InNum == InDelays.Num(), TEXT("Input buffers must be equal length"))
70 Вызывает OutSamples.Reset(InNum)
71 Вызывает OutSamples.AddUninitialized(InNum)
73 Если (InNum != InDelays.Num())
76   Если (InNum > 0)
78     Вызывает FMemory::Memset(OutSamples.GetData(), 0, sizeof(float) * InNum)
80   Завершает вызов без значения
84 Объявляет — float* OutSampleData = OutSamples.GetData();
85 Объявляет — const float* InSampleData = InSamples.GetData();
86 Объявляет — const float* InDelayData = InDelays.GetData();
89 Объявляет — int32 LeftOver = InNum;
90 Объявляет — int32 BufferPos = 0;
91 Цикл с условием — while (LeftOver > 0)
93   Объявляет — int32 NumToProcess = FMath::Min(LeftOver, NumInternalBufferSamples);
94   Вызывает ProcessAudioBlock(&InSampleData[BufferPos], &InDelayData[BufferPos], NumToProcess, &OutSampleData[BufferPos])
95   Обновляет BufferPos операцией += с NumToProcess
96   Обновляет LeftOver операцией -= с NumToProcess
```

<a id="sym-1551356"></a>

## Audio::FLinearInterpFractionalDelay::ProcessAudioBlock

Source/Runtime/SignalProcessing/Private/LinearInterpFractionalDelay.cpp, строка 100 · function

```
void Audio::FLinearInterpFractionalDelay::ProcessAudioBlock(const float * InSamples,const float * InDelays,const int32 InNum,float * OutSamples)
```

AST · строки 100–114

```
102 Вызывает checkf(0 == (InNum % 4), TEXT("Array length must be multiple of 4"))
105 Вызывает DelayLine->AddSamples(InSamples, InNum)
107 Объявляет — const float* DelayData = DelayLine->InspectSamples(InNum + MaxDelay + 1);
108 Объявляет — const int32* IntegerDelayOffsetData = IntegerDelayOffsets.GetData();
110 Вызывает ArrayLerpFractionalDelay(InSamples, InDelays, DelayData, IntegerDelayOffsetData, UpperDelayPos, LowerDelayPos, InNum, OutSamples, (float)MaxDelay)
113 Вызывает DelayLine->RemoveSamples(InNum)
```

<a id="sym-1551357"></a>

## Audio::FLinkwitzRileyBandSplitter::Init

Source/Runtime/SignalProcessing/Private/LinkwitzRileyBandSplitter.cpp, строка 11 · function

```
void Audio::FLinkwitzRileyBandSplitter::Init(const int32 InChannels,const float InSampleRate,const EFilterOrder InFilterOrder,const bool bInPhaseCompensate,const TArray<float> & InCrossovers)
```

AST · строки 11–76

```
13 Записывает в NumBands значение InCrossovers.Num() + 1
14 Записывает в NumChannels значение InChannels
16 Если (NumBands <= 1)
18   Завершает вызов без значения
21 Записывает в FilterOrder значение InFilterOrder
22 Записывает в SampleRate значение InSampleRate
24 Вызывает BandFilters.Reset(NumBands)
25 Вызывает BandFilters.AddDefaulted(NumBands)
27 Вызывает Crossovers.Reset(InCrossovers.Num())
28 Перебор — for (float Crossover : InCrossovers)
30   Вызывает Crossovers.Add({ Crossover, GetBandwidthFromQ(GetQ(InFilterOrder)) })
41 Вызывает BandFilters[0].Filters.AddDefaulted(NumBands - 1)
43 Цикл — for (int32 BandId = 1; BandId < NumBands; BandId++)
45   Объявляет — const int32 NumFilters = NumBands - BandId;
46   Вызывает BandFilters[BandId].Filters.AddDefaulted( bInPhaseCompensate ? NumFilters : FMath::Clamp(NumFilters, 1, 2) )
50 Вызывает BandFilters[0][0].Init(FilterOrder, SampleRate, NumChannels, Crossovers[0].Frequency, EBiquadFilter::ButterworthLowPass, Crossovers[0].Bandwidth)
52 Цикл — for (int32 FilterId = 1; FilterId < BandFilters[0].Filters.Num(); FilterId++)
54   Вызывает BandFilters[0][FilterId].Init(FilterOrder, SampleRate, NumChannels, Crossovers[FilterId].Frequency, EBiquadFilter::AllPass, Crossovers[FilterId].Bandwidth)
58 Вызывает BandFilters[NumBands - 1][0].Init(FilterOrder, SampleRate, NumChannels, Crossovers[Crossovers.Num() - 1].Frequency, EBiquadFilter::ButterworthHighPass, Crossovers[Crossovers.Num() - 1].Bandwidth)
60 Если (NumBands <= 2)
62   Завершает вызов без значения
65 Цикл — for (int32 BandId = 1; BandId < NumBands - 1; BandId++)
67   Вызывает BandFilters[BandId][0].Init(FilterOrder, SampleRate, NumChannels, Crossovers[BandId - 1].Frequency, EBiquadFilter::ButterworthHighPass, Crossovers[BandId - 1].Bandwidth)
68   Вызывает BandFilters[BandId][1].Init(FilterOrder, SampleRate, NumChannels, Crossovers[BandId].Frequency, EBiquadFilter::ButterworthLowPass, Crossovers[BandId].Bandwidth)
70   Цикл — for (int32 FilterId = 2; FilterId < BandFilters[BandId].Filters.Num(); FilterId++)
72     Объявляет — const int32 CrossoverId = BandId + FilterId - 1;
73     Вызывает BandFilters[BandId][FilterId].Init(FilterOrder, SampleRate, NumChannels, Crossovers[CrossoverId].Frequency, EBiquadFilter::AllPass, Crossovers[CrossoverId].Bandwidth)
```

<a id="sym-1551358"></a>

## Audio::FLinkwitzRileyBandSplitter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/LinkwitzRileyBandSplitter.cpp, строка 89 · function

```
void Audio::FLinkwitzRileyBandSplitter::ProcessAudioFrame(const float * InBuffer,FMultibandBuffer & OutBuffer)
```

AST · строки 89–135

```
91 Если (NumBands <= 1)
94   Вызывает CopyToBuffer(OutBuffer[0], InBuffer, NumChannels)
96   Завершает вызов без значения
99 Вызывает SharedBuffer.Reset(NumChannels)
100 Вызывает SharedBuffer.AddZeroed(NumChannels)
101 Объявляет — float* SharedBufferPtr = SharedBuffer.GetData();
103 Вызывает CopyToBuffer(SharedBufferPtr, InBuffer, NumChannels)
105 Вызывает BandWorkBuffer.Reset(NumChannels)
106 Вызывает BandWorkBuffer.AddZeroed(NumChannels)
107 Объявляет — float* BandBufferPtr = BandWorkBuffer.GetData();
109 Цикл — for (int32 BandId = 0; BandId < NumBands; BandId++)
111   Объявляет — int32 FilterId = 0;
114   Если (BandId > 0)
116     Вызывает BandFilters[BandId][0].ProcessAudioFrame(SharedBufferPtr, SharedBufferPtr)
117     Операция — FilterId++
120   Вызывает CopyToBuffer(BandBufferPtr, SharedBufferPtr, NumChannels)
122   Цикл — for (; FilterId < BandFilters[BandId].Filters.Num(); FilterId++)
124     Вызывает BandFilters[BandId][FilterId].ProcessAudioFrame(BandBufferPtr, BandBufferPtr)
127   Объявляет — constexpr int32 IsOddBitMask = 0x00000001;
128   Если ((static_cast<int32>(FilterOrder) & IsOddBitMask) && (BandId & IsOddBitMask))
130     Вызывает InvertBuffer(BandBufferPtr, NumChannels)
133   Вызывает CopyToBuffer(OutBuffer[BandId], BandBufferPtr, NumChannels)
```

<a id="sym-1551359"></a>

## Audio::FLinkwitzRileyBandSplitter::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/LinkwitzRileyBandSplitter.cpp, строка 137 · function

```
void Audio::FLinkwitzRileyBandSplitter::ProcessAudioBuffer(const float * InBuffer,FMultibandBuffer & OutBuffer,const int32 NumFrames)
```

AST · строки 137–187

```
139 Вызывает check(OutBuffer.NumBands > 0)
140 Вызывает check(OutBuffer.NumSamples >= NumFrames * NumChannels)
142 Объявляет — const int32 NumSamples = NumChannels * NumFrames;
144 Если (NumBands <= 1)
147   Вызывает CopyToBuffer(OutBuffer[0], InBuffer, NumSamples)
149   Завершает вызов без значения
152 Вызывает SharedAlignedBuffer.SetNumZeroed(NumSamples, EAllowShrinking::No)
153 Вызывает BandAlignedBuffer.SetNumUninitialized(NumSamples, EAllowShrinking::No)
155 Объявляет — float* const SharedBufferPtr = SharedAlignedBuffer.GetData();
156 Объявляет — float* const BandBufferPtr = BandAlignedBuffer.GetData();
158 Вызывает CopyToBuffer(SharedBufferPtr, InBuffer, NumSamples)
160 Цикл — for (int32 BandId = 0; BandId < NumBands; BandId++)
162   Объявляет — int32 FilterId = 0;
165   Если (BandId > 0)
167     Вызывает BandFilters[BandId][0].ProcessAudioBuffer(SharedBufferPtr, SharedBufferPtr, NumFrames)
168     Операция — FilterId++
171   Вызывает CopyToBuffer(BandBufferPtr, SharedBufferPtr, NumSamples)
173   Цикл — for (; FilterId < BandFilters[BandId].Filters.Num(); FilterId++)
175     Вызывает BandFilters[BandId][FilterId].ProcessAudioBuffer(BandBufferPtr, BandBufferPtr, NumFrames)
178   Объявляет — constexpr int32 IsOddBitMask = 0x00000001;
179   Если ((static_cast<int32>(FilterOrder) & IsOddBitMask) && (BandId & IsOddBitMask))
181     Объявляет — TArrayView<float> BandBufferView(BandBufferPtr, NumSamples);
182     Вызывает ArrayMultiplyByConstantInPlace(BandBufferView, -1.f)
185   Вызывает CopyToBuffer(OutBuffer[BandId], BandBufferPtr, NumSamples)
```

<a id="sym-1551360"></a>

## Audio::FLinkwitzRileyBandSplitter::SetCrossovers

Source/Runtime/SignalProcessing/Private/LinkwitzRileyBandSplitter.cpp, строка 190 · function

```
void Audio::FLinkwitzRileyBandSplitter::SetCrossovers(const TArray<float> & InCrossoverFrequencies)
```

AST · строки 190–232

```
192 Если (InCrossoverFrequencies.Num() != Crossovers.Num())
194   Завершает вызов без значения
197 Вызывает Crossovers.Reset(InCrossoverFrequencies.Num())
198 Перебор — for (float Crossover : InCrossoverFrequencies)
200   Вызывает Crossovers.Add({ Crossover, GetBandwidthFromQ(GetQ(FilterOrder)) })
205 Вызывает BandFilters[0][0].SetParams(EBiquadFilter::ButterworthLowPass, Crossovers[0].Frequency, Crossovers[0].Bandwidth)
207 Цикл — for (int32 FilterId = 1; FilterId < BandFilters[0].Filters.Num(); FilterId++)
209   Вызывает BandFilters[0][FilterId].SetParams(EBiquadFilter::AllPass, Crossovers[FilterId].Frequency, Crossovers[FilterId].Bandwidth)
213 Вызывает BandFilters[NumBands - 1][0].SetParams(EBiquadFilter::ButterworthHighPass, Crossovers[Crossovers.Num() - 1].Frequency, Crossovers[Crossovers.Num() - 1].Bandwidth)
215 Если (NumBands <= 2)
217   Завершает вызов без значения
221 Цикл — for (int32 BandId = 1; BandId < NumBands - 1; BandId++)
223   Вызывает BandFilters[BandId][0].SetParams(EBiquadFilter::ButterworthHighPass, Crossovers[BandId - 1].Frequency, Crossovers[BandId - 1].Bandwidth)
224   Вызывает BandFilters[BandId][1].SetParams(EBiquadFilter::ButterworthLowPass, Crossovers[BandId].Frequency, Crossovers[BandId].Bandwidth)
226   Цикл — for (int32 FilterId = 2; FilterId < BandFilters[BandId].Filters.Num(); FilterId++)
228     Объявляет — const int32 CrossoverId = BandId + FilterId - 1;
229     Вызывает BandFilters[BandId][FilterId].SetParams(EBiquadFilter::AllPass, Crossovers[CrossoverId].Frequency, Crossovers[CrossoverId].Bandwidth)
```

<a id="sym-1551361"></a>

## Audio::FLinkwitzRileyBandSplitter::CopyToBuffer

Source/Runtime/SignalProcessing/Private/LinkwitzRileyBandSplitter.cpp, строка 234 · function

```
void Audio::FLinkwitzRileyBandSplitter::CopyToBuffer(float * Destination,const float * Origin,const int32 NumSamples)
```

AST · строки 234–237

```
236 Вызывает FMemory::Memcpy(Destination, Origin, NumSamples * sizeof(float))
```

<a id="sym-1551362"></a>

## Audio::FLinkwitzRileyBandSplitter::InvertBuffer

Source/Runtime/SignalProcessing/Private/LinkwitzRileyBandSplitter.cpp, строка 239 · function

```
void Audio::FLinkwitzRileyBandSplitter::InvertBuffer(float * Buffer,const int32 NumSamples)
```

AST · строки 239–245

```
241 Цикл — for (int32 Sample = 0; Sample < NumSamples; Sample++)
243   Обновляет Buffer[Sample] операцией *= с -1.f
```

<a id="sym-1551363"></a>

## Audio::FLinkwitzRileyBandSplitter::GetQ

Source/Runtime/SignalProcessing/Private/LinkwitzRileyBandSplitter.cpp, строка 247 · function

```
float Audio::FLinkwitzRileyBandSplitter::GetQ(EFilterOrder InFilterOrder)
```

AST · строки 247–271

```
261 Объявляет — const int32 NumFilters = static_cast<int32>(InFilterOrder);
263 Если (ensure(NumFilters > 0) == false)
265   Возвращает 1.f
268 Объявляет — const float Qdb = (3.f * NumFilters - 6.f) / NumFilters;
270 Возвращает Audio::ConvertToLinear(Qdb)
```

<a id="sym-1551364"></a>

## Audio::FLongDelayAPF::FLongDelayAPF

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 10 · function

```
Audio::FLongDelayAPF::FLongDelayAPF(float InG,int32 InNumDelaySamples,int32 InMaxNumInternalBufferSamples)
```

AST · строки 10–33

```
11 Инициализирует — : G(InG), NumDelaySamples(InNumDelaySamples), NumInternalBufferSamples(InMaxNumInternalBufferSamples)
16 Если (NumInternalBufferSamples > NumDelaySamples)
18   Записывает в NumInternalBufferSamples значение NumDelaySamples
21   Обновляет NumInternalBufferSamples операцией -= с (NumInternalBufferSamples % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
24 Вызывает checkf(NumInternalBufferSamples > 1, TEXT("Invalid internal buffer length"))
27 Записывает в DelayLine значение MakeUnique<FAlignedBlockBuffer>(2 * NumInternalBufferSamples + NumDelaySamples, NumInternalBufferSamples)
28 Вызывает DelayLine->AddZeros(NumDelaySamples)
31 Вызывает WorkBuffer.Reset(NumInternalBufferSamples)
32 Вызывает WorkBuffer.AddUninitialized(NumInternalBufferSamples)
```

<a id="sym-1551365"></a>

## Audio::FLongDelayAPF::~FLongDelayAPF

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 35 · function

```
Audio::FLongDelayAPF::~FLongDelayAPF()
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1551366"></a>

## Audio::FLongDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 38 · function

```
void Audio::FLongDelayAPF::ProcessAudio(FAlignedFloatBuffer & Samples)
```

AST · строки 38–63

```
40 Объявляет — const int32 InNum = Samples.Num();
42 Объявляет — float* InData = Samples.GetData();
43 Объявляет — float* OutDelayData = WorkBuffer.GetData();
46 Объявляет — int32 LeftOver = InNum;
47 Объявляет — int32 BufferIndex = 0;
48 Цикл с условием — while (LeftOver != 0)
51   Объявляет — int32 NumToProcess = FMath::Min<int32>(NumInternalBufferSamples, LeftOver);
52   Объявляет — const float* InDelayData = DelayLine->InspectSamples(NumToProcess);
54   Вызывает ProcessAudioBlock(&InData[BufferIndex], InDelayData, NumToProcess, &InData[BufferIndex], OutDelayData)
57   Вызывает DelayLine->RemoveSamples(NumToProcess)
58   Вызывает DelayLine->AddSamples(OutDelayData, NumToProcess)
60   Обновляет LeftOver операцией -= с NumToProcess
61   Обновляет BufferIndex операцией += с NumToProcess
```

<a id="sym-1551367"></a>

## Audio::FLongDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 65 · function

```
void Audio::FLongDelayAPF::ProcessAudio(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples)
```

AST · строки 65–95

```
67 Объявляет — const float* InData = InSamples.GetData();
68 Объявляет — const int32 InNum = InSamples.Num();
69 Объявляет — float* OutDelayData = WorkBuffer.GetData();
72 Вызывает OutSamples.Reset(InNum)
73 Вызывает OutSamples.AddUninitialized(InNum)
74 Объявляет — float* OutData = OutSamples.GetData();
78 Объявляет — int32 LeftOver = InNum;
79 Объявляет — int32 BufferIndex = 0;
80 Цикл с условием — while (LeftOver != 0)
83   Объявляет — int32 NumToProcess = FMath::Min<int32>(NumInternalBufferSamples, LeftOver);
84   Объявляет — const float* InDelayData = DelayLine->InspectSamples(NumToProcess);
86   Вызывает ProcessAudioBlock(&InData[BufferIndex], InDelayData, NumToProcess, &OutData[BufferIndex], OutDelayData)
89   Вызывает DelayLine->RemoveSamples(NumToProcess)
90   Вызывает DelayLine->AddSamples(OutDelayData, NumToProcess)
92   Обновляет LeftOver операцией -= с NumToProcess
93   Обновляет BufferIndex операцией += с NumToProcess
```

<a id="sym-1551368"></a>

## Audio::FLongDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 97 · function

```
void Audio::FLongDelayAPF::ProcessAudio(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples,FAlignedFloatBuffer & OutDelaySamples)
```

AST · строки 97–128

```
99 Объявляет — const float* InData = InSamples.GetData();
100 Объявляет — const int32 InNum = InSamples.Num();
103 Вызывает OutSamples.Reset(InNum)
104 Вызывает OutSamples.AddUninitialized(InNum)
105 Вызывает OutDelaySamples.Reset(InNum)
106 Вызывает OutDelaySamples.AddUninitialized(InNum)
108 Объявляет — float* OutData = OutSamples.GetData();
109 Объявляет — float* OutDelayData = OutDelaySamples.GetData();
112 Объявляет — int32 LeftOver = InNum;
113 Объявляет — int32 BufferIndex = 0;
114 Цикл с условием — while (LeftOver != 0)
116   Объявляет — int32 NumToProcess = FMath::Min<int32>(NumInternalBufferSamples, LeftOver);
117   Объявляет — const float* InDelayData = DelayLine->InspectSamples(NumToProcess);
119   Вызывает ProcessAudioBlock(&InData[BufferIndex], InDelayData, NumToProcess, &OutData[BufferIndex], &OutDelayData[BufferIndex])
122   Вызывает DelayLine->RemoveSamples(NumToProcess)
123   Вызывает DelayLine->AddSamples(&OutDelayData[BufferIndex], NumToProcess)
125   Обновляет LeftOver операцией -= с NumToProcess
126   Обновляет BufferIndex операцией += с NumToProcess
```

<a id="sym-1551369"></a>

## Audio::FLongDelayAPF::ProcessAudioBlock

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 130 · function

```
void Audio::FLongDelayAPF::ProcessAudioBlock(const float * InSamples,const float * InDelaySamples,const int32 InNum,float * OutSamples,float * OutDelaySamples)
```

Передаёт управление ArrayAPFLongDelayProcess с аргументами InSamples, InDelaySamples, InNum, OutSamples, OutDelaySamples, G. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает ArrayAPFLongDelayProcess(InSamples, InDelaySamples, InNum, OutSamples, OutDelaySamples, G)
```

<a id="sym-1551370"></a>

## Audio::FLongDelayAPF::Reset

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 135 · function

```
void Audio::FLongDelayAPF::Reset()
```

AST · строки 135–139

```
137 Вызывает DelayLine->ClearSamples()
138 Вызывает DelayLine->AddZeros(NumDelaySamples)
```

<a id="sym-1551371"></a>

## Audio::FLongDelayAPF::GetNumInternalBufferSamples

Source/Runtime/SignalProcessing/Private/LongDelayAPF.cpp, строка 141 · function

```
int32 Audio::FLongDelayAPF::GetNumInternalBufferSamples() const
```

AST · строки 141–144

```
143 Возвращает NumInternalBufferSamples
```

<a id="sym-1551372"></a>

## Audio::GetEqualLoudnessAWeightForFrequency

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 20 · function

```
float Audio::GetEqualLoudnessAWeightForFrequency(const float Freq)
```

AST · строки 20–25

```
22 Объявляет — const float FreqSqrd = Freq * Freq;
24 Возвращает 1.258925411794167f * ((148840000.f * FreqSqrd * FreqSqrd) / ((FreqSqrd + 424.36f) * (FreqSqrd + 148840000.f) * FMath::Sqrt((FreqSqrd + 11599.29f) * (FreqSqrd + 544496.41f))))
```

<a id="sym-1551373"></a>

## Audio::GetEqualLoudnessBWeightForFrequency

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 27 · function

```
float Audio::GetEqualLoudnessBWeightForFrequency(const float Freq)
```

AST · строки 27–32

```
29 Объявляет — const float FreqSqrd = Freq * Freq;
31 Возвращает 1.019764760044717f * ((148840000.f * Freq * FreqSqrd) / ((FreqSqrd + 424.36f) * (FreqSqrd + 148840000.f) * FMath::Sqrt(FreqSqrd + 25122.25f)))
```

<a id="sym-1551374"></a>

## Audio::GetEqualLoudnessCWeightForFrequency

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 34 · function

```
float Audio::GetEqualLoudnessCWeightForFrequency(const float Freq)
```

AST · строки 34–39

```
36 Объявляет — const float FreqSqrd = Freq * Freq;
38 Возвращает 1.006931668851804f * ((148840000.f * FreqSqrd) / ((FreqSqrd + 424.36f) * (FreqSqrd + 148840000.f)))
```

<a id="sym-1551375"></a>

## Audio::GetEqualLoudnessDWeightForFrequency

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 41 · function

```
float Audio::GetEqualLoudnessDWeightForFrequency(const float Freq)
```

AST · строки 41–48

```
43 Объявляет — const float FreqSqrd = Freq * Freq;
44 Объявляет — const float H1 = (1037918.48f - FreqSqrd);
45 Объявляет — const float H2 = (9837328.f - FreqSqrd);
46 Объявляет — const float H = (H1 + 1080768.16f * FreqSqrd) / (H2 + 11723776.f * FreqSqrd);
47 Возвращает (Freq / 6.8966888496476e-5f) * FMath::Sqrt(H / ((FreqSqrd + 79919.29f) * (FreqSqrd + 1345600.f)))
```

<a id="sym-1551376"></a>

## Audio::CalculatePolynomial

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 50 · function

```
float Audio::CalculatePolynomial(const double Freq,const double x0,const double x1,const double x2)
```

AST · строки 50–54

```
52 Объявляет — const double CosFreq = FMath::Cos(Freq);
53 Возвращает x1 * x1 + (x0 - x2) * (x0 - x2) + 2.0 * x1 * (x0 + x2) * CosFreq + 4.0 * x0 * x2 * CosFreq * CosFreq
```

<a id="sym-1551377"></a>

## Audio::GetEqualLoudnessKWeightForFrequency

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 56 · function

```
float Audio::GetEqualLoudnessKWeightForFrequency(const float Freq)
```

AST · строки 56–109

```
58 Объявляет — constexpr float OriginalSampleRateOfKFilter = 48000.f;
59 Объявляет — constexpr float Nyquist = OriginalSampleRateOfKFilter / 2.f;
61 Если (Freq > Nyquist)
68   Возвращает 0.f
70 Если (Freq < 0.f)
72   Возвращает 0.f
75 Объявляет — const float NormalizedFrequency = Freq / OriginalSampleRateOfKFilter * 2.f * PI;
77 Объявляет — float PreFilterPower = 0.f;
79 Объявляет — constexpr float a0 = 1.53512485958697f;
80 Объявляет — constexpr float a1 = -2.69169618940638f;
81 Объявляет — constexpr float a2 = 1.19839281085285f;
82 Объявляет — constexpr float b0 = 1.f;
83 Объявляет — constexpr float b1 = -1.69065929318241f;
84 Объявляет — constexpr float b2 = 0.73248077421585f;
86 Объявляет — const float Numerator = CalculatePolynomial(NormalizedFrequency, a0, a1, a2);
87 Объявляет — const float Denominator = CalculatePolynomial(NormalizedFrequency, b0, b1, b2);
89 Записывает в PreFilterPower значение Denominator != 0.f ? Numerator / Denominator : 0.f
92 Объявляет — float RLBFilterPower = 0.f;
94 Объявляет — constexpr float a0 = 1.f;
95 Объявляет — constexpr float a1 = -2.f;
96 Объявляет — constexpr float a2 = 1.f;
97 Объявляет — constexpr float b0 = 1.f;
98 Объявляет — constexpr float b1 = -1.99004745483398f;
99 Объявляет — constexpr float b2 = 0.99007225036621f;
101 Объявляет — const float Numerator = CalculatePolynomial(NormalizedFrequency, a0, a1, a2);
102 Объявляет — const float Denominator = CalculatePolynomial(NormalizedFrequency, b0, b1, b2);
104 Записывает в RLBFilterPower значение Denominator != 0.f ? Numerator / Denominator : 0.f
108 Возвращает FMath::Sqrt(FMath::Abs(PreFilterPower * RLBFilterPower))
```

<a id="sym-1551378"></a>

## Audio::GetEqualLoudnessNoneWeightForFrequency

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 111 · function

```
float Audio::GetEqualLoudnessNoneWeightForFrequency(const float Freq)
```

AST · строки 111–114

```
113 Возвращает 1.0f
```

<a id="sym-1551379"></a>

## Audio::FLoudnessAnalyzer::FLoudnessAnalyzer

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 121 · function

```
Audio::FLoudnessAnalyzer::FLoudnessAnalyzer(float InSampleRate,const FLoudnessAnalyzerSettings & InSettings)
```

AST с фрагментами · строки 121–184

```
122 Инициализирует — : Settings(InSettings)
124 Вызывает checkf(FMath::IsPowerOfTwo(Settings.FFTSize), TEXT("FFT size must be a power of two"))
125 Вызывает checkf(Settings.FFTSize >= 8, TEXT("FFT size must be atleast 8"))
126 Вызывает check(InSampleRate > 0)
130 Объявляет — FFFTSettings FFTSettings;
131 Записывает в FFTSettings.Log2Size значение CeilLog2(Settings.FFTSize)
132 Записывает в FFTSettings.bArrays128BitAligned значение true
133 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
135 Записывает в ActualFFTSize значение 1 << FFTSettings.Log2Size
137 Вызывает checkf(FFFTFactory::AreFFTSettingsSupported(FFTSettings), TEXT("No fft algorithm supports fft settings."))
138 Записывает в FFT значение FFFTFactory::NewFFTAlgorithm(FFTSettings)
139 Если (FFT.IsValid())
141   Вызывает checkf(Settings.WindowSize <= ActualFFTSize, TEXT("WindowSize %d must be less than or equal to FFTSize %d"), Settings.WindowSize, ActualFFTSize)
143   Если (Settings.WindowSize <= 0)
145     Записывает в Settings.WindowSize значение ActualFFTSize
149   Вызывает Window.AddUninitialized(Settings.WindowSize)
150   Вызывает GenerateWindow(Window.GetData(), Settings.WindowType, Window.Num(), 1 /* NumChannels */, false /* bIsPeriodic */)
153   Вызывает WindowedSamples.AddZeroed(FFT->NumInputFloats())
154   Вызывает ComplexSpectrum.AddUninitialized(FFT->NumOutputFloats())
155   Вызывает RealSpectrum.AddUninitialized(ComplexSpectrum.Num() / 2)
157   Записывает в FFTFreqSize значение RealSpectrum.Num()
160   Объявляет — const float FreqPerBin = InSampleRate / FFT->NumOutputFloats();
161   Записывает в MinFreqIndex значение static_cast<int32>(FMath::RoundHalfFromZero(Settings.MinAnalysisFrequency / FreqPerBin))
162   Записывает в MinFreqIndex значение FMath::Max(0, MinFreqIndex)
163   Записывает в MaxFreqIndex значение static_cast<int32>(FMath::RoundHalfFromZero(Settings.MaxAnalysisFrequency / FreqPerBin)) + 1
164   Записывает в MaxFreqIndex значение FMath::Min(MaxFreqIndex, FFTFreqSize)
166   Вызывает CurveWeights.Reset(FFTFreqSize)
167   Вызывает CurveWeights.AddUninitialized(FFTFreqSize)
169   Объявляет — float* CurveWeightsPtr = CurveWeights.GetData();
171   Объявляет — const float FFTSize = static_cast<float>(ActualFFTSize);
173   Цикл — for (int32 i = 0; i < FFTFreqSize; i++)
175     Объявляет — const float Freq = static_cast<float>(i) * InSampleRate / FFTSize;
176     Объявляет — const float Weighting = GetEqualLoudnessWeightForFrequency(Freq);
179     Записывает в CurveWeightsPtr[i] значение Weighting * Weighting
182   Записывает в EnergyScale значение CalculateEnergyScaling()
```

<a id="sym-1551380"></a>

## Audio::FLoudnessAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 186 · function

```
const FLoudnessAnalyzerSettings & Audio::FLoudnessAnalyzer::GetSettings() const
```

Границы Ctags · строки 186–189

```
188 Возвращает Settings
```

<a id="sym-1551381"></a>

## Audio::FLoudnessAnalyzer::CalculatePerceptualEnergy

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 191 · function

```
float Audio::FLoudnessAnalyzer::CalculatePerceptualEnergy(TArrayView<const float> InView)
```

AST · строки 191–218

```
193 Вызывает check(InView.Num() == Window.Num())
195 Объявляет — float Total = 0.f;
197 Если (FFT.IsValid())
200   Вызывает ArrayMultiply(InView, Window, TArrayView<float>(WindowedSamples.GetData(), Window.Num()))
202   Вызывает FFT->ForwardRealToComplex(WindowedSamples.GetData(), ComplexSpectrum.GetData())
204   Вызывает ArrayComplexToPower(ComplexSpectrum, RealSpectrum)
206   Объявляет — const float* PowerSpectrumPtr = RealSpectrum.GetData();
207   Объявляет — const float* CurveWeightsPtr = CurveWeights.GetData();
208   Цикл — for (int32 i = MinFreqIndex; i < MaxFreqIndex; i++)
210     Обновляет Total операцией += с PowerSpectrumPtr[i] * CurveWeightsPtr[i]
214   Обновляет Total операцией *= с EnergyScale
217 Возвращает Total
```

<a id="sym-1551382"></a>

## Audio::FLoudnessAnalyzer::CalculateLoudness

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 220 · function

```
float Audio::FLoudnessAnalyzer::CalculateLoudness(TArrayView<const float> InView)
```

AST · строки 220–224

```
222 Объявляет — float Energy = CalculatePerceptualEnergy(InView);
223 Возвращает ConvertPerceptualEnergyToLoudness(Energy)
```

<a id="sym-1551383"></a>

## Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 226 · function

```
float Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(float InPerceptualEnergy)
```

AST · строки 226–229

```
228 Возвращает 10.0f * FMath::Loge(InPerceptualEnergy) * LoudnessAnalyzerPrivate::Log10Scale
```

<a id="sym-1551384"></a>

## Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 231 · function

```
float Audio::FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(float InPerceptualEnergy)
```

AST · строки 231–234

```
233 Возвращает (10.0f * FMath::Loge(InPerceptualEnergy) * LoudnessAnalyzerPrivate::Log10Scale) - 0.691f
```

<a id="sym-1551385"></a>

## Audio::FLoudnessAnalyzer::GetEqualLoudnessWeightForFrequency

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 236 · function

```
float Audio::FLoudnessAnalyzer::GetEqualLoudnessWeightForFrequency(float InHz) const
```

AST · строки 236–264

```
238 Выбор ветви — switch (Settings.LoudnessCurveType)
240   Ветка ELoudnessCurveType::A
241     Возвращает GetEqualLoudnessAWeightForFrequency(InHz)
243   Ветка ELoudnessCurveType::B
244     Возвращает GetEqualLoudnessBWeightForFrequency(InHz)
246   Ветка ELoudnessCurveType::C
247     Возвращает GetEqualLoudnessCWeightForFrequency(InHz)
249   Ветка ELoudnessCurveType::D
250     Возвращает GetEqualLoudnessDWeightForFrequency(InHz)
252   Ветка ELoudnessCurveType::K
253     Возвращает GetEqualLoudnessKWeightForFrequency(InHz)
255   Ветка ELoudnessCurveType::None
256     Возвращает GetEqualLoudnessNoneWeightForFrequency(InHz)
258   Ветка default
260     Вызывает checkNoEntry()
262     Возвращает GetEqualLoudnessNoneWeightForFrequency(InHz)
```

<a id="sym-1551386"></a>

## Audio::FLoudnessAnalyzer::CalculateEnergyScaling

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 266 · function

```
float Audio::FLoudnessAnalyzer::CalculateEnergyScaling() const
```

AST · строки 266–282

```
268 Выбор ветви — switch (Settings.ScalingMethod)
270   Ветка ELoudnessAnalyzerScalingMethod::BackCompatible
271     Возвращает CalculateEnergyScalingBackCompatible()
273   Ветка ELoudnessAnalyzerScalingMethod::Corrected
274     Возвращает CalculateEnergyScalingCorrected()
276   Ветка default
278     Вызывает checkNoEntry()
280     Возвращает CalculateEnergyScalingCorrected()
281 Операция — ;
```

<a id="sym-1551387"></a>

## Audio::FLoudnessAnalyzer::CalculateEnergyScalingBackCompatible

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 284 · function

```
float Audio::FLoudnessAnalyzer::CalculateEnergyScalingBackCompatible() const
```

AST · строки 284–300

```
286 Вызывает check(FFT.IsValid())
288 Объявляет — const float FFTScaling = GetPowerSpectrumScaling(FFT->Size(), FFT->ForwardScaling(), EFFTScaling::None);
289 Объявляет — const float SizeScaling = 1.f / static_cast<float>(Settings.FFTSize);
290 Объявляет — const float CurveAt1Khz = GetEqualLoudnessWeightForFrequency(1000.f);
291 Объявляет — float CurveScaling = 1.f;
293 Если (CurveAt1Khz > 0.f)
295   Записывает в CurveScaling значение 1.f / CurveAt1Khz
296   Записывает в CurveScaling значение CurveScaling * CurveScaling
299 Возвращает FFTScaling * SizeScaling * CurveScaling
```

<a id="sym-1551388"></a>

## Audio::FLoudnessAnalyzer::CalculateEnergyScalingCorrected

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 302 · function

```
float Audio::FLoudnessAnalyzer::CalculateEnergyScalingCorrected() const
```

AST · строки 302–315

```
304 Вызывает check(FFT.IsValid())
306 Объявляет — constexpr float HalfSpectrumScaling = 2.f;
311 Объявляет — const float FFTScaling = GetPowerSpectrumScaling(FFT->Size(), FFT->ForwardScaling(), EFFTScaling::None);
312 Объявляет — const float WindowScaling = CalculateWindowEnergyScaling();
314 Возвращает HalfSpectrumScaling * FFTScaling * WindowScaling
```

<a id="sym-1551389"></a>

## Audio::FLoudnessAnalyzer::CalculateWindowEnergyScaling

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 317 · function

```
float Audio::FLoudnessAnalyzer::CalculateWindowEnergyScaling() const
```

AST · строки 317–337

```
319 Вызывает check(Window.Num() > 0)
322 Объявляет — float WindowEnergy = 0.f;
323 Перебор — for (float Val : Window)
325   Обновляет WindowEnergy операцией += с (Val * Val)
329 Если (WindowEnergy == 0.f)
331   Возвращает 1.f
333 Иначе
335   Возвращает 1.f / WindowEnergy
```

<a id="sym-1551390"></a>

## Audio::FMultichannelLoudnessAnalyzer::FMultichannelLoudnessAnalyzer

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 343 · function

```
Audio::FMultichannelLoudnessAnalyzer::FMultichannelLoudnessAnalyzer(float InSampleRate,const FLoudnessAnalyzerSettings & InSettings)
```

AST · строки 343–347

```
344 Инициализирует — : Analyzer(InSampleRate, InSettings)
346 Вызывает MonoBuffer.AddUninitialized(Analyzer.GetSettings().WindowSize)
```

<a id="sym-1551391"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 349 · function

```
float Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy(TArrayView<const float> InView,const int32 InNumChannels,TArray<float> & OutChannelEnergies)
```

AST · строки 349–356

```
351 Вызывает check(InView.Num() == (InNumChannels * Analyzer.GetSettings().WindowSize))
353 Вызывает OutChannelEnergies.Reset(InNumChannels)
354 Вызывает OutChannelEnergies.AddUninitialized(InNumChannels)
355 Возвращает CalculatePerceptualEnergy(InView, InNumChannels, TArrayView<float>(OutChannelEnergies))
```

<a id="sym-1551392"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 358 · function

```
float Audio::FMultichannelLoudnessAnalyzer::CalculatePerceptualEnergy(TArrayView<const float> InView,const int32 InNumChannels,TArrayView<float> OutChannelEnergies)
```

AST · строки 358–382

```
360 Вызывает check(InView.Num() == (InNumChannels * Analyzer.GetSettings().WindowSize))
361 Вызывает check(OutChannelEnergies.Num() == InNumChannels)
362 Если (ChannelWeights.Num() != InNumChannels)
364   Вызывает InitializeChannelWeights(InNumChannels)
368 Объявляет — TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator> DeinterleaveView(InView, MonoBuffer, InNumChannels);
369 Перебор — for (TAutoDeinterleaveView<float>::TChannel<FAudioBufferAlignedAllocator> Channel : DeinterleaveView)
371   Записывает в OutChannelEnergies[Channel.ChannelIndex] значение Analyzer.CalculatePerceptualEnergy(Channel.Values)
375 Объявляет — float Energy = 0.0f;
376 Цикл — for (int32 ChannelNum = 0; ChannelNum < InNumChannels; ChannelNum++)
378   Обновляет Energy операцией += с ChannelWeights[ChannelNum] * OutChannelEnergies[ChannelNum]
381 Возвращает Energy
```

<a id="sym-1551393"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 384 · function

```
float Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness(TArrayView<const float> InView,const int32 InNumChannels,TArray<float> & OutChannelLoudness)
```

AST · строки 384–389

```
386 Вызывает OutChannelLoudness.Reset()
387 Вызывает OutChannelLoudness.AddUninitialized(InNumChannels)
388 Возвращает CalculateLoudness(InView, InNumChannels, TArrayView<float>(OutChannelLoudness))
```

<a id="sym-1551394"></a>

## Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 391 · function

```
float Audio::FMultichannelLoudnessAnalyzer::CalculateLoudness(TArrayView<const float> InView,const int32 InNumChannels,TArrayView<float> OutChannelLoudness)
```

AST · строки 391–400

```
394 Объявляет — float Energy = CalculatePerceptualEnergy(InView, InNumChannels, OutChannelLoudness);
395 Перебор — for (float& Value : OutChannelLoudness)
397   Записывает в Value значение FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(Value)
399 Возвращает FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(Energy)
```

<a id="sym-1551395"></a>

## Audio::FMultichannelLoudnessAnalyzer::InitializeChannelWeights

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 402 · function

```
void Audio::FMultichannelLoudnessAnalyzer::InitializeChannelWeights(int32 InNumChannels)
```

AST · строки 402–418

```
404 Вызывает ChannelWeights.SetNum(InNumChannels)
405 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < InNumChannels; ChannelIdx++)
407   Объявляет — EAudioMixerChannel::Type ChannelType = EAudioMixerChannel::DefaultChannel;
409   Если (ensure(ChannelUtils::GetChannelTypeAtIndex(ChannelIdx, ChannelType)))
411     Записывает в ChannelWeights[ChannelIdx] значение ChannelUtils::GetChannelWeight(ChannelType)
413   Иначе
415     Записывает в ChannelWeights[ChannelIdx] значение 1.f
```

<a id="sym-1551396"></a>

## Audio::FMultichannelLoudnessAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Private/LoudnessAnalyzer.cpp, строка 420 · function

```
const FLoudnessAnalyzerSettings & Audio::FMultichannelLoudnessAnalyzer::GetSettings() const
```

Возвращает результат Analyzer.GetSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 420–423

```
422 Возвращает Analyzer.GetSettings()
```

<a id="sym-1551397"></a>

## __anon63aeffc30111::FillArrayWithTriangle

Source/Runtime/SignalProcessing/Private/MelScale.cpp, строка 10 · function

```
void __anon63aeffc30111::FillArrayWithTriangle(const float InLowerIndex,const float InCenterIndex,const float InUpperIndex,int32 & OutOffsetIndex,TArray<float> & OutArray)
```

AST · строки 10–48

```
12 Объявляет — const int32 MinIndex = FMath::Max(0, FMath::CeilToInt(InLowerIndex));
13 Объявляет — const int32 MaxIndex = FMath::FloorToInt(InUpperIndex);
14 Объявляет — const int32 Num = FMath::Max(0, MaxIndex - MinIndex + 1);
17 Записывает в OutOffsetIndex значение MinIndex
18 Вызывает OutArray.Reset(Num)
19 Если (Num < 1)
21   Завершает вызов без значения
24 Вызывает OutArray.AddUninitialized(Num)
25 Вызывает FMemory::Memset(OutArray.GetData(), 0, sizeof(float) * Num)
28 Объявляет — const float LowerScale = 1.f / FMath::Max(SMALL_NUMBER, InCenterIndex - InLowerIndex);
29 Объявляет — const float UpperScale = 1.f / FMath::Max(SMALL_NUMBER, InUpperIndex - InCenterIndex);
32 Объявляет — float* OutArrayData = OutArray.GetData();
33 Цикл — for (int32 OffsetIndex = 0; OffsetIndex < Num; OffsetIndex++)
35   Объявляет — const float ActualIndex = static_cast<float>(MinIndex + OffsetIndex);
36   Объявляет — float Value = 0.0f;
37   Если (ActualIndex < InCenterIndex)
39     Записывает в Value значение (ActualIndex - InLowerIndex) * LowerScale
41   Иначе
43     Записывает в Value значение (InUpperIndex - ActualIndex) * UpperScale
46   Записывает в OutArrayData[OffsetIndex] значение Value < 0.0f ? 0.0f : Value
```

<a id="sym-1551398"></a>

## Audio::MelToHz

Source/Runtime/SignalProcessing/Private/MelScale.cpp, строка 53 · function

```
float Audio::MelToHz(float InMel)
```

AST · строки 53–55

```
54 Возвращает 700.f * (FMath::Exp(InMel / 1127.f) - 1.f)
```

<a id="sym-1551399"></a>

## Audio::HzToMel

Source/Runtime/SignalProcessing/Private/MelScale.cpp, строка 57 · function

```
float Audio::HzToMel(float InHz)
```

AST · строки 57–59

```
58 Возвращает 1127.f * FMath::Loge(InHz / 700.f + 1.f)
```

<a id="sym-1551400"></a>

## Audio::NewMelSpectrumKernelTransform

Source/Runtime/SignalProcessing/Private/MelScale.cpp, строка 61 · function

```
TUniquePtr<FContiguousSparse2DKernelTransform> Audio::NewMelSpectrumKernelTransform(const FMelSpectrumKernelSettings & InSettings,const int32 InFFTSize,const float InSampleRate)
```

AST · строки 61–154

```
64 Объявляет — float MinMel = HzToMel(InSettings.KernelMinCenterFreq);
65 Объявляет — float MaxMel = HzToMel(InSettings.KernelMaxCenterFreq);
66 Объявляет — float DeltaMel = (MaxMel - MinMel) / FMath::Max(1, (InSettings.NumBands - 1));
69 Объявляет — const int32 NumUsefulFrequencyBins = InFFTSize / 2 + 1;
70 Объявляет — float BinsPerHz = (float)InFFTSize / (float)InSampleRate;
71 Объявляет — float HzPerBin = (float)InSampleRate / (float)InFFTSize;
74 Объявляет — float PreviousMelCenter = MinMel - DeltaMel;
75 Объявляет — float CurrentMelCenter = MinMel;
76 Объявляет — float NextMelCenter = MinMel + DeltaMel;
79 Объявляет — TUniquePtr<FContiguousSparse2DKernelTransform> KernelTransform = MakeUnique<FContiguousSparse2DKernelTransform>(NumUsefulFrequencyBins, InSettings.NumBands);
82 Цикл — for (int32 MelBandIndex = 0; MelBandIndex < InSettings.NumBands; MelBandIndex++)
85   Объявляет — float LowerBandFreq = MelToHz(PreviousMelCenter);
86   Объявляет — float UpperBandFreq = MelToHz(NextMelCenter);
87   Объявляет — float CenterBandFreq = MelToHz(CurrentMelCenter);
90   Если (InSettings.BandWidthStretch != 1.0f)
92     Записывает в LowerBandFreq значение CenterBandFreq + InSettings.BandWidthStretch * (LowerBandFreq - CenterBandFreq)
93     Записывает в UpperBandFreq значение CenterBandFreq + InSettings.BandWidthStretch * (UpperBandFreq - CenterBandFreq)
97   Объявляет — float LowerFFTBin = LowerBandFreq * BinsPerHz;
98   Объявляет — float UpperFFTBin = UpperBandFreq * BinsPerHz;
99   Объявляет — float CenterFFTBin = CenterBandFreq * BinsPerHz;
102   Объявляет — TArray<float> RowOffsetValues;
103   Объявляет — int32 RowOffsetIndex = 0;
104   Вызывает FillArrayWithTriangle(LowerFFTBin, CenterFFTBin, UpperFFTBin, RowOffsetIndex, RowOffsetValues)
108   Объявляет — float NormDenom = 1.f;
109   Выбор ветви — switch (InSettings.Normalization)
111     Ветка EMelNormalization::EqualAmplitude
114       Записывает в NormDenom значение 1.f
115       Выходит из ближайшего цикла или switch — break;
117     Ветка EMelNormalization::EqualEuclideanNorm
118       Записывает в NormDenom значение FMath::Sqrt(0.5f * (UpperFFTBin - LowerFFTBin))
119       Выходит из ближайшего цикла или switch — break;
121     Ветка EMelNormalization::EqualEnergy
122     Ветка default
124       Записывает в NormDenom значение 0.5f * (UpperFFTBin - LowerFFTBin)
125       Выходит из ближайшего цикла или switch — break;
128   Если ((NormDenom > 0.f) && (NormDenom != 1.f))
130     Вызывает ArrayMultiplyByConstantInPlace(RowOffsetValues, 1.f / NormDenom)
134   Объявляет — int32 MaxNumRowOFfsetValues = FMath::Max(0, NumUsefulFrequencyBins - RowOffsetIndex);
135   Если (RowOffsetValues.Num() > MaxNumRowOFfsetValues)
137     Вызывает RowOffsetValues.SetNum(MaxNumRowOFfsetValues)
139   Если (RowOffsetIndex > NumUsefulFrequencyBins)
141     Записывает в RowOffsetIndex значение 0
145   Вызывает KernelTransform->SetRow(MelBandIndex, RowOffsetIndex, TArrayView<const float>(RowOffsetValues))
148   Записывает в PreviousMelCenter значение CurrentMelCenter
149   Записывает в CurrentMelCenter значение NextMelCenter
150   Обновляет NextMelCenter операцией += с DeltaMel
153 Возвращает KernelTransform
```

<a id="sym-1551401"></a>

## Audio::ScaleDegreeSet::ScaleDegreeSet

Source/Runtime/SignalProcessing/Private/MidiNoteQuantizer.cpp, строка 24 · function

```
Audio::ScaleDegreeSet::ScaleDegreeSet(const TArray<float> & InScaleDegrees,const TArray<float> & InChordTones)
```

AST · строки 24–28

```
25 Инициализирует — : ScaleDegrees(InScaleDegrees) , ChordTones(InChordTones)
27 Пустое тело функции.
```

<a id="sym-1551402"></a>

## Audio::ScaleDegreeSet::GetScaleDegreeSet

Source/Runtime/SignalProcessing/Private/MidiNoteQuantizer.cpp, строка 30 · function

```
TArrayView<float> Audio::ScaleDegreeSet::GetScaleDegreeSet(bool bChordTonesOnlyIfApplicable)
```

AST · строки 30–38

```
32 Если (bChordTonesOnlyIfApplicable && ChordTones.Num())
34   Возвращает ChordTones
37 Возвращает ScaleDegrees
```

<a id="sym-1551403"></a>

## Audio::FMidiNoteQuantizer::QuantizeMidiNote

Source/Runtime/SignalProcessing/Private/MidiNoteQuantizer.cpp, строка 40 · function

```
float Audio::FMidiNoteQuantizer::QuantizeMidiNote(const float InNote,const float InRoot,EMusicalScale::Scale InScale,bool bChordTonesOnlyIfApplicable)
```

AST · строки 40–43

```
42 Возвращает QuantizeMidiNote(InNote, InRoot, ScaleDegreeSetMap[InScale].GetScaleDegreeSet(bChordTonesOnlyIfApplicable))
```

<a id="sym-1551404"></a>

## Audio::FMidiNoteQuantizer::QuantizeMidiNote

Source/Runtime/SignalProcessing/Private/MidiNoteQuantizer.cpp, строка 45 · function

```
float Audio::FMidiNoteQuantizer::QuantizeMidiNote(const float InNote,const float InRoot,const TArrayView<float> InScaleDegrees,const float InSemitoneScaleRange)
```

AST · строки 45–57

```
48 Объявляет — const float NoteRootDelta = (InNote - InRoot);
49 Объявляет — const float ClampedSemitoneScaleRange = FMath::Max(InSemitoneScaleRange, 1.0f);
50 Объявляет — const float InNoteOctave = FMath::FloorToFloat(NoteRootDelta / ClampedSemitoneScaleRange);
51 Объявляет — const float ValueToQuant = NoteRootDelta - (InSemitoneScaleRange * InNoteOctave);
53 Объявляет — const float QuantizedValue = QuantizeValueToScaleDegree(ValueToQuant, InScaleDegrees);
56 Возвращает (InSemitoneScaleRange * InNoteOctave + QuantizedValue) + InRoot
```

<a id="sym-1551405"></a>

## Audio::FMidiNoteQuantizer::QuantizeValueToScaleDegree

Source/Runtime/SignalProcessing/Private/MidiNoteQuantizer.cpp, строка 59 · function

```
float Audio::FMidiNoteQuantizer::QuantizeValueToScaleDegree(const float InValue,const TArrayView<float> InScaleDegrees,const float InSemitoneScaleRange)
```

AST · строки 59–83

```
62 Если (!InScaleDegrees.Num())
64   Возвращает InValue
68 Объявляет — float QuantizedValue = InSemitoneScaleRange;
69 Объявляет — float CurrMinDelta = FMath::Abs(InValue - InSemitoneScaleRange);
72 Цикл — for (int32 i = 0; i < InScaleDegrees.Num(); ++i)
74   Объявляет — float NewDelta = FMath::Abs(InValue - InScaleDegrees[i]);
75   Если (NewDelta < CurrMinDelta)
77     Записывает в CurrMinDelta значение NewDelta
78     Записывает в QuantizedValue значение InScaleDegrees[i]
82 Возвращает QuantizedValue
```

<a id="sym-1551406"></a>

## Audio::FModulationMatrix::FModulationMatrix

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 7 · function

```
Audio::FModulationMatrix::FModulationMatrix()
```

AST · строки 7–10

```
8 Инициализирует — : NumVoices(0)
9 Пустое тело функции.
```

<a id="sym-1551407"></a>

## Audio::FModulationMatrix::~FModulationMatrix

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 12 · function

```
Audio::FModulationMatrix::~FModulationMatrix()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1551408"></a>

## Audio::FModulationMatrix::Init

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 16 · function

```
void Audio::FModulationMatrix::Init(const int32 InNumVoices)
```

AST · строки 16–25

```
18 Записывает в NumVoices значение InNumVoices
19 Цикл — for (int32 i = 0; i < NumVoices; ++i)
21   Вызывает Patches.Add(TArray<FPatch*>())
22   Вызывает Sources.Add(TArray<float>())
23   Вызывает Destinations.Add(TArray<FDestData>())
```

<a id="sym-1551409"></a>

## Audio::FModulationMatrix::GetNumPatches

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 27 · function

```
int32 Audio::FModulationMatrix::GetNumPatches(const int32 VoiceId) const
```

AST · строки 27–31

```
29 Вызывает check(VoiceId < NumVoices)
30 Возвращает Patches[VoiceId].Num()
```

<a id="sym-1551410"></a>

## Audio::FModulationMatrix::CreatePatchSource

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 33 · function

```
FPatchSource Audio::FModulationMatrix::CreatePatchSource(const int32 VoiceId)
```

AST · строки 33–39

```
35 Вызывает check(VoiceId < NumVoices)
36 Объявляет — FPatchSource NewSource = Sources[VoiceId].Num();
37 Вызывает Sources[VoiceId].Add(0.0f)
38 Возвращает NewSource
```

<a id="sym-1551411"></a>

## Audio::FModulationMatrix::CreatePatchDestination

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 41 · function

```
FPatchDestination Audio::FModulationMatrix::CreatePatchDestination(const int32 VoiceId,const int32 Stage,const float DefaultDepth)
```

AST · строки 41–49

```
43 Вызывает check(VoiceId < NumVoices)
44 Объявляет — FPatchDestination NewDestination = Destinations[VoiceId].Num();
45 Записывает в NewDestination.Depth значение DefaultDepth
46 Записывает в NewDestination.Stage значение Stage
47 Вызывает Destinations[VoiceId].Add(FDestData())
48 Возвращает NewDestination
```

<a id="sym-1551412"></a>

## Audio::FModulationMatrix::ValidatePatch

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 51 · function

```
bool Audio::FModulationMatrix::ValidatePatch(const int32 VoiceId,FPatch * InPatch)
```

AST · строки 51–69

```
54 Объявляет — const FPatchSource& PatchSource = InPatch->Source;
55 Если (PatchSource.Id >= (uint32)Sources[VoiceId].Num())
57   Возвращает false
60 Цикл — for (int32 i = 0; i < InPatch->Destinations.Num(); ++i)
62   Объявляет — const FPatchDestination& PatchDest = InPatch->Destinations[i];
63   Если (PatchDest.Id >= (uint32)Destinations[VoiceId].Num())
65     Возвращает false
68 Возвращает true
```

<a id="sym-1551413"></a>

## Audio::FModulationMatrix::AddPatch

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 71 · function

```
bool Audio::FModulationMatrix::AddPatch(const int32 VoiceId,FPatch * InPatch)
```

AST · строки 71–81

```
73 Вызывает check(VoiceId < NumVoices)
74 Если (!ValidatePatch(VoiceId, InPatch))
76   Возвращает false
79 Вызывает Patches[VoiceId].Add(InPatch)
80 Возвращает true
```

<a id="sym-1551414"></a>

## Audio::FModulationMatrix::RemovePatch

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 83 · function

```
bool Audio::FModulationMatrix::RemovePatch(const int32 VoiceId,FPatch * InPatch)
```

AST · строки 83–101

```
85 Вызывает check(VoiceId < NumVoices)
86 Если (!ValidatePatch(VoiceId, InPatch))
88   Возвращает false
92 Цикл — for (int32 PatchDest = 0; PatchDest < InPatch->Destinations.Num(); ++PatchDest)
94   Объявляет — const FPatchDestination& Destination = InPatch->Destinations[PatchDest];
95   Записывает в Destinations[VoiceId][Destination.Id].bDirty значение false
96   Записывает в Destinations[VoiceId][Destination.Id].Value значение 0.0f
99 Вызывает Patches[VoiceId].Remove(InPatch)
100 Возвращает true
```

<a id="sym-1551415"></a>

## Audio::FModulationMatrix::ResetPatchSourceState

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 103 · function

```
void Audio::FModulationMatrix::ResetPatchSourceState()
```

AST · строки 103–112

```
105 Перебор — for (TArray<float>& SourceVoiceStates : Sources)
107   Перебор — for (float& Value : SourceVoiceStates)
109     Записывает в Value значение 0.0f
```

<a id="sym-1551416"></a>

## Audio::FModulationMatrix::ClearPatches

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 114 · function

```
void Audio::FModulationMatrix::ClearPatches(const int32 VoiceId)
```

AST · строки 114–126

```
116 Вызывает check(VoiceId < NumVoices)
118 Перебор — for (FDestData& Destination : Destinations[VoiceId])
121   Записывает в Destination.bDirty значение false
122   Записывает в Destination.Value значение 0.0f
125 Вызывает Patches[VoiceId].Reset()
```

<a id="sym-1551417"></a>

## Audio::FModulationMatrix::SetSourceValue

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 128 · function

```
bool Audio::FModulationMatrix::SetSourceValue(const int32 VoiceId,const FPatchSource & Source,const float Value)
```

AST · строки 128–137

```
130 Вызывает check(VoiceId < NumVoices)
131 Если (Source.Id < (uint32)Sources[VoiceId].Num())
133   Записывает в Sources[VoiceId][Source.Id] значение Value
134   Возвращает true
136 Возвращает false
```

<a id="sym-1551418"></a>

## Audio::FModulationMatrix::GetDestinationValue

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 139 · function

```
bool Audio::FModulationMatrix::GetDestinationValue(const int32 VoiceId,const FPatchDestination & Destination,float & OutValue) const
```

AST · строки 139–152

```
141 Вызывает check(VoiceId < NumVoices)
142 Если (Destination.Id < (uint32)Destinations[VoiceId].Num())
144   Объявляет — const FDestData& Data = Destinations[VoiceId][Destination.Id];
145   Если (Data.bDirty)
147     Записывает в OutValue значение Data.Value
148     Возвращает true
151 Возвращает false
```

<a id="sym-1551419"></a>

## Audio::FModulationMatrix::ResetDestinations

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 154 · function

```
void Audio::FModulationMatrix::ResetDestinations(const int32 VoiceId)
```

AST · строки 154–167

```
156 Вызывает check(VoiceId < NumVoices)
157 Цикл — for (int32 i = 0; i < Patches[VoiceId].Num(); ++i)
159   Объявляет — FPatch* Patch = Patches[VoiceId][i];
160   Цикл — for (int32 PatchDest = 0; PatchDest < Patch->Destinations.Num(); ++PatchDest)
162     Объявляет — const FPatchDestination& Destination = Patch->Destinations[PatchDest];
163     Записывает в Destinations[VoiceId][Destination.Id].bDirty значение false
164     Записывает в Destinations[VoiceId][Destination.Id].Value значение 0.0f
```

<a id="sym-1551420"></a>

## Audio::FModulationMatrix::Update

Source/Runtime/SignalProcessing/Private/ModulationMatrix.cpp, строка 169 · function

```
void Audio::FModulationMatrix::Update(const int32 VoiceId,const int32 Stage)
```

AST · строки 169–212

```
173 Вызывает ResetDestinations(VoiceId)
175 Цикл — for (int32 i = 0; i < Patches[VoiceId].Num(); ++i)
177   Объявляет — FPatch * Patch = Patches[VoiceId][i];
180   Если (!Patch->bEnabled)
182     Переходит к следующей итерации — continue;
186   Если (Stage == INDEX_NONE)
188     Переходит к следующей итерации — continue;
196   Объявляет — const float ModValue = Sources[VoiceId][Patch->Source.Id];
198   Цикл — for (int32 DestIndex = 0; DestIndex < Patch->Destinations.Num(); ++DestIndex)
200     Объявляет — const FPatchDestination& Dest = Patch->Destinations[DestIndex];
202     Если (Dest.Stage == Stage)
205       Объявляет — float ModValueScaled = ModValue * Dest.Depth;
207       Обновляет Destinations[VoiceId][Dest.Id].Value операцией += с ModValueScaled
208       Записывает в Destinations[VoiceId][Dest.Id].bDirty значение true
```

<a id="sym-1551421"></a>

## Audio::MultiMonoMixUpOrDown

Source/Runtime/SignalProcessing/Private/MultiMono.cpp, строка 8 · function

```
void Audio::MultiMonoMixUpOrDown(TArrayView<const float> InSrc,const TArrayView<float> InDst,const int32 NumFrames,TArrayView<const float> MixGains,const int32 NumSrcChannels,const int32 NumDstChannels)
```

AST · строки 8–17

```
12 Вызывает MultiMonoMixUpOrDown( MakeMultiMonoPointersFromView(InSrc, NumFrames, NumSrcChannels), MakeMultiMonoPointersFromView(InDst, NumFrames, NumDstChannels), NumFrames, MixGains)
```

<a id="sym-1551422"></a>

## Audio::MultiMonoMixUpOrDown

Source/Runtime/SignalProcessing/Private/MultiMono.cpp, строка 19 · function

```
void Audio::MultiMonoMixUpOrDown(TArrayView<const float * > InSrc,TArrayView<float * > InDst,const int32 NumFrames,TArrayView<const float> MixGains)
```

AST · строки 19–39

```
21 Объявляет — const int32 NumSrcChannels = InSrc.Num();
22 Объявляет — const int32 NumDstChannels = InDst.Num();
23 Вызывает checkSlow(NumFrames > 0)
24 Вызывает checkSlow(MixGains.Num() == NumSrcChannels * NumDstChannels)
26 Цикл — for (int32 DstCh = 0; DstCh < NumDstChannels; ++DstCh)
28   Объявляет — const TArrayView<float> Dst = MakeArrayView(InDst[DstCh], NumFrames);
29   Вызывает FMemory::Memzero(Dst.GetData(), NumFrames * sizeof(float))
30   Цикл — for (int32 SrcCh = 0; SrcCh < NumSrcChannels; ++SrcCh)
32     Если (const float ChannelGain = MixGains[DstCh + (SrcCh * NumDstChannels)]; !FMath::IsNearlyZero(ChannelGain))
34       Объявляет — const TArrayView<const float> Src = MakeArrayView(InSrc[SrcCh], NumFrames);
35       Вызывает ArrayMixIn(Src, Dst, ChannelGain)
```

<a id="sym-1551423"></a>

## Audio::MultichannelBufferPrivate::GetMultichannelBufferNumFrames

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 15 · function

```
int32 Audio::MultichannelBufferPrivate::GetMultichannelBufferNumFrames(const TArray<BufferType> & InBuffer)
```

AST · строки 15–28

```
17 Если (InBuffer.Num() > 0)
19   Объявляет — const int32 NumFrames = InBuffer[0].Num();
22   Вызывает checkf(Algo::AllOf(InBuffer, [&NumFrames](const BufferType& Buffer) { return NumFrames == Buffer.Num(); }), TEXT("Buffers contain inconsistent frame sizes"))
24   Возвращает NumFrames
27 Возвращает 0
```

<a id="sym-1551424"></a>

## Audio::MultichannelBufferPrivate::GetMultichannelBufferNumFrames::__anon2f1bd5bb0102

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 22 · function

```
Audio::MultichannelBufferPrivate::GetMultichannelBufferNumFrames::__anon2f1bd5bb0102(const BufferType& Buffer)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [&NumFrames]
22 Возвращает NumFrames == Buffer.Num()
```

<a id="sym-1551425"></a>

## Audio::SetMultichannelBufferSize

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 31 · function

```
void Audio::SetMultichannelBufferSize(int32 InNumChannels,int32 InNumFrames,FMultichannelBuffer & OutBuffer)
```

AST · строки 31–38

```
33 Вызывает OutBuffer.SetNum(InNumChannels, EAllowShrinking::No)
34 Перебор — for (FAlignedFloatBuffer& Buffer : OutBuffer)
36   Вызывает Buffer.SetNumUninitialized(InNumFrames, EAllowShrinking::No)
```

<a id="sym-1551426"></a>

## Audio::SetMultichannelCircularBufferCapacity

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 40 · function

```
void Audio::SetMultichannelCircularBufferCapacity(int32 InNumChannels,int32 InNumFrames,FMultichannelCircularBuffer & OutBuffer)
```

AST · строки 40–47

```
42 Вызывает OutBuffer.SetNum(InNumChannels, EAllowShrinking::No)
43 Перебор — for (TCircularAudioBuffer<float>& Buffer : OutBuffer)
45   Вызывает Buffer.SetCapacity(InNumFrames)
```

<a id="sym-1551427"></a>

## Audio::GetMultichannelBufferNumFrames

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 49 · function

```
int32 Audio::GetMultichannelBufferNumFrames(const FMultichannelBuffer & InBuffer)
```

Возвращает результат MultichannelBufferPrivate::GetMultichannelBufferNumFrames с аргументами InBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает MultichannelBufferPrivate::GetMultichannelBufferNumFrames(InBuffer)
```

<a id="sym-1551428"></a>

## Audio::GetMultichannelBufferNumFrames

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 54 · function

```
int32 Audio::GetMultichannelBufferNumFrames(const FMultichannelCircularBuffer & InBuffer)
```

Возвращает результат MultichannelBufferPrivate::GetMultichannelBufferNumFrames с аргументами InBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает MultichannelBufferPrivate::GetMultichannelBufferNumFrames(InBuffer)
```

<a id="sym-1551429"></a>

## Audio::GetMultichannelBufferNumFrames

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 59 · function

```
int32 Audio::GetMultichannelBufferNumFrames(const FMultichannelBufferView & InBuffer)
```

Возвращает результат MultichannelBufferPrivate::GetMultichannelBufferNumFrames с аргументами InBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает MultichannelBufferPrivate::GetMultichannelBufferNumFrames(InBuffer)
```

<a id="sym-1551430"></a>

## Audio::MakeMultichannelBufferView

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 64 · function

```
FMultichannelBufferView Audio::MakeMultichannelBufferView(FMultichannelBuffer & InBuffer)
```

AST · строки 64–75

```
66 Объявляет — FMultichannelBufferView View;
68 Вызывает View.Reset(InBuffer.Num())
69 Перебор — for (FAlignedFloatBuffer& ChannelBuffer: InBuffer)
71   Вызывает View.Emplace(ChannelBuffer)
74 Возвращает View
```

<a id="sym-1551431"></a>

## Audio::MakeMultichannelBufferView

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 77 · function

```
FMultichannelBufferView Audio::MakeMultichannelBufferView(FMultichannelBuffer & InBuffer,int32 InStartFrameIndex,int32 InNumFrames)
```

AST · строки 77–89

```
79 Объявляет — FMultichannelBufferView View;
81 Вызывает View.Reset(InBuffer.Num())
82 Перебор — for (FAlignedFloatBuffer& ChannelBuffer: InBuffer)
84   Вызывает check(InBuffer.Num() <= (InStartFrameIndex + InNumFrames))
85   Вызывает View.Emplace(&ChannelBuffer.GetData()[InStartFrameIndex], InNumFrames)
88 Возвращает View
```

<a id="sym-1551432"></a>

## Audio::SliceMultichannelBufferView

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 91 · function

```
FMultichannelBufferView Audio::SliceMultichannelBufferView(const FMultichannelBufferView & View,int32 InStartFrameIndex,int32 InNumFrames)
```

AST · строки 91–99

```
93 Объявляет — FMultichannelBufferView OutView;
94 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < View.Num(); ChannelIndex++)
96   Вызывает OutView.Emplace(View[ChannelIndex].Slice(InStartFrameIndex, InNumFrames))
98 Возвращает OutView
```

<a id="sym-1551433"></a>

## Audio::ShiftMultichannelBufferView

Source/Runtime/SignalProcessing/Private/MultichannelBuffer.cpp, строка 101 · function

```
void Audio::ShiftMultichannelBufferView(int32 InNumFrames,FMultichannelBufferView & View)
```

AST · строки 101–111

```
103 Объявляет — int32 NumRemainingFrames = GetMultichannelBufferNumFrames(View);
104 Объявляет — int32 NumFramesToShift = FMath::Clamp(InNumFrames, 0, NumRemainingFrames);
105 Объявляет — int32 NumFramesToKeep = NumRemainingFrames - NumFramesToShift;
107 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < View.Num(); ChannelIndex++)
109   Записывает в View[ChannelIndex] значение View[ChannelIndex].Slice(NumFramesToShift, NumFramesToKeep)
```

<a id="sym-1551434"></a>

## Audio::FMultichannelLinearResampler::FMultichannelLinearResampler

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 16 · function

```
Audio::FMultichannelLinearResampler::FMultichannelLinearResampler(int32 InNumChannels)
```

AST · строки 16–19

```
17 Инициализирует — : NumChannels(InNumChannels)
18 Пустое тело функции.
```

<a id="sym-1551435"></a>

## Audio::FMultichannelLinearResampler::SetFrameRatio

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 21 · function

```
void Audio::FMultichannelLinearResampler::SetFrameRatio(float InRatio,int32 InDesiredNumFramesToInterpolate)
```

AST · строки 21–55

```
23 Если (ensureMsgf((InRatio >= MinFrameRatio) && (InRatio <= MaxFrameRatio), TEXT("The frame ratio (%f) must be between %f and %f."), InRatio, MinFrameRatio, MaxFrameRatio))
25   Если ((InDesiredNumFramesToInterpolate <= 1) || FMath::IsNearlyEqual(InRatio, CurrentFrameRatio))
28     Записывает в CurrentFrameRatio значение InRatio
29     Записывает в TargetFrameRatio значение InRatio
30     Записывает в FrameRatioFrameDelta значение 0.f
31     Записывает в NumFramesToInterpolate значение 0
33   Иначе
36     Записывает в TargetFrameRatio значение InRatio
37     Записывает в NumFramesToInterpolate значение InDesiredNumFramesToInterpolate
38     Записывает в FrameRatioFrameDelta значение (TargetFrameRatio - CurrentFrameRatio) / (NumFramesToInterpolate)
45     Цикл с условием — while ((NumFramesToInterpolate > 1) && (FMath::Abs(FrameRatioFrameDelta) < MinFrameRatioFrameDelta))
47       Обновляет NumFramesToInterpolate операцией /= с 2
48       Если (NumFramesToInterpolate > 0)
50         Записывает в FrameRatioFrameDelta значение (TargetFrameRatio - CurrentFrameRatio) / (NumFramesToInterpolate)
```

<a id="sym-1551436"></a>

## Audio::FMultichannelLinearResampler::MapOutputFrameToInputFrame

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 57 · function

```
float Audio::FMultichannelLinearResampler::MapOutputFrameToInputFrame(float InOutputFrameIndex) const
```

AST · строки 57–130

```
103 Вызывает checkf(InOutputFrameIndex >= 0.f, TEXT("Frame index mapping function is only value for outputs frames greater than or equal to 0"))
105 Объявляет — float InputFrameIndex = 0.f;
106 Если (NumFramesToInterpolate > 0)
108   Если (InOutputFrameIndex < NumFramesToInterpolate)
111     Объявляет — const float AccumulationOfFrameDeltas = FrameRatioFrameDelta * (InOutputFrameIndex * (InOutputFrameIndex + 1.f) / 2.f);
112     Записывает в InputFrameIndex значение InOutputFrameIndex * CurrentFrameRatio + AccumulationOfFrameDeltas
114   Иначе
117     Объявляет — const float AccumulationOfFrameDeltas = FrameRatioFrameDelta * (NumFramesToInterpolate * (NumFramesToInterpolate + 1.f) / 2.f);
118     Записывает в InputFrameIndex значение NumFramesToInterpolate * CurrentFrameRatio + AccumulationOfFrameDeltas + (InOutputFrameIndex - NumFramesToInterpolate) * TargetFrameRatio
121 Иначе
124   Записывает в InputFrameIndex значение TargetFrameRatio * InOutputFrameIndex
128 Обновляет InputFrameIndex операцией += с CurrentInputFrameIndex
129 Возвращает InputFrameIndex
```

<a id="sym-1551437"></a>

## Audio::FMultichannelLinearResampler::MapInputFrameToOutputFrame

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 132 · function

```
float Audio::FMultichannelLinearResampler::MapInputFrameToOutputFrame(float InInputFrameIndex) const
```

AST · строки 132–164

```
134 Вызывает checkf(InInputFrameIndex >= -1.f, TEXT("Frame index mapping function is only value for inputs frames greater than or equal to -1"))
138 Объявляет — float OutputFrameIndex = 0.f;
139 Если (NumFramesToInterpolate > 0)
141   Объявляет — const float AccumulationOfFrameDeltas = (NumFramesToInterpolate * (NumFramesToInterpolate + 1.f) / 2.f) * FrameRatioFrameDelta;
142   Объявляет — const float NumInputFramesToInterpolate = CurrentInputFrameIndex + NumFramesToInterpolate * CurrentFrameRatio + AccumulationOfFrameDeltas;
144   Если (InInputFrameIndex < NumInputFramesToInterpolate)
147     Объявляет — const double QuadA = FrameRatioFrameDelta / 2.;
148     Объявляет — const double QuadB = CurrentFrameRatio + FrameRatioFrameDelta / 2.;
149     Объявляет — const double QuadC = CurrentInputFrameIndex - InInputFrameIndex;
150     Записывает в OutputFrameIndex значение static_cast<float>((-QuadB + FMath::Sqrt(QuadB * QuadB - 4. * QuadA * QuadC)) / (2. * QuadA))
152   Иначе
154     Записывает в OutputFrameIndex значение InInputFrameIndex - CurrentInputFrameIndex - NumFramesToInterpolate * CurrentFrameRatio - AccumulationOfFrameDeltas + NumFramesToInterpolate * TargetFrameRatio
155     Обновляет OutputFrameIndex операцией /= с TargetFrameRatio
158 Иначе
158   Если (TargetFrameRatio > 0.f)
160     Записывает в OutputFrameIndex значение (InInputFrameIndex - CurrentInputFrameIndex) / TargetFrameRatio
163 Возвращает OutputFrameIndex
```

<a id="sym-1551438"></a>

## Audio::FMultichannelLinearResampler::GetNumInputFramesNeededToProduceOutputFrames

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 166 · function

```
int32 Audio::FMultichannelLinearResampler::GetNumInputFramesNeededToProduceOutputFrames(int32 InNumOutputFrames) const
```

AST · строки 166–174

```
168 Если (InNumOutputFrames > 0)
170   Объявляет — const int32 NumBufferFrames = GetNumBufferFramesToProduceOutputFrames(InNumOutputFrames);
171   Возвращает FMath::CeilToInt(MapOutputFrameToInputFrame(InNumOutputFrames - 1)) + NumBufferFrames
173 Возвращает 0
```

<a id="sym-1551439"></a>

## Audio::FMultichannelLinearResampler::GetNumBufferFramesToProduceOutputFrames

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 176 · function

```
int32 Audio::FMultichannelLinearResampler::GetNumBufferFramesToProduceOutputFrames(int32 InNumOutputFrames) const
```

AST · строки 176–182

```
180 Вызывает check(InNumOutputFrames > 0)
181 Возвращает FMath::Max(1, InNumOutputFrames / 100) + 1
```

<a id="sym-1551440"></a>

## Audio::FMultichannelLinearResampler::ProcessAndConsumeAudioInternal

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 185 · function

```
int32 Audio::FMultichannelLinearResampler::ProcessAndConsumeAudioInternal(FMultichannelCircularBuffer & InAudio,OutputMultichannelBufferType & OutAudio)
```

AST · строки 185–252

```
187 Вызывает checkf(InAudio.Num() == OutAudio.Num(), TEXT("Input/output channel count mismatch."))
188 Вызывает checkf(InAudio.Num() == NumChannels, TEXT("Incorrect audio channel count."))
190 Объявляет — int32 NumOutputFrames = GetMultichannelBufferNumFrames(OutAudio);
191 Объявляет — const int32 NumAvailableInputFrames = GetMultichannelBufferNumFrames(InAudio);
192 Объявляет — int32 NumInputFramesRequired = GetNumInputFramesNeededToProduceOutputFrames(NumOutputFrames);
194 Если (NumAvailableInputFrames < NumInputFramesRequired)
203   Объявляет — const int32 NumBufferFrames = GetNumBufferFramesToProduceOutputFrames(NumOutputFrames);
204   Записывает в NumOutputFrames значение FMath::FloorToInt((NumAvailableInputFrames - NumBufferFrames) / FMath::Max(CurrentFrameRatio, TargetFrameRatio)) - 1
205   Записывает в NumOutputFrames значение FMath::Max(NumOutputFrames, 0)
206   Записывает в NumInputFramesRequired значение NumAvailableInputFrames
207   Вызывает checkf(NumInputFramesRequired > FMath::CeilToInt(MapOutputFrameToInputFrame(NumOutputFrames - 1)), TEXT("Invalid calculation. Required input frames (%d) does not satisfy need for input frames (%f)"), NumInputFramesRequired, MapOutputFrameToInputFrame(NumOutputFrames - 1))
210 Если (NumOutputFrames > 0)
212   Объявляет — float FinalInputFrameIndex = 0.f;
213   Объявляет — int32 NumFramesToPop = 0;
217   Вызывает WorkBuffer.SetNumUninitialized(NumInputFramesRequired, EAllowShrinking::No)
219   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
221     Объявляет — const int32 NumFramesCopied = InAudio[ChannelIndex].Peek(WorkBuffer.GetData(), NumInputFramesRequired);
222     Вызывает check(NumFramesCopied == NumInputFramesRequired)
224     Записывает в FinalInputFrameIndex значение ProcessChannelAudioInternal(WorkBuffer, TArrayView<float>(OutAudio[ChannelIndex].GetData(), NumOutputFrames))
225     Записывает в NumFramesToPop значение FMath::Floor(FinalInputFrameIndex)
228     Вызывает InAudio[ChannelIndex].Pop(NumFramesToPop)
232   Если (NumFramesToInterpolate > 0)
234     Если (NumFramesToInterpolate > NumOutputFrames)
236       Обновляет CurrentFrameRatio операцией += с NumOutputFrames * FrameRatioFrameDelta
237       Обновляет NumFramesToInterpolate операцией -= с NumOutputFrames
239     Иначе
241       Записывает в NumFramesToInterpolate значение 0
242       Записывает в CurrentFrameRatio значение TargetFrameRatio
247   Записывает в CurrentInputFrameIndex значение FinalInputFrameIndex - NumFramesToPop
248   Обновляет NumFramesToInterpolate операцией -= с FMath::Min(NumFramesToInterpolate, NumOutputFrames)
251 Возвращает NumOutputFrames
```

<a id="sym-1551441"></a>

## Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 254 · function

```
int32 Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio(FMultichannelCircularBuffer & InAudio,FMultichannelBuffer & OutAudio)
```

Возвращает результат ProcessAndConsumeAudioInternal с аргументами InAudio, OutAudio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает ProcessAndConsumeAudioInternal(InAudio, OutAudio)
```

<a id="sym-1551442"></a>

## Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 259 · function

```
int32 Audio::FMultichannelLinearResampler::ProcessAndConsumeAudio(FMultichannelCircularBuffer & InAudio,TArray<TArrayView<float>> & OutAudio)
```

Возвращает результат ProcessAndConsumeAudioInternal с аргументами InAudio, OutAudio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает ProcessAndConsumeAudioInternal(InAudio, OutAudio)
```

<a id="sym-1551443"></a>

## Audio::FMultichannelLinearResampler::ProcessChannelAudioInternal

Source/Runtime/SignalProcessing/Private/MultichannelLinearResampler.cpp, строка 264 · function

```
float Audio::FMultichannelLinearResampler::ProcessChannelAudioInternal(TArrayView<const float> InAudio,TArrayView<float> OutAudio)
```

AST · строки 264–321

```
266 Объявляет — const int32 NumOutputFrames = OutAudio.Num();
268 Если (NumOutputFrames < 1)
270   Возвращает 0.f
273 Объявляет — float* OutAudioData = OutAudio.GetData();
274 Объявляет — const float* InAudioData = InAudio.GetData();
276 Если ((CurrentFrameRatio == 1.f) && (CurrentInputFrameIndex == 0.f) && (0 == NumFramesToInterpolate))
279   Вызывает FMemory::Memcpy(OutAudioData, InAudioData, NumOutputFrames * sizeof(float))
280   Возвращает NumOutputFrames
282 Иначе
284   Объявляет — float InputFrameRatio = CurrentFrameRatio;
285   Объявляет — float InputFrameIndex = CurrentInputFrameIndex;
286   Объявляет — int32 LowerFrameIndex = 0;
288   Вызывает checkf(InputFrameIndex >= 0.f, TEXT("Input frame index references discarded data"))
291   Объявляет — int32 NumFramesComputed = FMath::Min(NumOutputFrames, NumFramesToInterpolate);
292   Цикл — for (int32 OutputFrameIndex = 0; OutputFrameIndex < NumFramesComputed; OutputFrameIndex++)
294     Записывает в LowerFrameIndex значение (int32)InputFrameIndex
295     Объявляет — float Alpha = InputFrameIndex - LowerFrameIndex;
296     Записывает в OutAudioData[OutputFrameIndex] значение FMath::Lerp(InAudioData[LowerFrameIndex], InAudioData[LowerFrameIndex + 1], Alpha)
298     Обновляет InputFrameRatio операцией += с FrameRatioFrameDelta
299     Обновляет InputFrameIndex операцией += с InputFrameRatio
303   Если (NumFramesComputed < NumOutputFrames)
305     Записывает в InputFrameRatio значение TargetFrameRatio
306     Цикл — for (int32 OutputFrameIndex = NumFramesComputed; OutputFrameIndex < NumOutputFrames; OutputFrameIndex++)
308       Записывает в LowerFrameIndex значение (int32)InputFrameIndex
309       Объявляет — float Alpha = InputFrameIndex - LowerFrameIndex;
310       Записывает в OutAudioData[OutputFrameIndex] значение FMath::Lerp(InAudioData[LowerFrameIndex], InAudioData[LowerFrameIndex + 1], Alpha)
311       Обновляет InputFrameIndex операцией += с InputFrameRatio
317   Вызывает checkf((LowerFrameIndex + 1) < InAudio.Num(), TEXT("Buffer overrun in multichannel linear resampler. Attempt to read index %d of array with %d elements. FrameRatio: %f, FrameRatioDelta: %f, NumFramesToInterpolate: %d"), LowerFrameIndex + 1, InAudio.Num(), CurrentFrameRatio, FrameRatioFrameDelta, NumFramesToInterpolate)
319   Возвращает InputFrameIndex
```

<a id="sym-1551444"></a>

## Audio::FPatchOutput::FPatchOutput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 23 · function

```
Audio::FPatchOutput::FPatchOutput(int32 InMaxCapacity,float InGain)
```

AST · строки 23–32

```
24 Инициализирует — : InternalBuffer(InMaxCapacity) , TargetGain(InGain) , PreviousGain(InGain) , PatchID(++PatchIDCounter) , NumAliveInputs(0) , SamplesPushedEvent(nullptr)
30 Пустое тело функции.
```

<a id="sym-1551445"></a>

## Audio::FPatchOutput::FPatchOutput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 35 · function

```
Audio::FPatchOutput::FPatchOutput()
```

AST · строки 35–43

```
36 Инициализирует — : InternalBuffer(0) , TargetGain(0.0f) , PreviousGain(0.0f) , PatchID(INDEX_NONE) , NumAliveInputs(0) , SamplesPushedEvent(nullptr)
42 Пустое тело функции.
```

<a id="sym-1551446"></a>

## Audio::FPatchOutput::~FPatchOutput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 45 · function

```
Audio::FPatchOutput::~FPatchOutput()
```

AST · строки 45–51

```
47 Если (FEvent* Event = SamplesPushedEvent.exchange(nullptr, std::memory_order_acq_rel))
49   Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-1551447"></a>

## Audio::FPatchOutput::PopAudio

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 53 · function

```
int32 Audio::FPatchOutput::PopAudio(float * OutBuffer,int32 NumSamples,bool bUseLatestAudio)
```

AST · строки 53–85

```
55 Если (IsInputStale())
57   Возвращает INDEX_NONE
60 Объявляет — const int32 CurrSamplesAvailable = GetNumSamplesAvailable();
61 Объявляет — const int32 CurrCapacity = InternalBuffer.GetCapacity();
62 Объявляет — const int32 CurrSamplesFilled = CurrCapacity - CurrSamplesAvailable;
64 Если (bUseLatestAudio && InternalBuffer.Num() > (uint32) NumSamples)
66   Вызывает InternalBuffer.SetNum((uint32)NumSamples)
69 Объявляет — int32 PopResult = InternalBuffer.Pop(OutBuffer, NumSamples);
70 Объявляет — TArrayView<float> OutBufferView(OutBuffer, PopResult);
73 Объявляет — float TG = TargetGain, PG = PreviousGain;
74 Если (FMath::IsNearlyEqual(TG, PG))
76   Вызывает ArrayMultiplyByConstantInPlace(OutBufferView, PreviousGain)
78 Иначе
80   Вызывает ArrayFade(OutBufferView, PreviousGain, TargetGain)
81   Записывает в PreviousGain значение TargetGain
84 Возвращает PopResult
```

<a id="sym-1551448"></a>

## Audio::FPatchOutput::IsInputStale

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 87 · function

```
bool Audio::FPatchOutput::IsInputStale() const
```

AST · строки 87–90

```
89 Возвращает NumAliveInputs.load(std::memory_order_relaxed) == 0
```

<a id="sym-1551449"></a>

## Audio::FPatchOutput::PushAudioToInternalBuffer

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 92 · function

```
int32 Audio::FPatchOutput::PushAudioToInternalBuffer(const float * InBuffer,int32 NumSamples)
```

AST · строки 92–107

```
94 Объявляет — const int32 NumSamplesPushed = InBuffer ? InternalBuffer.Push(InBuffer, NumSamples) : InternalBuffer.PushZeros(NumSamples);
97 Если (FEvent* Event = SamplesPushedEvent.load(std::memory_order_acquire))
99   Вызывает Event->Trigger()
102 Объявляет — const int32 CurrSamplesAvailable = GetNumSamplesAvailable();
103 Объявляет — const int32 CurrCapacity = InternalBuffer.GetCapacity();
104 Объявляет — const int32 CurrSamplesFilled = CurrCapacity - CurrSamplesAvailable;
106 Возвращает NumSamplesPushed
```

<a id="sym-1551450"></a>

## Audio::FPatchOutput::EmptyInternalBuffer

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 109 · function

```
void Audio::FPatchOutput::EmptyInternalBuffer()
```

AST · строки 109–113

```
112 Вызывает InternalBuffer.Pop(GetNumSamplesAvailable())
```

<a id="sym-1551451"></a>

## Audio::FPatchOutput::MixInAudio

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 115 · function

```
int32 Audio::FPatchOutput::MixInAudio(float * OutBuffer,int32 NumSamples,bool bUseLatestAudio)
```

AST · строки 115–150

```
117 Если (IsInputStale())
119   Возвращает INDEX_NONE
122 Вызывает MixingBuffer.SetNumUninitialized(NumSamples, EAllowShrinking::No)
123 Объявляет — int32 PopResult = 0;
125 Если (bUseLatestAudio && InternalBuffer.Num() > (uint32)NumSamples)
127   Вызывает InternalBuffer.SetNum(((uint32)NumSamples))
128   Записывает в PopResult значение InternalBuffer.Peek(MixingBuffer.GetData(), NumSamples)
130 Иначе
132   Записывает в PopResult значение InternalBuffer.Pop(MixingBuffer.GetData(), NumSamples)
135 Объявляет — TArrayView<const float> MixingBufferView(MixingBuffer.GetData(), PopResult);
136 Объявляет — TArrayView<float> OutBufferView(OutBuffer, PopResult);
138 Объявляет — float TG = TargetGain, PG = PreviousGain;
139 Если (FMath::IsNearlyEqual(TG, PG))
141   Вызывает ArrayMixIn(MixingBufferView, OutBufferView, PreviousGain)
143 Иначе
145   Вызывает ArrayMixIn(MixingBufferView, OutBufferView, PreviousGain, TargetGain)
146   Записывает в PreviousGain значение TargetGain
149 Возвращает PopResult
```

<a id="sym-1551452"></a>

## Audio::FPatchOutput::GetNumSamplesAvailable

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 153 · function

```
int32 Audio::FPatchOutput::GetNumSamplesAvailable() const
```

Возвращает результат InternalBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает InternalBuffer.Num()
```

<a id="sym-1551453"></a>

## Audio::FPatchOutput::GetNumSamplesOverhead

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 158 · function

```
int32 Audio::FPatchOutput::GetNumSamplesOverhead() const
```

Возвращает результат InternalBuffer.Remainder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает InternalBuffer.Remainder()
```

<a id="sym-1551454"></a>

## Audio::FPatchOutput::WaitUntilNumSamplesAvailable

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 163 · function

```
bool Audio::FPatchOutput::WaitUntilNumSamplesAvailable(int32 InNumSamplesToWaitFor,uint32 TimeOutMilliseconds)
```

AST · строки 163–228

```
167 Если (IsInputStale() || GetNumSamplesAvailable() >= InNumSamplesToWaitFor)
169   Возвращает true
174 Если (!TimeOutMilliseconds || InternalBuffer.GetCapacity() < uint32(InNumSamplesToWaitFor))
176   Возвращает false
181 Объявляет — FEvent* Event = SamplesPushedEvent.load(std::memory_order_acquire);
182 Если (!Event)
184   Объявляет — FEvent* NewEvent = FPlatformProcess::GetSynchEventFromPool(false);
185   Если (SamplesPushedEvent.compare_exchange_strong(Event, NewEvent, std::memory_order_release, std::memory_order_acquire))
188     Записывает в Event значение NewEvent
190   Иначе
193     Вызывает FPlatformProcess::ReturnSynchEventToPool(NewEvent)
198 Объявляет — double CurrentTime = FPlatformTime::Seconds();
199 Объявляет — double WaitStopTime = CurrentTime + 0.001 * TimeOutMilliseconds;
203 Цикл с условием — while (!IsInputStale() && GetNumSamplesAvailable() < InNumSamplesToWaitFor)
206   Вызывает Event->Wait(TimeOutMilliseconds)
209   Если (TimeOutMilliseconds != MAX_uint32)
211     Записывает в CurrentTime значение FPlatformTime::Seconds()
214     Объявляет — double TimeOutRemainder = (WaitStopTime - CurrentTime) * 1000.;
215     Если (!(TimeOutRemainder > 0.))
217       Возвращает IsInputStale() || GetNumSamplesAvailable() >= InNumSamplesToWaitFor
222     Записывает в TimeOutMilliseconds значение uint32(TimeOutRemainder)
227 Возвращает true
```

<a id="sym-1551455"></a>

## Audio::FPatchInput::FPatchInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 230 · function

```
Audio::FPatchInput::FPatchInput(const FPatchOutputStrongPtr & InOutput)
```

AST · строки 230–237

```
231 Инициализирует — : OutputHandle(InOutput)
233 Если (OutputHandle.IsValid())
235   Вызывает OutputHandle->NumAliveInputs.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1551456"></a>

## Audio::FPatchInput::FPatchInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 239 · function

```
Audio::FPatchInput::FPatchInput(const FPatchInput & InOther)
```

AST · строки 239–246

```
240 Инициализирует — : OutputHandle(InOther.OutputHandle)
242 Если (OutputHandle.IsValid())
244   Вызывает OutputHandle->NumAliveInputs.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1551457"></a>

## Audio::FPatchInput::FPatchInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 248 · function

```
Audio::FPatchInput::FPatchInput(FPatchInput && Other)
```

AST · строки 248–253

```
249 Инициализирует — : OutputHandle(MoveTemp(Other.OutputHandle)) , PushCallsCounter(Other.PushCallsCounter)
252 Записывает в Other.PushCallsCounter значение 0
```

<a id="sym-1551458"></a>

## Audio::FPatchInput::operator =

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 255 · function

```
FPatchInput & Audio::FPatchInput::operator =(const FPatchInput & Other)
```

Границы Ctags · строки 255–260

```
257 Объявляет — FPatchInput NewPatchInput(Other);
258 Вызывает Swap(NewPatchInput, *this)
259 Возвращает *this
```

<a id="sym-1551459"></a>

## Audio::FPatchInput::operator =

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 262 · function

```
FPatchInput & Audio::FPatchInput::operator =(FPatchInput && Other)
```

Границы Ctags · строки 262–267

```
264 Объявляет — FPatchInput NewPatchInput(MoveTemp(Other));
265 Вызывает Swap(NewPatchInput, *this)
266 Возвращает *this
```

<a id="sym-1551460"></a>

## Audio::FPatchInput::~FPatchInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 269 · function

```
Audio::FPatchInput::~FPatchInput()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает Reset()
```

<a id="sym-1551461"></a>

## Audio::FPatchInput::PushAudio

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 274 · function

```
int32 Audio::FPatchInput::PushAudio(const float * InBuffer,int32 NumSamples)
```

AST · строки 274–299

```
276 Если (!OutputHandle.IsValid())
278   Возвращает INDEX_NONE
281 Объявляет — int32 SamplesPushed = OutputHandle->PushAudioToInternalBuffer(InBuffer, NumSamples);
286 Объявляет — const int32 PushCallsPerOutputCleanupCheck = FMath::Max(1, MultithreadedPatchingPushCallsPerOutputCleanupCheckCVar);
287 Записывает в PushCallsCounter значение (PushCallsCounter + 1) % PushCallsPerOutputCleanupCheck
288 Если (PushCallsCounter == 0 || SamplesPushed == 0)
290   Если (OutputHandle.IsUnique())
293     Вызывает OutputHandle.Reset()
294     Записывает в SamplesPushed значение INDEX_NONE
298 Возвращает SamplesPushed
```

<a id="sym-1551462"></a>

## Audio::FPatchInput::ClearAudio

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 301 · function

```
void Audio::FPatchInput::ClearAudio()
```

AST · строки 301–309

```
303 Если (!OutputHandle.IsValid())
305   Завершает вызов без значения
308 Вызывает OutputHandle->EmptyInternalBuffer()
```

<a id="sym-1551463"></a>

## Audio::FPatchInput::GetNumSamplesAvailable

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 312 · function

```
int32 Audio::FPatchInput::GetNumSamplesAvailable() const
```

AST · строки 312–320

```
314 Если (!OutputHandle.IsValid())
316   Возвращает 0
319 Возвращает OutputHandle->GetNumSamplesAvailable()
```

<a id="sym-1551464"></a>

## Audio::FPatchInput::GetNumSamplesOverhead

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 322 · function

```
int32 Audio::FPatchInput::GetNumSamplesOverhead() const
```

AST · строки 322–330

```
324 Если (!OutputHandle.IsValid())
326   Возвращает 0
329 Возвращает OutputHandle->GetNumSamplesOverhead()
```

<a id="sym-1551465"></a>

## Audio::FPatchInput::SetGain

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 332 · function

```
void Audio::FPatchInput::SetGain(float InGain)
```

AST · строки 332–340

```
334 Если (!OutputHandle.IsValid())
336   Завершает вызов без значения
339 Записывает в OutputHandle->TargetGain значение InGain
```

<a id="sym-1551466"></a>

## Audio::FPatchInput::IsOutputStillActive

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 342 · function

```
bool Audio::FPatchInput::IsOutputStillActive() const
```

AST · строки 342–345

```
344 Возвращает OutputHandle.IsValid() && !OutputHandle.IsUnique()
```

<a id="sym-1551467"></a>

## Audio::FPatchInput::IsValid

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 347 · function

```
bool Audio::FPatchInput::IsValid() const
```

Возвращает результат OutputHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает OutputHandle.IsValid()
```

<a id="sym-1551468"></a>

## Audio::FPatchInput::Reset

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 352 · function

```
void Audio::FPatchInput::Reset()
```

AST · строки 352–366

```
354 Если (OutputHandle.IsValid())
356   Если (OutputHandle->NumAliveInputs.fetch_sub(1, std::memory_order_relaxed) == 1)
358     Если (FEvent* Event = OutputHandle->SamplesPushedEvent.load(std::memory_order_acquire))
361       Вызывает Event->Trigger()
364   Вызывает OutputHandle.Reset()
```

<a id="sym-1551469"></a>

## Audio::FPatchMixer::AddNewInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 368 · function

```
FPatchInput Audio::FPatchMixer::AddNewInput(int32 InMaxLatencyInSamples,float InGain)
```

AST · строки 368–374

```
370 Объявляет — FScopeLock ScopeLock(&PendingNewInputsCriticalSection);
372 Объявляет — const int32 NewPatchIndex = PendingNewInputs.Add(MakeShared<FPatchOutput, ESPMode::ThreadSafe>(InMaxLatencyInSamples, InGain));
373 Возвращает FPatchInput(PendingNewInputs[NewPatchIndex])
```

<a id="sym-1551470"></a>

## Audio::FPatchMixer::AddNewInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 376 · function

```
void Audio::FPatchMixer::AddNewInput(const FPatchInput & InPatchInput)
```

AST · строки 376–386

```
378 Если (!InPatchInput.OutputHandle.IsValid())
380   Завершает вызов без значения
383 Объявляет — FScopeLock ScopeLock(&PendingNewInputsCriticalSection);
385 Вызывает PendingNewInputs.Add(InPatchInput.OutputHandle)
```

<a id="sym-1551471"></a>

## Audio::FPatchMixer::RemovePatch

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 388 · function

```
void Audio::FPatchMixer::RemovePatch(const FPatchInput & InPatchInput)
```

AST · строки 388–398

```
391 Если (!InPatchInput.OutputHandle.IsValid())
393   Завершает вызов без значения
396 Объявляет — FScopeLock ScopeLock(&InputDeletionCriticalSection);
397 Вызывает DisconnectedInputs.Add(InPatchInput.OutputHandle->PatchID)
```

<a id="sym-1551472"></a>

## Audio::FPatchMixer::PopAudio

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 400 · function

```
int32 Audio::FPatchMixer::PopAudio(float * OutBuffer,int32 OutNumSamples,bool bUseLatestAudio)
```

AST · строки 400–417

```
402 Объявляет — FScopeLock ScopeLock(&CurrentPatchesCriticalSection);
404 Вызывает CleanUpDisconnectedPatches()
405 Вызывает ConnectNewPatches()
407 Вызывает FMemory::Memzero(OutBuffer, OutNumSamples * sizeof(float))
408 Объявляет — int32 MaxPoppedSamples = 0;
410 Перебор — for (FPatchOutputStrongPtr& OutputPtr : CurrentInputs)
412   Объявляет — const int32 NumPoppedSamples = OutputPtr->MixInAudio(OutBuffer, OutNumSamples, bUseLatestAudio);
413   Записывает в MaxPoppedSamples значение FMath::Max(NumPoppedSamples, MaxPoppedSamples)
416 Возвращает MaxPoppedSamples
```

<a id="sym-1551473"></a>

## Audio::FPatchMixer::Num

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 419 · function

```
int32 Audio::FPatchMixer::Num()
```

AST · строки 419–427

```
421 Объявляет — FScopeLock ScopeLock(&CurrentPatchesCriticalSection);
423 Вызывает CleanUpDisconnectedPatches()
424 Вызывает ConnectNewPatches()
426 Возвращает CurrentInputs.Num()
```

<a id="sym-1551474"></a>

## Audio::FPatchMixer::MaxNumberOfSamplesThatCanBePopped

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 429 · function

```
int32 Audio::FPatchMixer::MaxNumberOfSamplesThatCanBePopped()
```

AST · строки 429–453

```
431 Объявляет — FScopeLock ScopeLock(&CurrentPatchesCriticalSection);
433 Вызывает CleanUpDisconnectedPatches()
434 Вызывает ConnectNewPatches()
436 Если (CurrentInputs.IsEmpty())
438   Возвращает INDEX_NONE
442 Объявляет — uint32 SmallestNumSamplesBuffered = TNumericLimits<uint32>::Max();
444 Перебор — for (FPatchOutputStrongPtr& Output : CurrentInputs)
446   Если (Output.IsValid())
448     Записывает в SmallestNumSamplesBuffered значение FMath::Min(SmallestNumSamplesBuffered, Output->InternalBuffer.Num())
452 Возвращает SmallestNumSamplesBuffered
```

<a id="sym-1551475"></a>

## Audio::FPatchMixer::WaitUntilNumSamplesAvailable

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 455 · function

```
bool Audio::FPatchMixer::WaitUntilNumSamplesAvailable(int32 NumSamples,uint32 TimeOutMilliseconds)
```

AST · строки 455–500

```
457 Объявляет — FScopeLock ScopeLock(&CurrentPatchesCriticalSection);
459 Вызывает CleanUpDisconnectedPatches()
460 Вызывает ConnectNewPatches()
462 Если (CurrentInputs.IsEmpty())
466   Возвращает true
470 Объявляет — double CurrentTime = FPlatformTime::Seconds();
471 Объявляет — double WaitStopTime = CurrentTime + 0.001 * TimeOutMilliseconds;
472 Перебор — for (FPatchOutputStrongPtr& Output : CurrentInputs)
474   Объявляет — bool bSamplesAvailable;
475   Тело цикла — do
477     Записывает в bSamplesAvailable значение Output->WaitUntilNumSamplesAvailable(NumSamples, TimeOutMilliseconds)
480     Если (TimeOutMilliseconds != MAX_uint32)
482       Записывает в CurrentTime значение FPlatformTime::Seconds()
485       Объявляет — double TimeOutRemainder = (WaitStopTime - CurrentTime) * 1000.;
486       Если (!bSamplesAvailable && !(TimeOutRemainder > 0.))
488         Возвращает false
493       Записывает в TimeOutMilliseconds значение TimeOutRemainder > 0. ? uint32(TimeOutRemainder) : 0
475   Условие продолжения — (!bSamplesAvailable)
499 Возвращает true
```

<a id="sym-1551476"></a>

## Audio::FPatchMixer::DisconnectAllInputs

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 502 · function

```
void Audio::FPatchMixer::DisconnectAllInputs()
```

AST · строки 502–506

```
504 Объявляет — FScopeLock ScopeLock(&CurrentPatchesCriticalSection);
505 Вызывает CurrentInputs.Reset()
```

<a id="sym-1551477"></a>

## Audio::FPatchMixer::ConnectNewPatches

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 508 · function

```
void Audio::FPatchMixer::ConnectNewPatches()
```

AST · строки 508–520

```
510 Объявляет — FScopeLock ScopeLock(&PendingNewInputsCriticalSection);
514 Перебор — for (FPatchOutputStrongPtr& Patch : PendingNewInputs)
516   Вызывает CurrentInputs.Add(Patch)
519 Вызывает PendingNewInputs.Reset()
```

<a id="sym-1551478"></a>

## Audio::FPatchMixer::CleanUpDisconnectedPatches

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 522 · function

```
void Audio::FPatchMixer::CleanUpDisconnectedPatches()
```

AST · строки 522–578

```
524 Объявляет — FScopeLock PendingInputDeletionScopeLock(&InputDeletionCriticalSection);
528 Перебор — for (const FPatchOutputStrongPtr& Patch : CurrentInputs)
530   Вызывает check(Patch.IsValid())
532   Если (Patch->IsInputStale())
534     Вызывает DisconnectedInputs.Add(Patch->PatchID)
539 Перебор — for (const int32& PatchID : DisconnectedInputs)
541   Объявляет — bool bInputRemoved = false;
545   Объявляет — FScopeLock PendingNewInputsScopeLock(&PendingNewInputsCriticalSection);
546   Цикл — for (int32 Index = 0; Index < PendingNewInputs.Num(); Index++)
548     Вызывает checkSlow(CurrentInputs[Index].IsValid())
550     Если (PatchID == PendingNewInputs[Index]->PatchID)
552       Вызывает PendingNewInputs.RemoveAtSwap(Index)
553       Записывает в bInputRemoved значение true
554       Выходит из ближайшего цикла или switch — break;
559   Если (bInputRemoved)
561     Переходит к следующей итерации — continue;
565   Цикл — for (int32 Index = 0; Index < CurrentInputs.Num(); Index++)
567     Вызывает checkSlow(CurrentInputs[Index].IsValid())
569     Если (PatchID == CurrentInputs[Index]->PatchID)
571       Вызывает CurrentInputs.RemoveAtSwap(Index)
572       Выходит из ближайшего цикла или switch — break;
577 Вызывает DisconnectedInputs.Reset()
```

<a id="sym-1551479"></a>

## Audio::FPatchSplitter::AddNewPatch

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 580 · function

```
FPatchOutputStrongPtr Audio::FPatchSplitter::AddNewPatch(int32 MaxLatencyInSamples,float InGain)
```

AST · строки 580–589

```
582 Объявляет — FPatchOutputStrongPtr StrongOutputPtr = MakeShared<FPatchOutput, ESPMode::ThreadSafe>(MaxLatencyInSamples * 2, InGain);
584 Объявляет — FScopeLock ScopeLock(&PendingOutputsCriticalSection);
585 Вызывает PendingOutputs.Add(StrongOutputPtr)
588 Возвращает StrongOutputPtr
```

<a id="sym-1551480"></a>

## Audio::FPatchSplitter::AddNewPatch

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 591 · function

```
void Audio::FPatchSplitter::AddNewPatch(FPatchOutputStrongPtr && InPatchOutputStrongPtr)
```

AST · строки 591–595

```
593 Объявляет — FScopeLock ScopeLock(&PendingOutputsCriticalSection);
594 Вызывает PendingOutputs.Add(MoveTemp(InPatchOutputStrongPtr))
```

<a id="sym-1551481"></a>

## Audio::FPatchSplitter::AddNewPatch

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 597 · function

```
void Audio::FPatchSplitter::AddNewPatch(const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

AST · строки 597–601

```
599 Объявляет — FScopeLock ScopeLock(&PendingOutputsCriticalSection);
600 Вызывает PendingOutputs.Add(InPatchOutputStrongPtr)
```

<a id="sym-1551482"></a>

## Audio::FPatchSplitter::Num

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 603 · function

```
int32 Audio::FPatchSplitter::Num()
```

AST · строки 603–608

```
605 Объявляет — FScopeLock ScopeLock(&ConnectedOutputsCriticalSection);
606 Вызывает AddPendingPatches()
607 Возвращает ConnectedOutputs.Num()
```

<a id="sym-1551483"></a>

## Audio::FPatchSplitter::MaxNumberOfSamplesThatCanBePushed

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 610 · function

```
int32 Audio::FPatchSplitter::MaxNumberOfSamplesThatCanBePushed()
```

AST · строки 610–632

```
612 Объявляет — FScopeLock ScopeLock(&ConnectedOutputsCriticalSection);
613 Вызывает AddPendingPatches()
615 Если (ConnectedOutputs.IsEmpty())
617   Возвращает INDEX_NONE
621 Объявляет — uint32 SmallestRemainder = TNumericLimits<uint32>::Max();
622 Перебор — for (FPatchInput& Input : ConnectedOutputs)
624   Объявляет — const uint32 InputRemainder = Input.OutputHandle->InternalBuffer.Remainder();
625   Если (InputRemainder > 0 || Input.IsOutputStillActive())
627     Записывает в SmallestRemainder значение FMath::Min(SmallestRemainder, InputRemainder)
631 Возвращает SmallestRemainder
```

<a id="sym-1551484"></a>

## Audio::FPatchSplitter::AddPendingPatches

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 634 · function

```
void Audio::FPatchSplitter::AddPendingPatches()
```

AST · строки 634–638

```
636 Объявляет — FScopeLock ScopeLock(&PendingOutputsCriticalSection);
637 Вызывает ConnectedOutputs.Append(MoveTemp(PendingOutputs))
```

<a id="sym-1551485"></a>

## Audio::FPatchSplitter::PushAudio

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 640 · function

```
int32 Audio::FPatchSplitter::PushAudio(const float * InBuffer,int32 InNumSamples)
```

AST · строки 640–665

```
642 Объявляет — FScopeLock ScopeLock(&ConnectedOutputsCriticalSection);
643 Вызывает AddPendingPatches()
645 Если (ConnectedOutputs.IsEmpty())
647   Возвращает INDEX_NONE
650 Объявляет — int32 MinimumSamplesPushed = TNumericLimits<int32>::Max();
651 Цикл — for (int32 Index = ConnectedOutputs.Num() - 1; Index >= 0; Index--)
653   Объявляет — FPatchInput& ConnectedOutput = ConnectedOutputs[Index];
654   Объявляет — const int32 NumSamplesPushed = ConnectedOutput.PushAudio(InBuffer, InNumSamples);
655   Если (NumSamplesPushed == INDEX_NONE)
657     Вызывает ConnectedOutputs.RemoveAtSwap(Index, EAllowShrinking::No)
659   Иначе
661     Записывает в MinimumSamplesPushed значение FMath::Min(MinimumSamplesPushed, NumSamplesPushed)
664 Возвращает MinimumSamplesPushed
```

<a id="sym-1551486"></a>

## Audio::FPatchMixerSplitter::AddNewOutput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 667 · function

```
FPatchOutputStrongPtr Audio::FPatchMixerSplitter::AddNewOutput(int32 MaxLatencyInSamples,float InGain)
```

Возвращает результат Splitter.AddNewPatch с аргументами MaxLatencyInSamples, InGain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает Splitter.AddNewPatch(MaxLatencyInSamples, InGain)
```

<a id="sym-1551487"></a>

## Audio::FPatchMixerSplitter::AddNewOutput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 672 · function

```
void Audio::FPatchMixerSplitter::AddNewOutput(const FPatchOutputStrongPtr & InPatchOutputStrongPtr)
```

Передаёт управление Splitter.AddNewPatch с аргументами InPatchOutputStrongPtr. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает Splitter.AddNewPatch(InPatchOutputStrongPtr)
```

<a id="sym-1551488"></a>

## Audio::FPatchMixerSplitter::AddNewInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 677 · function

```
FPatchInput Audio::FPatchMixerSplitter::AddNewInput(int32 MaxLatencyInSamples,float InGain)
```

Возвращает результат Mixer.AddNewInput с аргументами MaxLatencyInSamples, InGain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает Mixer.AddNewInput(MaxLatencyInSamples, InGain)
```

<a id="sym-1551489"></a>

## Audio::FPatchMixerSplitter::AddNewInput

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 682 · function

```
void Audio::FPatchMixerSplitter::AddNewInput(FPatchInput & InInput)
```

Передаёт управление Mixer.AddNewInput с аргументами InInput. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает Mixer.AddNewInput(InInput)
```

<a id="sym-1551490"></a>

## Audio::FPatchMixerSplitter::RemovePatch

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 687 · function

```
void Audio::FPatchMixerSplitter::RemovePatch(const FPatchInput & InInput)
```

Передаёт управление Mixer.RemovePatch с аргументами InInput. Сам вызов записан как отдельная инструкция.

AST · строки 687–690

```
689 Вызывает Mixer.RemovePatch(InInput)
```

<a id="sym-1551491"></a>

## Audio::FPatchMixerSplitter::ProcessAudio

Source/Runtime/SignalProcessing/Private/MultithreadedPatching.cpp, строка 692 · function

```
void Audio::FPatchMixerSplitter::ProcessAudio()
```

AST · строки 692–714

```
694 Объявляет — const int32 NumSamplesToPop = Mixer.MaxNumberOfSamplesThatCanBePopped();
695 Объявляет — const int32 NumSamplesToPush = Splitter.MaxNumberOfSamplesThatCanBePushed();
696 Объявляет — const int32 NumSamplesToForward = FMath::Min(NumSamplesToPush, NumSamplesToPop);
698 Если (NumSamplesToForward <= 0)
702   Завершает вызов без значения
705 Вызывает IntermediateBuffer.Reset()
706 Вызывает IntermediateBuffer.AddUninitialized(NumSamplesToForward)
709 Объявляет — int32 PopResult = Mixer.PopAudio(IntermediateBuffer.GetData(), NumSamplesToForward, false);
710 Вызывает check(PopResult == NumSamplesToForward)
713 Вызывает Splitter.PushAudio(IntermediateBuffer.GetData(), NumSamplesToForward)
```

<a id="sym-1551492"></a>

## Audio::FWhiteNoise::FWhiteNoise

Source/Runtime/SignalProcessing/Private/Noise.cpp, строка 9 · function

```
Audio::FWhiteNoise::FWhiteNoise(int32 InRandomSeed)
```

AST · строки 9–11

```
10 Инициализирует — : RandomStream{ InRandomSeed }
11 Пустое тело функции.
```

<a id="sym-1551493"></a>

## Audio::FWhiteNoise::FWhiteNoise

Source/Runtime/SignalProcessing/Private/Noise.cpp, строка 13 · function

```
Audio::FWhiteNoise::FWhiteNoise()
```

AST · строки 13–15

```
14 Инициализирует — : FWhiteNoise{ static_cast<int32>(FPlatformTime::Cycles()) }
15 Пустое тело функции.
```

<a id="sym-1551494"></a>

## Audio::FPinkNoise::FPinkNoise

Source/Runtime/SignalProcessing/Private/Noise.cpp, строка 17 · function

```
Audio::FPinkNoise::FPinkNoise(int32 InRandomSeed)
```

AST · строки 17–25

```
18 Инициализирует — : Noise{ InRandomSeed } , X_Z{ 0,0,0,0 } , Y_Z{ 0,0.0,0 } , A0{ 1.0f }
23 Операция — static_assert(UE_ARRAY_COUNT(X_Z) == 4, "sizeof(X_Z)==4");
24 Операция — static_assert(UE_ARRAY_COUNT(Y_Z) == 4, "sizeof(Y_Z)==4");
```

<a id="sym-1551495"></a>

## Audio::FPinkNoise::FPinkNoise

Source/Runtime/SignalProcessing/Private/Noise.cpp, строка 27 · function

```
Audio::FPinkNoise::FPinkNoise()
```

AST · строки 27–29

```
28 Инициализирует — : FPinkNoise{static_cast<int32>(FPlatformTime::Cycles())}
29 Пустое тело функции.
```

<a id="sym-1551496"></a>

## Audio::FPinkNoise::Generate

Source/Runtime/SignalProcessing/Private/Noise.cpp, строка 31 · function

```
float Audio::FPinkNoise::Generate()
```

AST · строки 31–62

```
35 Объявляет — static constexpr float A[3] { -2.494956002f,2.017265875f, -0.522189400f };
36 Объявляет — static constexpr float B[4] { 0.049922035f,-0.095993537f,0.050612699f,-0.004408786f};
38 Записывает в X_Z[0] значение Noise.Generate()
40 Объявляет — float Yn = X_Z[0]*B[0] + X_Z[1]*B[1] + X_Z[2]*B[2] + X_Z[3]*B[3] - Y_Z[0]*A[0] - Y_Z[1]*A[1] - Y_Z[2]*A[2];
51 Записывает в X_Z[3] значение X_Z[2]
52 Записывает в X_Z[2] значение X_Z[1]
53 Записывает в X_Z[1] значение X_Z[0]
56 Записывает в Y_Z[3] значение Y_Z[2]
57 Записывает в Y_Z[2] значение Y_Z[1]
58 Записывает в Y_Z[1] значение Y_Z[0]
59 Записывает в Y_Z[0] значение Yn
61 Возвращает Yn
```

<a id="sym-1551497"></a>

## FOggVorbisEncoderPrivateState::FOggVorbisEncoderPrivateState

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 22 · function

```
FOggVorbisEncoderPrivateState::FOggVorbisEncoderPrivateState(const FSoundQualityInfo & InInfo)
```

AST · строки 22–38

```
24 Вызывает vorbis_info_init(&BitstreamSettings)
25 Если (vorbis_encode_init_vbr(&BitstreamSettings, InInfo.NumChannels, InInfo.SampleRate, ((float)InInfo.Quality) / 100.0f))
27   Вызывает UE_LOGF(LogTemp, Warning, " Error initializing Ogg Vorbis encoder!")
31 Вызывает vorbis_analysis_init(&DspState, &BitstreamSettings)
34 Вызывает vorbis_block_init(&DspState, &CurrentBlock)
37 Вызывает ogg_stream_init(&StreamState, 0)
```

<a id="sym-1551498"></a>

## FOggVorbisEncoderPrivateState::~FOggVorbisEncoderPrivateState

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 40 · function

```
FOggVorbisEncoderPrivateState::~FOggVorbisEncoderPrivateState()
```

AST · строки 40–46

```
42 Вызывает ogg_stream_clear(&StreamState)
43 Вызывает vorbis_block_clear(&CurrentBlock)
44 Вызывает vorbis_dsp_clear(&DspState)
45 Вызывает vorbis_info_clear(&BitstreamSettings)
```

<a id="sym-1551499"></a>

## FOggVorbisEncoderPrivateState::PushPacket

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 48 · function

```
void FOggVorbisEncoderPrivateState::PushPacket(ogg_packet & InPacket)
```

AST · строки 48–52

```
50 Объявляет — int32 Result = ogg_stream_packetin(&StreamState, &InPacket);
51 Вызывает ensureAlwaysMsgf(Result == 0, TEXT("Pushing packet to the Ogg Stream failed. Make sure Ogg Stream was properly initialized."))
```

<a id="sym-1551500"></a>

## FOggVorbisEncoderPrivateState::PopPages

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 55 · function

```
void FOggVorbisEncoderPrivateState::PopPages(TArray<uint8> & DataToAppendTo)
```

AST · строки 55–74

```
58 Тело цикла — do
60   Объявляет — int32 BytesWritten = ogg_stream_pageout(&StreamState, &CurrentPage);
64   Если (BytesWritten == 0)
66     Выходит из ближайшего цикла или switch — break;
68   Иначе
70     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.header, CurrentPage.header_len)
71     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.body, CurrentPage.body_len)
58 Условие продолжения — (!ogg_page_eos(&CurrentPage))
```

<a id="sym-1551501"></a>

## FOggVorbisEncoderPrivateState::FlushPages

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 78 · function

```
void FOggVorbisEncoderPrivateState::FlushPages(TArray<uint8> & DataToAppendTo)
```

AST · строки 78–96

```
80 Цикл с условием — while (true)
83   Объявляет — int32 BytesPopped = ogg_stream_flush(&StreamState, &CurrentPage);
86   Если (!BytesPopped)
88     Завершает вызов без значения
90   Иначе
92     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.header, CurrentPage.header_len)
93     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.body, CurrentPage.body_len)
```

<a id="sym-1551502"></a>

## FOggVorbisEncoderPrivateState::FOggVorbisEncoderPrivateState

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 99 · prototype

```
FOggVorbisEncoderPrivateState::FOggVorbisEncoderPrivateState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1551503"></a>

## FOggVorbisEncoder::FOggVorbisEncoder

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 102 · function

```
FOggVorbisEncoder::FOggVorbisEncoder(const FSoundQualityInfo & InInfo,int32 AverageBufferCallbackSize)
```

AST · строки 102–108

```
103 Инициализирует — : Audio::IAudioEncoder(AverageBufferCallbackSize * 4, 65536 * 4) // Vorbis ogg pages can be relatively large- up to 256 kb. , NumChannels(InInfo.NumChannels) , PrivateState(nullptr)
107 Вызывает Init(InInfo)
```

<a id="sym-1551504"></a>

## FOggVorbisEncoder::GetCompressedPacketSize

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 110 · function

```
int32 FOggVorbisEncoder::GetCompressedPacketSize() const
```

AST · строки 110–115

```
114 Возвращает 0
```

<a id="sym-1551505"></a>

## FOggVorbisEncoder::SamplesRequiredPerEncode

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 117 · function

```
int64 FOggVorbisEncoder::SamplesRequiredPerEncode() const
```

AST · строки 117–121

```
120 Возвращает 1024
```

<a id="sym-1551506"></a>

## FOggVorbisEncoder::StartFile

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 123 · function

```
bool FOggVorbisEncoder::StartFile(const FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutFileStart)
```

AST · строки 123–155

```
125 Вызывает check(OutFileStart.Num() == 0)
126 Вызывает check(PrivateState == nullptr)
129 Записывает в PrivateState значение new FOggVorbisEncoderPrivateState(InQualityInfo)
132 Объявляет — vorbis_comment EncoderComment;
133 Вызывает vorbis_comment_init(&EncoderComment)
134 Вызывает vorbis_comment_add_tag(&EncoderComment, "ENCODER", "UnrealEngine4Runtime")
137 Объявляет — ogg_packet HeaderPacket;
138 Объявляет — ogg_packet CommHeaderPacket;
139 Объявляет — ogg_packet CodeHeaderPacket;
140 Вызывает vorbis_analysis_headerout(&PrivateState->DspState, &EncoderComment, &HeaderPacket, &CommHeaderPacket, &CodeHeaderPacket)
143 Вызывает vorbis_comment_clear(&EncoderComment)
146 Вызывает PrivateState->PushPacket(HeaderPacket)
147 Вызывает PrivateState->PushPacket(CommHeaderPacket)
148 Вызывает PrivateState->PushPacket(CodeHeaderPacket)
152 Вызывает PrivateState->FlushPages(OutFileStart)
154 Возвращает true
```

<a id="sym-1551507"></a>

## FOggVorbisEncoder::EncodeChunk

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 157 · function

```
bool FOggVorbisEncoder::EncodeChunk(const TArray<float> & InAudio,TArray<uint8> & OutBytes)
```

AST · строки 157–195

```
159 Вызывает check(InAudio.Num() <= 1024)
160 Вызывает check(PrivateState != nullptr)
163 Объявляет — const int32 NumFrames = InAudio.Num() / NumChannels;
164 Объявляет — float** AnalysisBuffer = vorbis_analysis_buffer(&PrivateState->DspState, NumFrames);
167 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
169   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
171     Записывает в AnalysisBuffer[ChannelIndex][FrameIndex] значение InAudio[FrameIndex * NumChannels + ChannelIndex]
175 Вызывает vorbis_analysis_wrote(&PrivateState->DspState, NumFrames)
178 Цикл с условием — while (vorbis_analysis_blockout(&PrivateState->DspState, &PrivateState->CurrentBlock) == 1)
181   Вызывает vorbis_analysis(&PrivateState->CurrentBlock, NULL)
183   Вызывает vorbis_bitrate_addblock(&PrivateState->CurrentBlock)
187   Цикл с условием — while (vorbis_bitrate_flushpacket(&PrivateState->DspState, &PrivateState->CurrentPacket))
189     Вызывает PrivateState->PushPacket(PrivateState->CurrentPacket)
190     Вызывает PrivateState->PopPages(OutBytes)
194 Возвращает true
```

<a id="sym-1551508"></a>

## FOggVorbisEncoder::EndFile

Source/Runtime/SignalProcessing/Private/OggVorbisEncoder.cpp, строка 197 · function

```
bool FOggVorbisEncoder::EndFile(TArray<uint8> & OutBytes)
```

AST · строки 197–212

```
199 Вызывает check(PrivateState != nullptr)
202 Вызывает PrivateState->FlushPages(OutBytes)
205 Вызывает vorbis_analysis_wrote(&PrivateState->DspState, 0)
208 Операция — delete PrivateState
209 Записывает в PrivateState значение nullptr
211 Возвращает true
```

<a id="sym-1551509"></a>

## EnsureIsLittleEndian

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void EnsureIsLittleEndian(T & InValue)
```

AST · строки 14–21

```
16 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
18   Вызывает ensureAlwaysMsgf(false, TEXT("Implement EnsureIsLittleEndian to allow Opus Encoding on big endian platforms"))
```

<a id="sym-1551510"></a>

## GenerateHeaderPacket

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 46 · function

```
TArray<uint8> GenerateHeaderPacket(const int32 NumChannels,uint32 SampleRate)
```

AST · строки 46–90

```
49 Вызывает check(NumChannels <= 8)
50 Операция — static_assert((PreskipDuration * 48000.0f) > 0 && (PreskipDuration * 48000.0f) < TNumericLimits<uint16>::Max(), "PreskipDuration is beyond what we can fit in the header.");
52 Объявляет — TArray<uint8> Data;
55 Объявляет — uint8 MagicNumber[8] = { 0x4F, 0x70, 0x75, 0x73, 0x48, 0x65, 0x61, 0x64 };
56 Вызывает Data.Append(MagicNumber, 8)
58 Объявляет — uint8 Version = 0x01;
59 Вызывает Data.Append(&Version, sizeof(uint8))
61 Объявляет — uint8 ChannelCount = static_cast<uint8>(NumChannels);
62 Вызывает Data.Append(&ChannelCount, sizeof(uint8))
64 Объявляет — uint16 Preskip = static_cast<uint16>(FMath::FloorToInt(PreskipDuration * 48000.0f));
65 Вызывает EnsureIsLittleEndian(Preskip)
66 Вызывает Data.Append((uint8*) &Preskip, sizeof(uint16))
68 Вызывает EnsureIsLittleEndian(SampleRate)
69 Вызывает Data.Append((uint8*)&SampleRate, sizeof(uint32))
71 Объявляет — int16 OutputGain = 0;
72 Вызывает EnsureIsLittleEndian(OutputGain)
73 Вызывает Data.Append((uint8*)&OutputGain, sizeof(int16))
75 Объявляет — uint8 ChannelMapping = NumChannels - 1;
76 Вызывает Data.Append(&ChannelMapping, sizeof(uint8))
79 Объявляет — const ChannelLayout& Layout = ChannelLayouts[NumChannels - 1];
81 Объявляет — uint8 StreamCount = Layout.StreamCount;
82 Вызывает Data.Append(&StreamCount, sizeof(uint8))
84 Объявляет — uint8 CoupledCount = Layout.CoupledStreamCount;
85 Вызывает Data.Append(&CoupledCount, sizeof(uint8))
87 Вызывает Data.Append(Layout.Mapping, NumChannels)
89 Возвращает Data
```

<a id="sym-1551511"></a>

## GenerateCommentPacket

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 95 · function

```
TArray<uint8> GenerateCommentPacket()
```

AST · строки 95–111

```
97 Объявляет — TArray<uint8> Data;
100 Объявляет — uint8 MagicNumber[8] = { 0x4F, 0x70, 0x75, 0x73, 0x54, 0x61, 0x67, 0x73 };
101 Вызывает Data.Append(MagicNumber, 8)
104 Объявляет — uint8 VendorStringLength = 0;
105 Вызывает Data.Append(&VendorStringLength, sizeof(uint8))
107 Объявляет — uint8 CommentListLength = 0;
108 Вызывает Data.Append(&CommentListLength, sizeof(uint8))
110 Возвращает Data
```

<a id="sym-1551512"></a>

## FOpusEncoderPrivateState::FOpusEncoderPrivateState

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 120 · function

```
FOpusEncoderPrivateState::FOpusEncoderPrivateState(const FSoundQualityInfo & InInfo,bool bUseForVOIP)
```

AST · строки 120–159

```
122 Ветка препроцессора — #if PLATFORM_IOS
123   Вызывает checkf(false, TEXT("Opus encoding currently not supported on iOS."))
124   Ветка препроцессора — #else
125     Вызывает EncoderMemory.Reset()
126     Вызывает EncoderMemory.AddUninitialized(opus_encoder_get_size(InInfo.NumChannels))
127     Записывает в Encoder значение (OpusEncoder*) EncoderMemory.GetData()
128     Объявляет — const int32 Application = bUseForVOIP ? OPUS_APPLICATION_VOIP : OPUS_APPLICATION_AUDIO;
130     Объявляет — int32 Error = opus_encoder_init(Encoder, InInfo.SampleRate, InInfo.NumChannels, Application);
132     Если (Error == OPUS_OK)
137       Объявляет — const int32 UseVbr = 1;
138       Вызывает opus_encoder_ctl(Encoder, OPUS_SET_VBR(UseVbr))
141       Объявляет — const int32 UseCVbr = 0;
142       Вызывает opus_encoder_ctl(Encoder, OPUS_SET_VBR_CONSTRAINT(UseCVbr))
145       Объявляет — const int32 Complexity = FMath::Clamp(InInfo.Quality / 10, 0, 10);
146       Вызывает opus_encoder_ctl(Encoder, OPUS_SET_COMPLEXITY(Complexity))
149       Объявляет — const int32 InbandFEC = 0;
150       Вызывает opus_encoder_ctl(Encoder, OPUS_SET_INBAND_FEC(InbandFEC))
152     Иначе
154       Вызывает ensureAlwaysMsgf(false, TEXT("Error encountered initializing Opus."))
155       Записывает в Encoder значение nullptr
156       Вызывает EncoderMemory.Reset()
```

<a id="sym-1551513"></a>

## FOpusEncoderPrivateState::FOpusEncoderPrivateState

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 162 · function

```
FOpusEncoderPrivateState::FOpusEncoderPrivateState()
```

AST · строки 162–164

```
163 Пустое тело функции.
```

<a id="sym-1551514"></a>

## FOggEncapsulator::FOggEncapsulator

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 179 · function

```
FOggEncapsulator::FOggEncapsulator()
```

Передаёт управление ogg_stream_init с аргументами &StreamState, 0. Сам вызов записан как отдельная инструкция.

AST · строки 179–183

```
182 Вызывает ogg_stream_init(&StreamState, 0)
```

<a id="sym-1551515"></a>

## FOggEncapsulator::~FOggEncapsulator

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 185 · function

```
FOggEncapsulator::~FOggEncapsulator()
```

Передаёт управление ogg_stream_clear с аргументами &StreamState. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает ogg_stream_clear(&StreamState)
```

<a id="sym-1551516"></a>

## FOggEncapsulator::PushPacket

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 190 · function

```
void FOggEncapsulator::PushPacket(ogg_packet & InPacket)
```

AST · строки 190–194

```
192 Объявляет — int32 Result = ogg_stream_packetin(&StreamState, &InPacket);
193 Вызывает ensureAlwaysMsgf(Result == 0, TEXT("Pushing packet to the Ogg Stream failed. Make sure Ogg Stream was properly initialized."))
```

<a id="sym-1551517"></a>

## FOggEncapsulator::PopPages

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 197 · function

```
void FOggEncapsulator::PopPages(TArray<uint8> & DataToAppendTo)
```

AST · строки 197–216

```
200 Тело цикла — do
202   Объявляет — int32 BytesWritten = ogg_stream_pageout(&StreamState, &CurrentPage);
206   Если (BytesWritten == 0)
208     Выходит из ближайшего цикла или switch — break;
210   Иначе
212     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.header, CurrentPage.header_len)
213     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.body, CurrentPage.body_len)
200 Условие продолжения — (!ogg_page_eos(&CurrentPage))
```

<a id="sym-1551518"></a>

## FOggEncapsulator::FlushPages

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 220 · function

```
void FOggEncapsulator::FlushPages(TArray<uint8> & DataToAppendTo)
```

AST · строки 220–238

```
222 Цикл с условием — while (true)
225   Объявляет — int32 BytesPopped = ogg_stream_flush(&StreamState, &CurrentPage);
228   Если (!BytesPopped)
230     Завершает вызов без значения
232   Иначе
234     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.header, CurrentPage.header_len)
235     Вызывает DataToAppendTo.Append((uint8*)CurrentPage.body, CurrentPage.body_len)
```

<a id="sym-1551519"></a>

## FOpusEncoder::FOpusEncoder

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 241 · function

```
FOpusEncoder::FOpusEncoder(const FSoundQualityInfo & InInfo,int32 AverageBufferCallbackSize,EOpusFrameSizes InFrameSize,EOpusMode InMode)
```

AST · строки 241–259

```
242 Инициализирует — : Audio::IAudioEncoder(AverageBufferCallbackSize * 4, 65536) , LastValidFrameSize(0) , NumChannels(InInfo.NumChannels) , SampleRate(InInfo.SampleRate) , UncompressedFrameSize(GetNumSamplesForEncode(InFrameSize)) , PrivateOpusState(nullptr) , PrivateOggEncapsulator(nullptr)
250 Записывает в PrivateOpusState значение new FOpusEncoderPrivateState(InInfo, InMode == EOpusMode::VoiceStream)
252 Если (InMode == EOpusMode::File)
255   Записывает в PrivateOggEncapsulator значение new FOggEncapsulator()
258 Вызывает Init(InInfo)
```

<a id="sym-1551520"></a>

## FOpusEncoder::~FOpusEncoder

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 261 · function

```
FOpusEncoder::~FOpusEncoder()
```

AST · строки 261–274

```
263 Если (PrivateOpusState != nullptr)
265   Операция — delete PrivateOpusState
266   Записывает в PrivateOpusState значение nullptr
269 Если (PrivateOggEncapsulator != nullptr)
271   Операция — delete PrivateOggEncapsulator
272   Записывает в PrivateOggEncapsulator значение nullptr
```

<a id="sym-1551521"></a>

## FOpusEncoder::GetNumSamplesForEncode

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 276 · function

```
int32 FOpusEncoder::GetNumSamplesForEncode(EOpusFrameSizes InFrameSize) const
```

AST · строки 276–296

```
278 Выбор ветви — switch (InFrameSize)
280   Ветка EOpusFrameSizes::Min
281     Возвращает ((float)SampleRate) * 0.0025f * NumChannels
282   Ветка EOpusFrameSizes::Small
283     Возвращает ((float)SampleRate) * 0.005f * NumChannels
284   Ветка EOpusFrameSizes::MediumLow
285     Возвращает ((float)SampleRate) * 0.01f * NumChannels
286   Ветка EOpusFrameSizes::MediumHigh
287     Возвращает ((float)SampleRate) * 0.02f * NumChannels
288   Ветка EOpusFrameSizes::High
289     Возвращает ((float)SampleRate) * 0.04f * NumChannels
290   Ветка EOpusFrameSizes::Max
291     Возвращает ((float)SampleRate) * 0.06f * NumChannels
292   Ветка default
293     Вызывает checkf(false, TEXT("Invalid frame size!"))
294     Возвращает 0
```

<a id="sym-1551522"></a>

## FOpusEncoder::GetNumSamplesForPreskip

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 298 · function

```
int32 FOpusEncoder::GetNumSamplesForPreskip()
```

AST · строки 298–301

```
300 Возвращает FMath::FloorToInt(((float)SampleRate) * PreskipDuration) * NumChannels
```

<a id="sym-1551523"></a>

## FOpusEncoder::GetCompressedPacketSize

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 303 · function

```
int32 FOpusEncoder::GetCompressedPacketSize() const
```

AST · строки 303–307

```
306 Возвращает LastValidFrameSize
```

<a id="sym-1551524"></a>

## FOpusEncoder::SamplesRequiredPerEncode

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 309 · function

```
int64 FOpusEncoder::SamplesRequiredPerEncode() const
```

AST · строки 309–312

```
311 Возвращает UncompressedFrameSize
```

<a id="sym-1551525"></a>

## FOpusEncoder::StartFile

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 314 · function

```
bool FOpusEncoder::StartFile(const FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutFileStart)
```

AST · строки 314–356

```
317 Если (PrivateOggEncapsulator != nullptr)
320   Объявляет — ogg_packet HeaderPacket;
321   Объявляет — TArray<uint8> PacketData = GenerateHeaderPacket(InQualityInfo.NumChannels, InQualityInfo.SampleRate);
322   Записывает в HeaderPacket.packet значение PacketData.GetData()
323   Записывает в HeaderPacket.bytes значение PacketData.Num()
324   Записывает в HeaderPacket.b_o_s значение 1
325   Записывает в HeaderPacket.e_o_s значение 0
326   Записывает в HeaderPacket.granulepos значение 0
327   Записывает в HeaderPacket.packetno значение PacketIndex
328   Операция — PacketIndex++
330   Вызывает PrivateOggEncapsulator->PushPacket(HeaderPacket)
333   Объявляет — ogg_packet CommentHeaderPacket;
334   Записывает в PacketData значение GenerateCommentPacket()
335   Записывает в CommentHeaderPacket.packet значение PacketData.GetData()
336   Записывает в CommentHeaderPacket.bytes значение PacketData.Num()
337   Записывает в CommentHeaderPacket.b_o_s значение 0
338   Записывает в CommentHeaderPacket.e_o_s значение 0
339   Записывает в CommentHeaderPacket.granulepos значение 0
340   Записывает в CommentHeaderPacket.packetno значение PacketIndex
341   Операция — PacketIndex++
343   Вызывает PrivateOggEncapsulator->PushPacket(CommentHeaderPacket)
346   Вызывает PrivateOggEncapsulator->FlushPages(OutFileStart)
349   Объявляет — TArray<float> Zeros;
350   Вызывает Zeros.AddZeroed(GetNumSamplesForPreskip())
351   Вызывает PushAudio(Zeros.GetData(), Zeros.Num())
355 Возвращает true
```

<a id="sym-1551526"></a>

## FOpusEncoder::EncodeChunk

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 358 · function

```
bool FOpusEncoder::EncodeChunk(const TArray<float> & InAudio,TArray<uint8> & OutBytes)
```

AST · строки 358–425

```
360 Ветка препроцессора — #if PLATFORM_IOS
362   Возвращает false
363   Ветка препроцессора — #else
364     Вызывает check(UncompressedFrameSize == InAudio.Num())
366     Объявляет — const int32 NumFrames = InAudio.Num() / NumChannels;
371     Вызывает OutBytes.Reset()
372     Вызывает OutBytes.AddUninitialized(InAudio.Num() * sizeof(float))
374     Объявляет — int32 CompressedSize = opus_encode_float(PrivateOpusState->Encoder, InAudio.GetData(), NumFrames, OutBytes.GetData(), OutBytes.Num());
376     Если (CompressedSize < 0)
380       Объявляет — const char* ErrorStr = opus_strerror(CompressedSize);
381       Вызывает ensureAlwaysMsgf(false, TEXT("Failed to encode Opus: error %d: %s"), CompressedSize, ANSI_TO_TCHAR(ErrorStr))
383       Вызывает OutBytes.Reset()
384       Возвращает false
386     Иначе
386       Если (PrivateOggEncapsulator == nullptr)
389         Вызывает check(CompressedSize < OutBytes.Num())
390         Вызывает check(CompressedSize != 0)
393         Вызывает OutBytes.SetNum(CompressedSize, EAllowShrinking::No)
394         Записывает в LastValidFrameSize значение CompressedSize
395         Возвращает true
397       Иначе
399         Вызывает OutBytes.SetNum(CompressedSize, EAllowShrinking::No)
400         Записывает в LastValidFrameSize значение CompressedSize
404         Объявляет — ogg_packet& Packet = PrivateOggEncapsulator->CurrentPacket;
405         Записывает в Packet.packet значение OutBytes.GetData()
406         Записывает в Packet.bytes значение OutBytes.Num()
407         Записывает в Packet.b_o_s значение 0
408         Записывает в Packet.e_o_s значение 0
409         Записывает в Packet.granulepos значение GranulePos
410         Записывает в Packet.packetno значение PacketIndex
413         Вызывает PrivateOggEncapsulator->PushPacket(Packet)
416         Вызывает OutBytes.Reset()
417         Вызывает PrivateOggEncapsulator->PopPages(OutBytes)
419         Обновляет GranulePos операцией += с NumFrames
420         Операция — PacketIndex++
422         Возвращает true
```

<a id="sym-1551527"></a>

## FOpusEncoder::EndFile

Source/Runtime/SignalProcessing/Private/OpusEncoder.cpp, строка 427 · function

```
bool FOpusEncoder::EndFile(TArray<uint8> & OutBytes)
```

AST · строки 427–448

```
429 Если (PrivateOggEncapsulator)
432   Объявляет — ogg_packet& Packet = PrivateOggEncapsulator->CurrentPacket;
433   Записывает в Packet.packet значение nullptr
434   Записывает в Packet.bytes значение 0
435   Записывает в Packet.b_o_s значение 0
436   Записывает в Packet.e_o_s значение 1
437   Записывает в Packet.granulepos значение GranulePos
438   Записывает в Packet.packetno значение PacketIndex
440   Вызывает PrivateOggEncapsulator->PopPages(OutBytes)
443   Операция — delete PrivateOggEncapsulator
444   Записывает в PrivateOggEncapsulator значение nullptr
447 Возвращает true
```

<a id="sym-1551528"></a>

## Audio::IOscBase::IOscBase

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 8 · function

```
Audio::IOscBase::IOscBase()
```

AST · строки 8–26

```
9 Инициализирует — : VoiceId(0) , SampleRate(44100.0f) , Nyquist(0.5f * SampleRate) , Freq(440.0f) , BaseFreq(1.0f) , Gain(1.0f) , ExternalGainMod(1.0f) , Phase(0.0f) , PhaseInc(0.0f) , PulseWidthBase(0.5f) , PulseWidthMod(0.0f) , PulseWidth(0.0f) , ModMatrix(nullptr) , FollowerOsc(nullptr) , bIsPlaying(false) , bChanged(false)
25 Пустое тело функции.
```

<a id="sym-1551529"></a>

## Audio::IOscBase::IOscBase

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 28 · prototype

```
Audio::IOscBase::IOscBase(const IOscBase &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1551530"></a>

## Audio::IOscBase::~IOscBase

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 29 · prototype

```
Audio::IOscBase::~IOscBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1551531"></a>

## Audio::IOscBase::Init

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 31 · function

```
void Audio::IOscBase::Init(const float InSampleRate,const int32 InVoiceId,FModulationMatrix * InMatrix,const int32 ModMatrixStage)
```

AST · строки 31–56

```
33 Записывает в VoiceId значение InVoiceId
34 Вызывает SetSampleRate(InSampleRate)
36 Записывает в bChanged значение true
39 Записывает в ModMatrix значение InMatrix
40 Если (ModMatrix)
42   Записывает в ModFrequencyDest значение ModMatrix->CreatePatchDestination(VoiceId, ModMatrixStage, 50.0f)
43   Записывает в ModPulseWidthDest значение ModMatrix->CreatePatchDestination(VoiceId, ModMatrixStage, 1.0f)
44   Записывает в ModGainDest значение ModMatrix->CreatePatchDestination(VoiceId, ModMatrixStage, 1.0f)
45   Записывает в ModAddDest значение ModMatrix->CreatePatchDestination(VoiceId, ModMatrixStage, 50.0f)
46   Записывает в ModScaleDest значение ModMatrix->CreatePatchDestination(VoiceId, ModMatrixStage, 1.0f)
48   Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
49     Записывает в ModFrequencyDest.Name значение TEXT("ModFrequencyDest")
50     Записывает в ModPulseWidthDest.Name значение TEXT("ModPulseWidthDest")
51     Записывает в ModGainDest.Name значение TEXT("ModGainDest")
52     Записывает в ModAddDest.Name значение TEXT("ModAddDest")
53     Записывает в ModScaleDest.Name значение TEXT("ModScaleDest")
```

<a id="sym-1551532"></a>

## Audio::IOscBase::SetFrequency

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 58 · function

```
void Audio::IOscBase::SetFrequency(const float InFreqBase)
```

AST · строки 58–65

```
60 Если (InFreqBase != BaseFreq)
62   Записывает в BaseFreq значение InFreqBase
63   Записывает в bChanged значение true
```

<a id="sym-1551533"></a>

## Audio::IOscBase::SetFrequencyMod

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 67 · function

```
void Audio::IOscBase::SetFrequencyMod(const float InFreqMod)
```

AST · строки 67–74

```
69 Если (InFreqMod != FreqData.ExternalMod)
71   Записывает в FreqData.ExternalMod значение InFreqMod
72   Записывает в bChanged значение true
```

<a id="sym-1551534"></a>

## Audio::IOscBase::SetNote

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 76 · function

```
void Audio::IOscBase::SetNote(const float InNote)
```

AST · строки 76–80

```
78 Объявляет — const float MidiFreq = GetFrequencyFromMidi(InNote);
79 Вызывает SetFrequency(MidiFreq)
```

<a id="sym-1551535"></a>

## Audio::IOscBase::SetCents

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 82 · function

```
void Audio::IOscBase::SetCents(const float InCents)
```

AST · строки 82–89

```
84 Если (FreqData.Cents != InCents)
86   Записывает в FreqData.Cents значение InCents
87   Записывает в bChanged значение true
```

<a id="sym-1551536"></a>

## Audio::IOscBase::SetOctave

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 91 · function

```
void Audio::IOscBase::SetOctave(const float InOctave)
```

AST · строки 91–98

```
93 Если (FreqData.Octave != InOctave)
95   Записывает в FreqData.Octave значение InOctave
96   Записывает в bChanged значение true
```

<a id="sym-1551537"></a>

## Audio::IOscBase::SetSampleRate

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 100 · function

```
void Audio::IOscBase::SetSampleRate(const float InSampleRate)
```

AST · строки 100–109

```
102 Если (InSampleRate != SampleRate)
104   Записывает в SampleRate значение InSampleRate
105   Записывает в Nyquist значение 0.5f * SampleRate
107   Записывает в bChanged значение true
```

<a id="sym-1551538"></a>

## Audio::IOscBase::SetSemitones

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 111 · function

```
void Audio::IOscBase::SetSemitones(const float InSemiTone)
```

AST · строки 111–118

```
113 Если (FreqData.Semitones != InSemiTone)
115   Записывает в FreqData.Semitones значение InSemiTone
116   Записывает в bChanged значение true
```

<a id="sym-1551539"></a>

## Audio::IOscBase::SetDetune

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 120 · function

```
void Audio::IOscBase::SetDetune(const float InDetune)
```

AST · строки 120–127

```
122 Если (FreqData.Detune != InDetune)
124   Записывает в FreqData.Detune значение InDetune
125   Записывает в bChanged значение true
```

<a id="sym-1551540"></a>

## Audio::IOscBase::SetPitchBend

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 129 · function

```
void Audio::IOscBase::SetPitchBend(const float InPitchBend)
```

AST · строки 129–136

```
131 Если (FreqData.PitchBend != InPitchBend)
133   Записывает в FreqData.PitchBend значение InPitchBend
134   Записывает в bChanged значение true
```

<a id="sym-1551541"></a>

## Audio::IOscBase::SetFreqScale

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 138 · function

```
void Audio::IOscBase::SetFreqScale(const float InFreqScale)
```

AST · строки 138–145

```
140 Если (FreqData.Scale != InFreqScale)
142   Записывает в FreqData.Scale значение InFreqScale
143   Записывает в bChanged значение true
```

<a id="sym-1551542"></a>

## Audio::IOscBase::Update

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 147 · function

```
void Audio::IOscBase::Update()
```

AST · строки 147–172

```
151 Если (ModMatrix)
153   Обновляет bChanged операцией |= с ModMatrix->GetDestinationValue(VoiceId, ModFrequencyDest, FreqData.Mod)
154   Обновляет bChanged операцией |= с ModMatrix->GetDestinationValue(VoiceId, ModPulseWidthDest, PulseWidthMod)
157 Если (bChanged)
159   Записывает в bChanged значение false
161   Объявляет — float FreqModSum = FreqData.Mod + FreqData.ExternalMod + FreqData.Detune + FreqData.PitchBend + 12.0f * FreqData.Octave + FreqData.Semitones + 0.01f * FreqData.Cents;
162   Объявляет — float PulseWidthSum = PulseWidthBase + PulseWidthMod;
164   Записывает в PulseWidth значение FMath::Clamp(PulseWidthSum, 0.02f, 0.98f)
165   Записывает в Freq значение BaseFreq * FreqData.Scale * GetFrequencyMultiplier(FreqModSum)
166   Записывает в Freq значение FMath::Clamp(Freq, -Nyquist, Nyquist)
169   Записывает в PhaseInc значение Freq / SampleRate
```

<a id="sym-1551543"></a>

## Audio::IOscBase::SetPulseWidth

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 174 · function

```
void Audio::IOscBase::SetPulseWidth(const float InPulseWidth)
```

AST · строки 174–181

```
176 Если (InPulseWidth != PulseWidthBase)
178   Записывает в PulseWidthBase значение FMath::Clamp(InPulseWidth, 0.0f, 1.0f)
179   Записывает в bChanged значение true
```

<a id="sym-1551544"></a>

## Audio::IOscBase::ResetPhase

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 183 · function

```
void Audio::IOscBase::ResetPhase()
```

Выполняет присваивание Phase из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в Phase значение 0.0f
```

<a id="sym-1551545"></a>

## Audio::IOscBase::SetSlaveOsc

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 188 · function

```
void Audio::IOscBase::SetSlaveOsc(IOscBase * InSlaveOsc)
```

Выполняет присваивание FollowerOsc из InSlaveOsc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 188–191

```
190 Записывает в FollowerOsc значение InSlaveOsc
```

<a id="sym-1551546"></a>

## Audio::IOscBase::SetFollowerOsc

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 193 · function

```
void Audio::IOscBase::SetFollowerOsc(IOscBase * InFollowerOsc)
```

Выполняет присваивание FollowerOsc из InFollowerOsc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в FollowerOsc значение InFollowerOsc
```

<a id="sym-1551547"></a>

## Audio::IOscBase::Reset

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 198 · function

```
void Audio::IOscBase::Reset()
```

AST · строки 198–208

```
200 Записывает в Phase значение 0.0f
201 Записывает в ExternalGainMod значение 1.0f
202 Записывает в PulseWidthMod значение 0.0f
203 Записывает в FreqData.PitchBend значение 0.0f
204 Записывает в FreqData.Mod значение 0.0f
205 Записывает в FreqData.ExternalMod значение 0.0f
206 Записывает в FreqData.Detune значение 0.0f
207 Записывает в bChanged значение true
```

<a id="sym-1551548"></a>

## Audio::FOsc::FOsc

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 210 · function

```
Audio::FOsc::FOsc()
```

AST · строки 210–216

```
211 Инициализирует — : TriangleSign(-1.0f) , DPW_z1(0.0f) , PulseWidthLerped(0.5f) , OscType(EOsc::Sine)
215 Пустое тело функции.
```

<a id="sym-1551549"></a>

## Audio::FOsc::~FOsc

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 218 · function

```
Audio::FOsc::~FOsc()
```

AST · строки 218–220

```
219 Пустое тело функции.
```

<a id="sym-1551550"></a>

## Audio::FOsc::Start

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 222 · function

```
void Audio::FOsc::Start()
```

AST · строки 222–227

```
224 Вызывает Reset()
225 Записывает в bIsPlaying значение true
226 Вызывает Update()
```

<a id="sym-1551551"></a>

## Audio::FOsc::Stop

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 229 · function

```
void Audio::FOsc::Stop()
```

Выполняет присваивание bIsPlaying из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в bIsPlaying значение false
```

<a id="sym-1551552"></a>

## Audio::FOsc::Reset

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 234 · function

```
void Audio::FOsc::Reset()
```

AST · строки 234–246

```
236 Вызывает IOscBase::Reset()
239 Если (OscType == EOsc::Saw || OscType == EOsc::Triangle)
241   Записывает в Phase значение 0.5f
244 Записывает в TriangleSign значение -1.0f
245 Записывает в DPW_z1 значение 0.0f
```

<a id="sym-1551553"></a>

## Audio::FOsc::Update

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 248 · function

```
void Audio::FOsc::Update()
```

AST · строки 248–253

```
250 Вызывает IOscBase::Update()
252 Записывает в PulseWidthLerped значение PulseWidth
```

<a id="sym-1551554"></a>

## Audio::FOsc::Generate

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 255 · function

```
float Audio::FOsc::Generate(float * AuxOutput)
```

AST · строки 255–354

```
257 Если (!bIsPlaying)
259   Возвращает 0.0f
262 Объявляет — float Output = 0.0f;
263 Объявляет — const bool bWrapped = WrapPhase();
265 Выбор ветви — switch (OscType)
267   Ветка EOsc::Sine
269     Объявляет — const float Radians = 2.0f * Phase * PI - PI;
270     Записывает в Output значение FastSin3(-1.0f * Radians)
272     Выходит из ближайшего цикла или switch — break;
274   Ветка EOsc::Saw
277     Объявляет — static const float A = FastTanh(1.5f);
278     Записывает в Output значение GetBipolar(Phase)
279     Записывает в Output значение FastTanh(1.5f * Output) / A
280     Обновляет Output операцией += с PolySmooth(Phase, PhaseInc)
282     Выходит из ближайшего цикла или switch — break;
284   Ветка EOsc::Square
287     Объявляет — float SquareSaw1 = GetBipolar(Phase);
288     Обновляет SquareSaw1 операцией += с PolySmooth(Phase, PhaseInc)
290     Объявляет — float CurrentPulseWidth = PulseWidthLerped.GetNextValue();
293     Объявляет — float NewPhase = 0.0f;
294     Если (PhaseInc > 0.0f)
296       Записывает в NewPhase значение Phase + CurrentPulseWidth
297       Если (NewPhase >= 1.0f)
299         Обновляет NewPhase операцией -= с 1.0f
302     Иначе
304       Записывает в NewPhase значение Phase - CurrentPulseWidth
305       Если (NewPhase <= 0.0f)
307         Обновляет NewPhase операцией += с 1.0f
311     Объявляет — float SquareSaw2 = GetBipolar(NewPhase);
312     Обновляет SquareSaw2 операцией += с PolySmooth(NewPhase, PhaseInc)
318     Возвращает SquareSaw1 - SquareSaw2 + 2.0f * (CurrentPulseWidth - 0.5f)
321   Ветка EOsc::Triangle
325     Если (bWrapped)
328       Обновляет TriangleSign операцией *= с -1.0f
332     Объявляет — const float Saw = GetBipolar(Phase);
333     Объявляет — const float SawSquaredInvMod = (1.0f - Saw * Saw) * TriangleSign;
336     Объявляет — const float Differentiated = SawSquaredInvMod - DPW_z1;
337     Записывает в DPW_z1 значение SawSquaredInvMod
338     Записывает в Output значение Differentiated * SampleRate / (4.0f*Freq*(1.0f - PhaseInc))
340     Вызывает UpdatePhase()
342     Выходит из ближайшего цикла или switch — break;
344   Ветка EOsc::Noise
345     Записывает в Output значение Noise.Generate()
346     Выходит из ближайшего цикла или switch — break;
350 Вызывает UpdatePhase()
353 Возвращает Output * Gain * ExternalGainMod
```

<a id="sym-1551555"></a>

## Audio::FOsc::PolySmooth

Source/Runtime/SignalProcessing/Private/Osc.cpp, строка 356 · function

```
float Audio::FOsc::PolySmooth(const float InPhase,const float InPhaseInc)
```

AST · строки 356–379

```
362 Объявляет — float Output = 0.0f;
365 Если (InPhase > 1.0f - InPhaseInc)
367   Объявляет — const float Dist = (InPhase - 1.0f) / InPhaseInc;
368   Записывает в Output значение -Dist*Dist - 2.0f * Dist - 1.0f
371 Иначе
371   Если (InPhase < InPhaseInc)
374     Объявляет — const float Dist = InPhase / InPhaseInc;
375     Записывает в Output значение Dist*Dist - 2.0f * Dist + 1.0f
378 Возвращает Output
```

<a id="sym-1551556"></a>

## Audio::PerlinValueNoise1D

Source/Runtime/SignalProcessing/Private/PerlinNoise.cpp, строка 8 · function

```
float Audio::PerlinValueNoise1D(const float InX,const int32 InNumOctaves)
```

AST · строки 8–25

```
10 Вызывает check(InNumOctaves > 0)
12 Объявляет — float Frequency = 1.f;
13 Объявляет — float NoiseSum = 0.f;
14 Объявляет — float NormalizeRange = 0;
17 Цикл — for (int32 Octave = 0; Octave < InNumOctaves; Octave++, Frequency *= 2.f)
19   Объявляет — const float FreqReciprocal = 1.f / Frequency;
20   Обновляет NoiseSum операцией += с (FMath::PerlinNoise1D(InX * Frequency) * FreqReciprocal)
21   Обновляет NormalizeRange операцией += с FreqReciprocal
24 Возвращает NoiseSum / NormalizeRange
```

<a id="sym-1551557"></a>

## Audio::PerlinValueNoise1DBuffer

Source/Runtime/SignalProcessing/Private/PerlinNoise.cpp, строка 27 · function

```
void Audio::PerlinValueNoise1DBuffer(TArrayView<const float> InXBuffer,const float InOffset,const int32 InNumOctaves,TArrayView<float> OutNoiseBuffer)
```

AST с фрагментами · строки 27–40

```
29 Объявляет — float* OutNoisePtr = OutNoiseBuffer.GetData();
30 Объявляет — const float* XPtr = InXBuffer.GetData();
31 Объявляет — int32 Size = OutNoiseBuffer.Num();
33 Вызывает check(InXBuffer.Num() <= Size)
35 Цикл — for (int32 i = 0; i < Size; ++i)
37   Объявляет — const float X = *XPtr++;
38   Записывает в *OutNoisePtr++ значение PerlinValueNoise1D(X + InOffset, InNumOctaves)
```

<a id="sym-1551558"></a>

## Audio::FPhaser::FPhaser

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 7 · function

```
Audio::FPhaser::FPhaser()
```

AST · строки 7–17

```
8 Инициализирует — : ControlSampleCount(0) , ControlRate(256) , Frequency(0.2f) , WetLevel(0.4f) , Feedback(0.2f) , LFOType(ELFO::Sine) , NumChannels(0) , bIsBiquadPhase(true)
16 Пустое тело функции.
```

<a id="sym-1551559"></a>

## Audio::FPhaser::~FPhaser

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 19 · function

```
Audio::FPhaser::~FPhaser()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-1551560"></a>

## Audio::FPhaser::Init

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 24 · function

```
void Audio::FPhaser::Init(const float SampleRate,const int32 InNumChannels)
```

AST · строки 24–70

```
26 Вызывает check(NumChannels <= MaxNumChannels)
27 Записывает в NumChannels значение InNumChannels
30 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
32   Цикл — for (int32 ApfIndex = 0; ApfIndex < NumApfs; ++ApfIndex)
34     Вызывает APFs[Channel][ApfIndex].Init(SampleRate, 1, EBiquadFilter::AllPass)
38 Объявляет — const float ControlSampleRate = SampleRate / ControlRate;
40 Вызывает LFO.Init(ControlSampleRate)
41 Вызывает LFO.SetFrequency(Frequency)
42 Вызывает LFO.SetType(LFOType)
43 Вызывает LFO.Update()
44 Вызывает LFO.Start()
48 Объявляет — const float SampleRateRatio = SampleRate / 48000.0f;
49 Записывает в APFFrequencyRanges[0].X значение 16.0f * SampleRateRatio
50 Записывает в APFFrequencyRanges[0].Y значение 1600.0f * SampleRateRatio
52 Записывает в APFFrequencyRanges[1].X значение 33.0f * SampleRateRatio
53 Записывает в APFFrequencyRanges[1].Y значение 3300.0f * SampleRateRatio
55 Записывает в APFFrequencyRanges[2].X значение 48.0f * SampleRateRatio
56 Записывает в APFFrequencyRanges[2].Y значение 4800.0f * SampleRateRatio
58 Записывает в APFFrequencyRanges[3].X значение 98.0f * SampleRateRatio
59 Записывает в APFFrequencyRanges[3].Y значение 9800.0f * SampleRateRatio
61 Записывает в APFFrequencyRanges[4].X значение 160.0f * SampleRateRatio
62 Записывает в APFFrequencyRanges[4].Y значение 16000.0f * SampleRateRatio
65 Записывает в APFFrequencyRanges[5].X значение 220.0f * SampleRateRatio
66 Записывает в APFFrequencyRanges[5].Y значение 22000.0f * SampleRateRatio
68 Записывает в FeedbackFrame[0] значение 0.0f
69 Записывает в FeedbackFrame[1] значение 0.0f
```

<a id="sym-1551561"></a>

## Audio::FPhaser::SetFrequency

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 72 · function

```
void Audio::FPhaser::SetFrequency(const float InFreqHz)
```

AST · строки 72–80

```
74 Если (InFreqHz != Frequency)
76   Записывает в Frequency значение FMath::Max(InFreqHz, SMALL_NUMBER)
77   Вызывает LFO.SetFrequency(Frequency)
78   Вызывает LFO.Update()
```

<a id="sym-1551562"></a>

## Audio::FPhaser::SetWetLevel

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 82 · function

```
void Audio::FPhaser::SetWetLevel(const float InWetLevel)
```

AST · строки 82–88

```
84 Если (InWetLevel != WetLevel)
86   Записывает в WetLevel значение FMath::Clamp(InWetLevel, 0.0f, 1.0f)
```

<a id="sym-1551563"></a>

## Audio::FPhaser::SetFeedback

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 90 · function

```
void Audio::FPhaser::SetFeedback(const float InFeedback)
```

AST · строки 90–96

```
92 Если (Feedback != InFeedback)
94   Записывает в Feedback значение FMath::Clamp(InFeedback, 0.0f, 1.0f)
```

<a id="sym-1551564"></a>

## Audio::FPhaser::SetLFOType

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 98 · function

```
void Audio::FPhaser::SetLFOType(const ELFO::Type InLFOType)
```

AST · строки 98–106

```
100 Если (InLFOType != LFOType)
102   Записывает в LFOType значение InLFOType
103   Вызывает LFO.SetType(LFOType)
104   Вызывает LFO.Update()
```

<a id="sym-1551565"></a>

## Audio::FPhaser::SetQuadPhase

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 108 · function

```
void Audio::FPhaser::SetQuadPhase(const bool bInQuadPhase)
```

Выполняет присваивание bIsBiquadPhase из bInQuadPhase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bIsBiquadPhase значение bInQuadPhase
```

<a id="sym-1551566"></a>

## Audio::FPhaser::ComputeNewCoefficients

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 113 · function

```
void Audio::FPhaser::ComputeNewCoefficients(const int32 ChannelIndex,const float LFOValue)
```

AST · строки 113–126

```
115 Цикл — for (int32 APFIndex = 0; APFIndex < NumApfs; ++APFIndex)
118   Объявляет — FBiquadFilter& BiquadFilter = APFs[ChannelIndex][APFIndex];
121   Объявляет — FVector2D& FreqRange = APFFrequencyRanges[APFIndex];
123   Объявляет — const float NewFrequencyCutoff = FMath::Lerp(FreqRange.X, FreqRange.Y, LFOValue);
124   Вызывает BiquadFilter.SetFrequency(NewFrequencyCutoff)
```

<a id="sym-1551567"></a>

## Audio::FPhaser::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 128 · function

```
void Audio::FPhaser::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 128–169

```
130 Записывает в ControlSampleCount значение ControlSampleCount & (ControlRate - 1)
131 Если (ControlSampleCount == 0)
133   Объявляет — float LFOQuadOutput = 0.0f;
134   Объявляет — float LFOOutput = LFO.Generate(&LFOQuadOutput);
137   Записывает в LFOOutput значение Audio::GetUnipolar(LFOOutput)
138   Записывает в LFOOutput значение FMath::Clamp(LFOOutput, 0.0f, 1.0f)
141   Вызывает ComputeNewCoefficients(0, LFOOutput)
142   Вызывает ComputeNewCoefficients(1, bIsBiquadPhase ? GetUnipolar(LFOQuadOutput) : LFOOutput)
145 Операция — ++ControlSampleCount
147 Объявляет — float InputAudioFrame[2];
149 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
151   Записывает в InputAudioFrame[Channel] значение InFrame[Channel] + FeedbackFrame[Channel] * Feedback
153   Объявляет — float InSample = InputAudioFrame[Channel];
154   Объявляет — float OutSample = 0.0f;
157   Цикл — for (int32 ApfIndex = 0; ApfIndex < NumApfs; ++ApfIndex)
159     Вызывает APFs[Channel][ApfIndex].ProcessAudioFrame(&InSample, &OutSample)
160     Записывает в InSample значение OutSample
164   Записывает в FeedbackFrame[Channel] значение OutSample
167   Записывает в OutFrame[Channel] значение WetLevel * OutSample + (1.0f - WetLevel) * InFrame[Channel]
```

<a id="sym-1551568"></a>

## Audio::FPhaser::ProcessAudio

Source/Runtime/SignalProcessing/Private/Phaser.cpp, строка 171 · function

```
void Audio::FPhaser::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

AST · строки 171–177

```
173 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
175   Вызывает ProcessAudioFrame(&InBuffer[SampleIndex], &OutBuffer[SampleIndex])
```

<a id="sym-1551569"></a>

## Audio::FReverbSettingsInternal::Init

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 20 · function

```
void Audio::FReverbSettingsInternal::Init(const int32 InSampleRate)
```

AST · строки 20–24

```
22 Записывает в SampleRate значение InSampleRate
23 Записывает в SampleRateRatio значение (float)SampleRate / PresetSampleRate
```

<a id="sym-1551570"></a>

## Audio::GetDelayMsec

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 27 · function

```
float Audio::GetDelayMsec(int32 InSamples)
```

AST · строки 27–31

```
29 Объявляет — const float RealSamples = (float)InSamples * FReverbSettingsInternal::SampleRateRatio;
30 Возвращает 1000.0f * RealSamples / FReverbSettingsInternal::SampleRate
```

<a id="sym-1551571"></a>

## Audio::FEarlyReflections::FEarlyReflections

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 38 · function

```
Audio::FEarlyReflections::FEarlyReflections()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1551572"></a>

## Audio::FEarlyReflections::~FEarlyReflections

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 42 · function

```
Audio::FEarlyReflections::~FEarlyReflections()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1551573"></a>

## Audio::FEarlyReflections::Init

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 46 · function

```
void Audio::FEarlyReflections::Init(const int32 InSampleRate)
```

AST · строки 46–76

```
48 Вызывает FReverbSettingsInternal::Init(InSampleRate)
50 Объявляет — const float SampleRate = (float)FReverbSettingsInternal::SampleRate;
51 Объявляет — const int32 DefaultDelayLength = (int32)(0.2f * SampleRate);
53 Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
55   Вызывает Data[Channel].PreDelay.Init(SampleRate, 1.0f)
57   Цикл — for (int32 i = 0; i < 4; ++i)
59     Вызывает Data[Channel].APF[i].Init(SampleRate, 0.2f)
61   Вызывает FMemory::Memzero(Data[Channel].DelayLineInputs, sizeof(float) * 4)
62   Вызывает FMemory::Memzero(Data[Channel].DelayLineOuputs, sizeof(float) * 4)
65 Вызывает Data[0].APF[0].SetDelayMsec(GetDelayMsec(5 * 142))
66 Вызывает Data[0].APF[1].SetDelayMsec(GetDelayMsec(5 * 107))
67 Вызывает Data[0].APF[2].SetDelayMsec(GetDelayMsec(5 * 379))
68 Вызывает Data[0].APF[3].SetDelayMsec(GetDelayMsec(5 * 277))
70 Вызывает Data[1].APF[0].SetDelayMsec(GetDelayMsec(5 * 279))
71 Вызывает Data[1].APF[1].SetDelayMsec(GetDelayMsec(5 * 137))
72 Вызывает Data[1].APF[2].SetDelayMsec(GetDelayMsec(5 * 213))
73 Вызывает Data[1].APF[3].SetDelayMsec(GetDelayMsec(5 * 327))
75 Вызывает ApplySettings()
```

<a id="sym-1551574"></a>

## Audio::FEarlyReflections::SetSettings

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 78 · function

```
void Audio::FEarlyReflections::SetSettings(const FEarlyReflectionsSettings & InSettings)
```

AST · строки 78–87

```
80 Записывает в Settings.Gain значение FMath::Clamp(InSettings.Gain, 0.0f, 0.9999f)
81 Записывает в Settings.PreDelayMsec значение FMath::Clamp(InSettings.PreDelayMsec, 0.0f, 1000.0f)
82 Записывает в Settings.Bandwidth значение FMath::Clamp(InSettings.Bandwidth, 0.0f, 0.99999f)
83 Записывает в Settings.Decay значение FMath::Clamp(InSettings.Decay, 0.0001f, 1.0f)
84 Записывает в Settings.Absorption значение FMath::Clamp(InSettings.Absorption, 0.0f, 0.99999f)
86 Вызывает ApplySettings()
```

<a id="sym-1551575"></a>

## Audio::FEarlyReflections::ApplySettings

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 89 · function

```
void Audio::FEarlyReflections::ApplySettings()
```

AST · строки 89–109

```
91 Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
93   Вызывает Data[Channel].PreDelay.SetDelayMsec(Settings.PreDelayMsec)
94   Вызывает Data[Channel].InputLPF.SetG(Settings.Bandwidth)
97 Вызывает Data[0].LPF[0].SetG(FMath::Min(Settings.Absorption + 0.1f, 0.9999f))
98 Вызывает Data[0].LPF[1].SetG(FMath::Min(Settings.Absorption - 0.12f, 0.9999f))
99 Вызывает Data[0].LPF[2].SetG(FMath::Min(Settings.Absorption + 0.08f, 0.9999f))
100 Вызывает Data[0].LPF[3].SetG(FMath::Min(Settings.Absorption - 0.07f, 0.9999f))
102 Вызывает Data[1].LPF[0].SetG(FMath::Min(Settings.Absorption + 0.17f, 0.999f))
103 Вызывает Data[1].LPF[1].SetG(FMath::Min(Settings.Absorption - 0.07f, 0.999f))
104 Вызывает Data[1].LPF[2].SetG(FMath::Min(Settings.Absorption + 0.05f, 0.999f))
105 Вызывает Data[1].LPF[3].SetG(FMath::Min(Settings.Absorption - 0.11f, 0.999f))
108 Записывает в MatrixScaleFactor значение (1.0f - Settings.Decay) * 0.707f
```

<a id="sym-1551576"></a>

## Audio::FEarlyReflections::ProcessDelayLine

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 111 · function

```
float Audio::FEarlyReflections::ProcessDelayLine(const float InSample,FDelayAPF & InAPF,FOnePoleLPF & InLPF)
```

AST · строки 111–116

```
113 Объявляет — float APFOut = InAPF.ProcessAudioSample(InSample);
114 Объявляет — float LPFOut = InLPF.ProcessAudioSample(APFOut);
115 Возвращает LPFOut
```

<a id="sym-1551577"></a>

## Audio::FEarlyReflections::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 118 · function

```
void Audio::FEarlyReflections::ProcessAudioFrame(const float * InBuffer,const int32 InChannels,float * OutBuffer,const int32 OutChannels)
```

AST · строки 118–156

```
121 Если (InChannels != 2 && OutChannels != 2)
123   Завершает вызов без значения
127 Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
129   Объявляет — float InputSample = InBuffer[Channel];
132   Объявляет — float PreDelayOut = Data[Channel].PreDelay.ProcessAudioSample(InputSample);
135   Обновляет PreDelayOut операцией *= с Settings.Bandwidth
137   Объявляет — float InputLPFOut = Data[Channel].InputLPF.ProcessAudioSample(PreDelayOut);
141   Записывает в Data[Channel].DelayLineInputs[0] значение 0.25f * InputLPFOut + MatrixScaleFactor * (-Data[Channel].DelayLineOuputs[1] + Data[Channel].DelayLineOuputs[2])
142   Записывает в Data[Channel].DelayLineInputs[1] значение 0.25f * InputLPFOut + MatrixScaleFactor * ( Data[Channel].DelayLineOuputs[0] + Data[Channel].DelayLineOuputs[3])
143   Записывает в Data[Channel].DelayLineInputs[2] значение 0.25f * InputLPFOut + MatrixScaleFactor * ( Data[Channel].DelayLineOuputs[0] - Data[Channel].DelayLineOuputs[3])
144   Записывает в Data[Channel].DelayLineInputs[3] значение 0.25f * InputLPFOut + MatrixScaleFactor * (-Data[Channel].DelayLineOuputs[1] - Data[Channel].DelayLineOuputs[2])
146   Записывает в OutBuffer[Channel] значение 0.0f
147   Цикл — for (int32 i = 0; i < 4; ++i)
149     Записывает в Data[Channel].DelayLineOuputs[i] значение ProcessDelayLine(Data[Channel].DelayLineInputs[i], Data[Channel].APF[i], Data[Channel].LPF[i])
150     Обновляет OutBuffer[Channel] операцией += с Data[Channel].DelayLineOuputs[i]
154   Записывает в OutBuffer[Channel] значение (1.0f - Settings.Gain) * InBuffer[Channel] + OutBuffer[Channel] * Settings.Gain
```

<a id="sym-1551578"></a>

## Audio::FPlateReverb::FPlateReverb

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 158 · function

```
Audio::FPlateReverb::FPlateReverb()
```

AST · строки 158–164

```
159 Инициализирует — : bEnableLateReflections(true) , bEnableEarlyReflections(true)
162 Вызывает FMemory::Memzero(LeftTaps, sizeof(float)*NumTaps)
163 Вызывает FMemory::Memzero(RightTaps, sizeof(float)*NumTaps)
```

<a id="sym-1551579"></a>

## Audio::FPlateReverb::~FPlateReverb

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 166 · function

```
Audio::FPlateReverb::~FPlateReverb()
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-1551580"></a>

## Audio::FPlateReverb::Init

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 170 · function

```
void Audio::FPlateReverb::Init(const int32 InSampleRate)
```

AST · строки 170–243

```
172 Вызывает FReverbSettingsInternal::Init(InSampleRate)
174 Вызывает EarlyReflections.Init(InSampleRate)
176 Объявляет — const float SampleRate = (float)FReverbSettingsInternal::SampleRate;
177 Вызывает PreDelay.Init(SampleRate, 2.0f)
179 Объявляет — const float DefaultDelayLength = 0.2f;
181 Вызывает APF1.Init(SampleRate, DefaultDelayLength)
182 Вызывает APF1.SetDelayMsec(GetDelayMsec(142))
184 Вызывает APF2.Init(SampleRate, DefaultDelayLength)
185 Вызывает APF2.SetDelayMsec(GetDelayMsec(107))
187 Вызывает APF3.Init(SampleRate, DefaultDelayLength)
188 Вызывает APF3.SetDelayMsec(GetDelayMsec(379))
190 Вызывает APF4.Init(SampleRate, DefaultDelayLength)
191 Вызывает APF4.SetDelayMsec(GetDelayMsec(277))
193 Если (!LFO.IsValid())
195   Записывает в LFO значение FWaveTableOsc::CreateWaveTable(EWaveTable::SineWaveTable)
197 Вызывает LFO->Init(SampleRate, 1.0f)
198 Вызывает LFO->SetScaleAdd(0.5f, 0.5f)
200 Вызывает LeftPlate.ModulatedAPF.Init(SampleRate, DefaultDelayLength)
201 Записывает в LeftPlate.ModulatedBaseDelayMsec значение GetDelayMsec(908)
202 Записывает в LeftPlate.ModulatedDeltaDelayMsec значение GetDelayMsec(16)
204 Вызывает LeftPlate.Delay1.Init(SampleRate, DefaultDelayLength)
205 Вызывает LeftPlate.Delay1.SetDelayMsec(GetDelayMsec(4217))
207 Вызывает LeftPlate.APF.Init(SampleRate, DefaultDelayLength)
208 Вызывает LeftPlate.APF.SetDelayMsec(GetDelayMsec(2656))
210 Вызывает LeftPlate.Delay2.Init(SampleRate, DefaultDelayLength)
211 Вызывает LeftPlate.Delay2.SetDelayMsec(GetDelayMsec(3136))
213 Вызывает RightPlate.ModulatedAPF.Init(SampleRate, DefaultDelayLength)
214 Записывает в RightPlate.ModulatedBaseDelayMsec значение GetDelayMsec(672)
215 Записывает в RightPlate.ModulatedDeltaDelayMsec значение GetDelayMsec(16)
217 Вызывает RightPlate.Delay1.Init(SampleRate, DefaultDelayLength)
218 Вызывает RightPlate.Delay1.SetDelayMsec(GetDelayMsec(4453))
220 Вызывает RightPlate.APF.Init(SampleRate, DefaultDelayLength)
221 Вызывает RightPlate.APF.SetDelayMsec(GetDelayMsec(1800))
223 Вызывает RightPlate.Delay2.Init(SampleRate, DefaultDelayLength)
224 Вызывает RightPlate.Delay2.SetDelayMsec(GetDelayMsec(3720))
226 Записывает в LeftTaps[0] значение GetDelayMsec(266)
227 Записывает в LeftTaps[1] значение GetDelayMsec(2974)
228 Записывает в LeftTaps[2] значение GetDelayMsec(1913)
229 Записывает в LeftTaps[3] значение GetDelayMsec(1996)
230 Записывает в LeftTaps[4] значение GetDelayMsec(1990)
231 Записывает в LeftTaps[5] значение GetDelayMsec(187)
232 Записывает в LeftTaps[6] значение GetDelayMsec(1066)
234 Записывает в RightTaps[0] значение GetDelayMsec(353)
235 Записывает в RightTaps[1] значение GetDelayMsec(3627)
236 Записывает в RightTaps[2] значение GetDelayMsec(1228)
237 Записывает в RightTaps[3] значение GetDelayMsec(2673)
238 Записывает в RightTaps[4] значение GetDelayMsec(2111)
239 Записывает в RightTaps[5] значение GetDelayMsec(335)
240 Записывает в RightTaps[6] значение GetDelayMsec(121)
242 Вызывает ApplySettings()
```

<a id="sym-1551581"></a>

## Audio::FPlateReverb::EnableLateReflections

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 245 · function

```
void Audio::FPlateReverb::EnableLateReflections(const bool bInEnableLateReflections)
```

Выполняет присваивание bEnableLateReflections из bInEnableLateReflections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в bEnableLateReflections значение bInEnableLateReflections
```

<a id="sym-1551582"></a>

## Audio::FPlateReverb::EnableEarlyReflections

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 250 · function

```
void Audio::FPlateReverb::EnableEarlyReflections(const bool bInEnableEarlyReflections)
```

Выполняет присваивание bEnableEarlyReflections из bInEnableEarlyReflections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в bEnableEarlyReflections значение bInEnableEarlyReflections
```

<a id="sym-1551583"></a>

## Audio::FPlateReverb::SetSettings

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 255 · function

```
void Audio::FPlateReverb::SetSettings(const FPlateReverbSettings & InSettings)
```

AST · строки 255–270

```
258 Вызывает EarlyReflections.SetSettings(InSettings.EarlyReflections)
260 Записывает в Settings.LateDelayMsec значение FMath::Clamp(InSettings.LateDelayMsec, 0.0f, 2000.0f)
261 Записывает в Settings.LateGain значение FMath::Min(InSettings.LateGain, 0.0f)
262 Записывает в Settings.Bandwidth значение FMath::Clamp(InSettings.Bandwidth, 0.0f, 0.99999f)
263 Записывает в Settings.Dampening значение FMath::Clamp(InSettings.Dampening, 0.0f, 0.999999f)
264 Записывает в Settings.Diffusion значение FMath::Clamp(InSettings.Diffusion, 0.0f, 1.0f)
265 Записывает в Settings.Decay значение FMath::Clamp(InSettings.Decay, 0.0001f, 1.0f)
266 Записывает в Settings.Density значение FMath::Clamp(InSettings.Density, 0.0f, 1.0f)
267 Записывает в Settings.Wetness значение FMath::Clamp(InSettings.Wetness, 0.0f, 10.0f)
269 Вызывает ApplySettings()
```

<a id="sym-1551584"></a>

## Audio::FPlateReverb::ApplySettings

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 272 · function

```
void Audio::FPlateReverb::ApplySettings()
```

AST · строки 272–291

```
274 Вызывает PreDelay.SetDelayMsec(Settings.LateDelayMsec)
275 Вызывает PreDelay.SetOutputAttenuationDB(Settings.LateGain)
277 Вызывает InputLPF.SetG(1.0f - Settings.Bandwidth)
279 Вызывает APF1.SetG(Settings.Diffusion)
280 Вызывает APF2.SetG(Settings.Diffusion)
281 Вызывает APF3.SetG(Settings.Diffusion - 0.125f)
282 Вызывает APF4.SetG(Settings.Diffusion - 0.125f)
284 Вызывает LeftPlate.ModulatedAPF.SetG(-Settings.Density)
285 Вызывает LeftPlate.LPF.SetG(Settings.Dampening)
286 Вызывает LeftPlate.APF.SetG(Settings.Density - 0.15f)
288 Вызывает RightPlate.ModulatedAPF.SetG(-Settings.Density)
289 Вызывает RightPlate.LPF.SetG(Settings.Dampening)
290 Вызывает RightPlate.APF.SetG(Settings.Density - 0.15f)
```

<a id="sym-1551585"></a>

## Audio::FPlateReverb::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/Reverb.cpp, строка 293 · function

```
void Audio::FPlateReverb::ProcessAudioFrame(const float * InBuffer,const int32 InChannels,float * OutBuffer,const int32 OutChannels)
```

AST · строки 293–456

```
296 Если (InChannels == 1 && OutChannels == 1)
298   Завершает вызов без значения
302 Если (!bEnableLateReflections && !bEnableEarlyReflections)
304   Записывает в OutBuffer[0] значение InBuffer[0]
305   Записывает в OutBuffer[1] значение InBuffer[1]
306   Завершает вызов без значения
309 Объявляет — float InputSample = 0.0f;
310 Объявляет — float EarlyReflectionsOutput[2];
312 Если (bEnableEarlyReflections)
314   Вызывает EarlyReflections.ProcessAudioFrame(InBuffer, InChannels, EarlyReflectionsOutput, OutChannels)
316 Иначе
319   Записывает в EarlyReflectionsOutput[0] значение InBuffer[0]
320   Записывает в EarlyReflectionsOutput[1] значение InBuffer[1]
323 Записывает в InputSample значение 0.5f * (EarlyReflectionsOutput[0] + EarlyReflectionsOutput[1])
325 Если (bEnableLateReflections)
331   Объявляет — float PreDelayOut = PreDelay.ProcessAudioSample(InputSample);
334   Обновляет PreDelayOut операцией *= с Settings.Bandwidth
337   Объявляет — float InputLPFOut = InputLPF.ProcessAudioSample(PreDelayOut);
340   Объявляет — float APF1Out = APF1.ProcessAudioSample(InputLPFOut);
343   Объявляет — float APF2Out = APF2.ProcessAudioSample(APF1Out);
343   Операция — ;
346   Объявляет — float APF3Out = APF3.ProcessAudioSample(APF2Out);
349   Объявляет — float APF4Out = APF4.ProcessAudioSample(APF3Out);
355   Объявляет — float NormalPhaseOut = 0.0f;
356   Объявляет — float QuadPhaseOut = 0.0f;
358   Вызывает LFO->Generate(&NormalPhaseOut, &QuadPhaseOut)
360   Объявляет — float LeftPlateDelayMsec = LeftPlate.ModulatedBaseDelayMsec + NormalPhaseOut * LeftPlate.ModulatedDeltaDelayMsec;
361   Объявляет — float RightPlateDelayMsec = RightPlate.ModulatedBaseDelayMsec + QuadPhaseOut * RightPlate.ModulatedDeltaDelayMsec;
363   Вызывает LeftPlate.ModulatedAPF.SetDelayMsec(LeftPlateDelayMsec)
364   Вызывает RightPlate.ModulatedAPF.SetDelayMsec(RightPlateDelayMsec)
370   Объявляет — float RightPlateInput = APF4Out + LeftPlate.PreviousSample;
373   Объявляет — float RightPlateModulatedAPFOut = RightPlate.ModulatedAPF.ProcessAudioSample(RightPlateInput);
376   Объявляет — float RightPlateDelay1Out = RightPlate.Delay1.ProcessAudioSample(RightPlateModulatedAPFOut);
379   Обновляет RightPlateDelay1Out операцией *= с (1.0f - Settings.Dampening)
382   Объявляет — float RightPlateLPFOut = RightPlate.LPF.ProcessAudioSample(RightPlateDelay1Out);
385   Обновляет RightPlateLPFOut операцией *= с (1.0f - Settings.Decay)
388   Объявляет — float RightPlateAPFOut = RightPlate.APF.ProcessAudioSample(RightPlateLPFOut);
391   Объявляет — float RightPlateDelay2Out = RightPlate.Delay2.ProcessAudioSample(RightPlateAPFOut);
394   Записывает в RightPlate.PreviousSample значение (1.0f - Settings.Decay) * RightPlateDelay2Out
400   Объявляет — float LeftPlateInput = APF4Out + RightPlate.PreviousSample;
403   Объявляет — float LeftPlateModulatedAPFOut = LeftPlate.ModulatedAPF.ProcessAudioSample(LeftPlateInput);
406   Объявляет — float LeftPlateDelay1Out = LeftPlate.Delay1.ProcessAudioSample(LeftPlateModulatedAPFOut);
409   Обновляет LeftPlateDelay1Out операцией *= с (1.0f - Settings.Dampening)
412   Объявляет — float LeftPlateLPFOut = LeftPlate.LPF.ProcessAudioSample(LeftPlateDelay1Out);
415   Обновляет LeftPlateLPFOut операцией *= с (1.0f - Settings.Decay)
418   Объявляет — float LeftPlateAPFOut = LeftPlate.APF.ProcessAudioSample(LeftPlateLPFOut);
421   Объявляет — float LeftPlateDelay2Out = LeftPlate.Delay2.ProcessAudioSample(LeftPlateAPFOut);
424   Записывает в LeftPlate.PreviousSample значение (1.0f - Settings.Decay) * LeftPlateDelay2Out
430   Объявляет — float LeftOut = RightPlate.Delay1.ReadDelayAt(LeftTaps[0]) // a[266] + RightPlate.Delay1.ReadDelayAt(LeftTaps[1]) // a[2974] - RightPlate.APF.ReadDelayAt(LeftTaps[2]) // b[1913] + RightPlate.Delay2.ReadDelayAt(LeftTaps[3]) // c[1996] - LeftPlate.Delay1.ReadDelayAt(LeftTaps[4]) // d[1990] - LeftPlate.APF.ReadDelayAt(LeftTaps[5]) // e[187] - LeftPlate.Delay2.ReadDelayAt(LeftTaps[6]);
438   Объявляет — float RightOut = LeftPlate.Delay1.ReadDelayAt(RightTaps[0]) // d[353] + LeftPlate.Delay1.ReadDelayAt(RightTaps[1]) // d[3627] - LeftPlate.APF.ReadDelayAt(RightTaps[2]) // e[1228] + LeftPlate.Delay2.ReadDelayAt(RightTaps[3]) // f[2673] - RightPlate.Delay1.ReadDelayAt(RightTaps[4]) // a[2111] - RightPlate.APF.ReadDelayAt(RightTaps[5]) // b[335] - RightPlate.Delay2.ReadDelayAt(RightTaps[6]);
446   Записывает в OutBuffer[0] значение Settings.Wetness * LeftOut
447   Записывает в OutBuffer[1] значение Settings.Wetness * RightOut
450 Иначе
452   Записывает в OutBuffer[0] значение Settings.Wetness * EarlyReflectionsOutput[0]
453   Записывает в OutBuffer[1] значение Settings.Wetness * EarlyReflectionsOutput[1]
```

<a id="sym-1551586"></a>

## Audio::FPlateReverbFastSettings::FPlateReverbFastSettings

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 8 · function

```
Audio::FPlateReverbFastSettings::FPlateReverbFastSettings()
```

AST · строки 8–12

```
9 Инициализирует — : bEnableEarlyReflections(true) , bEnableLateReflections(true) , QuadBehavior(EQuadBehavior::StereoOnly)
12 Пустое тело функции.
```

<a id="sym-1551587"></a>

## Audio::FPlateReverbFastSettings::operator ==

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 14 · function

```
bool Audio::FPlateReverbFastSettings::operator ==(const FPlateReverbFastSettings & Other) const
```

AST · строки 14–24

```
16 Объявляет — bool bIsEqual = ( (Other.EarlyReflections == EarlyReflections) && (Other.LateReflections == LateReflections) && (Other.bEnableEarlyReflections == bEnableEarlyReflections) && (Other.bEnableLateReflections == bEnableLateReflections) && (Other.QuadBehavior == QuadBehavior));
23 Возвращает bIsEqual
```

<a id="sym-1551588"></a>

## Audio::FPlateReverbFastSettings::operator !=

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 26 · function

```
bool Audio::FPlateReverbFastSettings::operator !=(const FPlateReverbFastSettings & Other) const
```

AST · строки 26–29

```
28 Возвращает !(*this == Other)
```

<a id="sym-1551589"></a>

## Audio::FPlateReverbFast::FPlateReverbFast

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 33 · function

```
Audio::FPlateReverbFast::FPlateReverbFast(float InSampleRate,int32 InMaxInternalBufferSamples,const FPlateReverbFastSettings & InSettings)
```

AST · строки 33–39

```
34 Инициализирует — : SampleRate(InSampleRate) , EarlyReflections(InSampleRate, InMaxInternalBufferSamples) , LateReflections(InSampleRate, InMaxInternalBufferSamples, InSettings.LateReflections)
38 Вызывает SetSettings(InSettings)
```

<a id="sym-1551590"></a>

## Audio::FPlateReverbFast::~FPlateReverbFast

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 41 · function

```
Audio::FPlateReverbFast::~FPlateReverbFast()
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-1551591"></a>

## Audio::FPlateReverbFast::SetSettings

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 44 · function

```
void Audio::FPlateReverbFast::SetSettings(const FPlateReverbFastSettings & InSettings)
```

AST · строки 44–63

```
48 Если (Settings.bEnableEarlyReflections && !InSettings.bEnableEarlyReflections)
50   Вызывает EarlyReflections.FlushAudio()
55 Если (Settings.bEnableLateReflections && !InSettings.bEnableLateReflections)
57   Вызывает LateReflections.FlushAudio()
60 Записывает в Settings значение InSettings
62 Вызывает ApplySettings()
```

<a id="sym-1551592"></a>

## Audio::FPlateReverbFast::GetSettings

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 65 · function

```
const FPlateReverbFastSettings & Audio::FPlateReverbFast::GetSettings() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Settings
```

<a id="sym-1551593"></a>

## Audio::FPlateReverbFast::ProcessAudio

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 70 · function

```
void Audio::FPlateReverbFast::ProcessAudio(const FAlignedFloatBuffer & InSamples,const int32 InNumChannels,FAlignedFloatBuffer & OutSamples,const int32 OutNumChannels)
```

AST с фрагментами · строки 70–149

```
72 Если (InSamples.Num() == 0)
74   Вызывает OutSamples.Reset(0)
75   Завершает вызов без значения
78 Вызывает ScaledInputBuffer.Reset(InSamples.Num())
79 Вызывает ScaledInputBuffer.AddUninitialized(InSamples.Num())
80 Вызывает check(ScaledInputBuffer.Num() == InSamples.Num())
82 Вызывает FMemory::Memcpy(ScaledInputBuffer.GetData(), InSamples.GetData(), InSamples.Num() * sizeof(float))
84 Вызывает checkf((1 == InNumChannels) || (2 == InNumChannels), TEXT("FPlateReverbFast only supports 1 or 2 channel inputs."))
85 Вызывает checkf(OutNumChannels >= 2, TEXT("FPlateReverbFast requires at least 2 output channels."))
88 Объявляет — const int32 InNum = InSamples.Num();
89 Объявляет — const int32 InNumFrames = InNum / InNumChannels;
91 Если (0 == InNum)
94   Вызывает OutSamples.Reset(0)
95   Завершает вызов без значения
98 Если (!Settings.bEnableEarlyReflections && !Settings.bEnableLateReflections)
101   Объявляет — const int32 OutNum = InNumFrames * OutNumChannels;
103   Вызывает OutSamples.Reset(OutNum)
104   Вызывает OutSamples.AddZeroed(OutNum)
105   Завершает вызов без значения
109 Вызывает FrontLeftReverbSamples.Reset(InNumFrames)
110 Вызывает FrontRightReverbSamples.Reset(InNumFrames)
112 Вызывает FrontLeftReverbSamples.AddUninitialized(InNumFrames)
113 Вызывает FrontRightReverbSamples.AddUninitialized(InNumFrames)
115 Если (Settings.bEnableEarlyReflections && !Settings.bEnableLateReflections)
118   Вызывает EarlyReflections.ProcessAudio(ScaledInputBuffer, InNumChannels, FrontLeftReverbSamples, FrontRightReverbSamples)
120 Иначе
120   Если (!Settings.bEnableEarlyReflections && Settings.bEnableLateReflections)
123     Вызывает LateReflections.ProcessAudio(ScaledInputBuffer, InNumChannels, FrontLeftReverbSamples, FrontRightReverbSamples)
125   Иначе
125     Если (Settings.bEnableEarlyReflections && Settings.bEnableLateReflections)
128       Вызывает FrontLeftLateReflectionsSamples.Reset(InNumFrames)
129       Вызывает FrontRightLateReflectionsSamples.Reset(InNumFrames)
130       Вызывает FrontLeftEarlyReflectionsSamples.Reset(InNumFrames)
131       Вызывает FrontRightEarlyReflectionsSamples.Reset(InNumFrames)
133       Вызывает FrontLeftLateReflectionsSamples.AddUninitialized(InNumFrames)
134       Вызывает FrontRightLateReflectionsSamples.AddUninitialized(InNumFrames)
135       Вызывает FrontLeftEarlyReflectionsSamples.AddUninitialized(InNumFrames)
136       Вызывает FrontRightEarlyReflectionsSamples.AddUninitialized(InNumFrames)
139       Вызывает EarlyReflections.ProcessAudio(ScaledInputBuffer, InNumChannels, FrontLeftEarlyReflectionsSamples, FrontRightEarlyReflectionsSamples)
140       Вызывает LateReflections.ProcessAudio(ScaledInputBuffer, InNumChannels, FrontLeftLateReflectionsSamples, FrontRightLateReflectionsSamples)
142       Вызывает ArraySum(FrontLeftEarlyReflectionsSamples, FrontLeftLateReflectionsSamples, FrontLeftReverbSamples)
143       Вызывает ArraySum(FrontRightEarlyReflectionsSamples, FrontRightLateReflectionsSamples, FrontRightReverbSamples)
148 Вызывает InterleaveAndMixOutput(FrontLeftReverbSamples, FrontRightReverbSamples, OutSamples, OutNumChannels)
```

<a id="sym-1551594"></a>

## Audio::FPlateReverbFast::ClampSettings

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 151 · function

```
void Audio::FPlateReverbFast::ClampSettings(FPlateReverbFastSettings & InOutSettings)
```

AST · строки 151–156

```
154 Вызывает FLateReflectionsFast::ClampSettings(InOutSettings.LateReflections)
155 Вызывает FEarlyReflectionsFast::ClampSettings(InOutSettings.EarlyReflections)
```

<a id="sym-1551595"></a>

## Audio::FPlateReverbFast::InterleaveAndMixOutput

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 160 · function

```
void Audio::FPlateReverbFast::InterleaveAndMixOutput(const FAlignedFloatBuffer & InFrontLeftSamples,const FAlignedFloatBuffer & InFrontRightSamples,FAlignedFloatBuffer & OutSamples,const int32 OutNumChannels)
```

AST с фрагментами · строки 160–243

```
162 Вызывает check(InFrontLeftSamples.Num() == InFrontRightSamples.Num())
164 Объявляет — const int32 InNumFrames = InFrontLeftSamples.Num();
165 Объявляет — const int32 OutNum = OutNumChannels * InNumFrames;
168 Вызывает OutSamples.Reset(OutNum)
169 Вызывает OutSamples.AddUninitialized(OutNum)
170 Вызывает FMemory::Memset(OutSamples.GetData(), 0, sizeof(float) * OutNum)
173 Если (2 == OutNumChannels)
176   Вызывает BufferInterleave2ChannelFast(FrontLeftReverbSamples, FrontRightReverbSamples, OutSamples)
178 Иначе
180   Если ((OutNumChannels < 5) || (FPlateReverbFastSettings::EQuadBehavior::StereoOnly == Settings.QuadBehavior))
184     Объявляет — float* LeftSampleData = FrontLeftReverbSamples.GetData();
185     Объявляет — float* RightSampleData = FrontRightReverbSamples.GetData();
186     Объявляет — float* OutSampleData = OutSamples.GetData();
188     Объявляет — int32 OutPos = 0;
189     Цикл — for (int32 i = 0; i < InNumFrames; i++, OutPos += OutNumChannels)
191       Записывает в OutSampleData[OutPos + EAudioMixerChannel::FrontLeft] значение LeftSampleData[i]
192       Записывает в OutSampleData[OutPos + EAudioMixerChannel::FrontRight] значение RightSampleData[i]
195   Иначе
199     Вызывает LeftAttenuatedSamples.Reset(InNumFrames)
200     Вызывает RightAttenuatedSamples.Reset(InNumFrames)
202     Вызывает LeftAttenuatedSamples.AddUninitialized(InNumFrames)
203     Вызывает RightAttenuatedSamples.AddUninitialized(InNumFrames)
206     Вызывает ArrayMultiplyByConstant(FrontLeftReverbSamples, 0.5f, LeftAttenuatedSamples)
207     Вызывает ArrayMultiplyByConstant(FrontRightReverbSamples, 0.5f, RightAttenuatedSamples)
209     Объявляет — const float* FrontLeftSampleData = LeftAttenuatedSamples.GetData();
210     Объявляет — const float* FrontRightSampleData = RightAttenuatedSamples.GetData();
212     Объявляет — const float* BackLeftSampleData = nullptr;
214     Объявляет — const float* BackRightSampleData = nullptr;
217     Выбор ветви — switch (Settings.QuadBehavior)
219       Ветка FPlateReverbFastSettings::EQuadBehavior::QuadFlipped
221         Записывает в BackLeftSampleData значение FrontRightSampleData
222         Записывает в BackRightSampleData значение FrontLeftSampleData
223         Выходит из ближайшего цикла или switch — break;
224       Ветка FPlateReverbFastSettings::EQuadBehavior::QuadMatched
225       Ветка default
227         Записывает в BackLeftSampleData значение FrontLeftSampleData
228         Записывает в BackRightSampleData значение FrontRightSampleData
232     Объявляет — float* OutSampleData = OutSamples.GetData();
233     Объявляет — int32 OutPos = 0;
234     Цикл — for (int32 i = 0; i < InNumFrames; i++, OutPos += OutNumChannels)
236       Записывает в OutSampleData[OutPos + EAudioMixerChannel::FrontLeft] значение FrontLeftSampleData[i]
237       Записывает в OutSampleData[OutPos + EAudioMixerChannel::FrontRight] значение FrontRightSampleData[i]
238       Записывает в OutSampleData[OutPos + EAudioMixerChannel::BackLeft] значение BackLeftSampleData[i]
239       Записывает в OutSampleData[OutPos + EAudioMixerChannel::BackRight] значение BackRightSampleData[i]
```

<a id="sym-1551596"></a>

## Audio::FPlateReverbFast::ApplySettings

Source/Runtime/SignalProcessing/Private/ReverbFast.cpp, строка 245 · function

```
void Audio::FPlateReverbFast::ApplySettings()
```

AST · строки 245–249

```
247 Вызывает EarlyReflections.SetSettings(Settings.EarlyReflections)
248 Вызывает LateReflections.SetSettings(Settings.LateReflections)
```

<a id="sym-1551597"></a>

## Audio::FRingModulation::FRingModulation

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 9 · function

```
Audio::FRingModulation::FRingModulation()
```

AST · строки 9–18

```
10 Инициализирует — : ModulationFrequency(800.0f) , ModulationDepth(0.5f) , DryLevel(0.0f) , WetLevel(1.0f) , Scale(1.0f) , NumChannels(0)
17 Вызывает UpdateScale()
```

<a id="sym-1551598"></a>

## Audio::FRingModulation::~FRingModulation

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 20 · function

```
Audio::FRingModulation::~FRingModulation()
```

AST · строки 20–23

```
21 Пустое тело функции.
```

<a id="sym-1551599"></a>

## Audio::FRingModulation::Init

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 25 · function

```
void Audio::FRingModulation::Init(const float InSampleRate,const int32 InNumChannels)
```

AST · строки 25–33

```
27 Вызывает Osc.Init(InSampleRate)
28 Вызывает Osc.SetFrequency(ModulationFrequency)
29 Вызывает Osc.Update()
30 Вызывает Osc.Start()
32 Записывает в NumChannels значение InNumChannels
```

<a id="sym-1551600"></a>

## Audio::FRingModulation::UpdateScale

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 35 · function

```
void Audio::FRingModulation::UpdateScale()
```

AST · строки 35–38

```
37 Записывает в Scale значение WetLevel * ModulationDepth
```

<a id="sym-1551601"></a>

## Audio::FRingModulation::SetExternalPatchSource

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 40 · function

```
void Audio::FRingModulation::SetExternalPatchSource(Audio::FPatchOutputStrongPtr InPatch)
```

Выполняет присваивание Patch из InPatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Patch значение InPatch
```

<a id="sym-1551602"></a>

## Audio::FRingModulation::SetWetLevel

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 45 · function

```
void Audio::FRingModulation::SetWetLevel(const float InWetLevel)
```

AST · строки 45–49

```
47 Записывает в WetLevel значение InWetLevel
48 Вызывает UpdateScale()
```

<a id="sym-1551603"></a>

## Audio::FRingModulation::SetModulatorWaveType

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 51 · function

```
void Audio::FRingModulation::SetModulatorWaveType(const EOsc::Type InType)
```

Передаёт управление Osc.SetType с аргументами InType. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Osc.SetType(InType)
```

<a id="sym-1551604"></a>

## Audio::FRingModulation::SetModulationFrequency

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 56 · function

```
void Audio::FRingModulation::SetModulationFrequency(const float InModulationFrequency)
```

AST · строки 56–60

```
58 Вызывает Osc.SetFrequency(FMath::Clamp(InModulationFrequency, 10.0f, 10000.0f))
59 Вызывает Osc.Update()
```

<a id="sym-1551605"></a>

## Audio::FRingModulation::SetModulationDepth

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 62 · function

```
void Audio::FRingModulation::SetModulationDepth(const float InModulationDepth)
```

AST · строки 62–66

```
64 Записывает в ModulationDepth значение FMath::Clamp(InModulationDepth, -1.0f, 1.0f)
65 Вызывает UpdateScale()
```

<a id="sym-1551606"></a>

## Audio::FRingModulation::ProcessAudio

Source/Runtime/SignalProcessing/Private/RingModulation.cpp, строка 68 · function

```
void Audio::FRingModulation::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

AST · строки 68–100

```
70 Если (ModulationBuffer.Num() != InNumSamples * NumChannels)
72   Вызывает ModulationBuffer.Reset()
73   Вызывает ModulationBuffer.AddZeroed(InNumSamples * NumChannels)
77 Если (Patch.IsValid())
79   Вызывает Patch->PopAudio(ModulationBuffer.GetData(), ModulationBuffer.Num(), true)
81 Иначе
84   Объявляет — float* ModulationBufferPtr = ModulationBuffer.GetData();
85   Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
87     Записывает в ModulationBufferPtr[SampleIndex] значение Osc.Generate()
91 Объявляет — TArrayView<const float> InBufferView(InBuffer, InNumSamples);
92 Объявляет — TArrayView<float> ModulationBufferView(ModulationBuffer.GetData(), InNumSamples);
93 Объявляет — TArrayView<float> OutBufferView(OutBuffer, InNumSamples);
96 Вызывает Audio::ArrayMultiplyInPlace(InBufferView, ModulationBufferView)
99 Вызывает Audio::ArrayWeightedSum(InBufferView, DryLevel, ModulationBufferView, Scale, OutBufferView)
```

<a id="sym-1551607"></a>

## Audio::FRuntimeResampler::FRuntimeResampler

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 20 · function

```
Audio::FRuntimeResampler::FRuntimeResampler(int32 InNumChannels)
```

Передаёт управление Reset с аргументами InNumChannels. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Reset(InNumChannels)
```

<a id="sym-1551608"></a>

## Audio::FRuntimeResampler::Reset

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 25 · function

```
void Audio::FRuntimeResampler::Reset(const int32 InNumChannels)
```

AST · строки 25–42

```
27 Вызывает check(InNumChannels > 0)
28 Записывает в CurrentInputFrameIndexFP значение 0
29 Записывает в CurrentFrameRatioFP значение FPScale
30 Записывает в TargetFrameRatioFP значение FPScale
31 Записывает в FrameRatioFrameDeltaFP значение 0
32 Записывает в NumFramesToInterpolate значение 0
34 Вызывает PreviousFrame.Empty()
35 Вызывает PreviousFrame.AddZeroed(InNumChannels)
37 Вызывает TempInputPointers.Empty()
38 Вызывает TempInputPointers.AddZeroed(InNumChannels)
40 Вызывает TempOutputPointers.Empty()
41 Вызывает TempOutputPointers.AddZeroed(InNumChannels)
```

<a id="sym-1551609"></a>

## Audio::FRuntimeResampler::SetFrameRatio

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 44 · function

```
void Audio::FRuntimeResampler::SetFrameRatio(float InRatio,int32 InDesiredNumFramesToInterpolate)
```

AST · строки 44–88

```
46 Если (ensureMsgf((InRatio >= MinFrameRatio) && (InRatio <= MaxFrameRatio), TEXT("The frame ratio (%f) must be between %f and %f."), InRatio, MinFrameRatio, MaxFrameRatio))
48   Объявляет — const uint32 RatioFP = FMath::RoundToInt32(InRatio * FPScale);
50   Если (InDesiredNumFramesToInterpolate <= 0 || RatioFP == CurrentFrameRatioFP)
53     Записывает в CurrentFrameRatioFP значение RatioFP
54     Записывает в TargetFrameRatioFP значение RatioFP
55     Записывает в FrameRatioFrameDeltaFP значение 0
56     Записывает в NumFramesToInterpolate значение 0
58   Иначе
61     Записывает в TargetFrameRatioFP значение RatioFP
62     Объявляет — const uint32 RatioChangeAbsolute = uint32(FMath::Abs(int32(TargetFrameRatioFP - CurrentFrameRatioFP)));
65     Объявляет — const uint32 FrameDeltaAbsolute = FMath::DivideAndRoundUp<uint32>(RatioChangeAbsolute, InDesiredNumFramesToInterpolate);
68     Вызывает check(FrameDeltaAbsolute > 0)
69     Записывает в NumFramesToInterpolate значение FMath::DivideAndRoundDown(RatioChangeAbsolute, FrameDeltaAbsolute)
71     Если (NumFramesToInterpolate > 0)
73       Записывает в FrameRatioFrameDeltaFP значение int32(FrameDeltaAbsolute)
74       Если (TargetFrameRatioFP < CurrentFrameRatioFP)
76         Записывает в FrameRatioFrameDeltaFP значение -FrameRatioFrameDeltaFP
79     Иначе
81       Записывает в CurrentFrameRatioFP значение RatioFP
82       Записывает в TargetFrameRatioFP значение RatioFP
83       Записывает в FrameRatioFrameDeltaFP значение 0
84       Вызывает check(NumFramesToInterpolate == 0)
```

<a id="sym-1551610"></a>

## Audio::FRuntimeResampler::MapOutputFrameToInputFrameFP

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 90 · function

```
int64 Audio::FRuntimeResampler::MapOutputFrameToInputFrameFP(const int32 InOutputFrameIndex) const
```

AST · строки 90–120

```
92 Вызывает checkf(InOutputFrameIndex >= 0, TEXT("Frame index mapping function is only value for outputs frames greater than or equal to 0"))
94 Объявляет — int64 InputFrameIndex = 0;
95 Если (NumFramesToInterpolate > 0)
97   Если (InOutputFrameIndex < NumFramesToInterpolate)
100     Объявляет — const int64 PreviousIndex = InOutputFrameIndex;
101     Объявляет — const int64 AccumulationOfFrameDeltasFP = FrameRatioFrameDeltaFP * ((PreviousIndex * (PreviousIndex + 1)) / 2);
102     Записывает в InputFrameIndex значение PreviousIndex * CurrentFrameRatioFP + AccumulationOfFrameDeltasFP
104   Иначе
107     Объявляет — const int64 AccumulationOfFrameDeltasFP = FrameRatioFrameDeltaFP * (int64(NumFramesToInterpolate) * (NumFramesToInterpolate + 1) / 2);
108     Записывает в InputFrameIndex значение int64(NumFramesToInterpolate) * CurrentFrameRatioFP + AccumulationOfFrameDeltasFP + int64(InOutputFrameIndex - NumFramesToInterpolate) * TargetFrameRatioFP
111 Иначе
114   Записывает в InputFrameIndex значение int64(TargetFrameRatioFP) * InOutputFrameIndex
118 Обновляет InputFrameIndex операцией += с CurrentInputFrameIndexFP
119 Возвращает InputFrameIndex
```

<a id="sym-1551611"></a>

## Audio::FRuntimeResampler::GetNumInputFramesNeededToProduceOutputFrames

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 122 · function

```
int32 Audio::FRuntimeResampler::GetNumInputFramesNeededToProduceOutputFrames(const int32 InNumOutputFrames) const
```

AST · строки 122–135

```
124 Вызывает check(InNumOutputFrames >= 0)
125 Если (InNumOutputFrames > 0)
127   Объявляет — const int64 InputFrameFP = MapOutputFrameToInputFrameFP(InNumOutputFrames - 1);
132   Возвращает int32((InputFrameFP + 2 * FPScale) / FPScale)
134 Возвращает 0
```

<a id="sym-1551612"></a>

## Audio::FRuntimeResampler::GetNumOutputFramesProducedByInputFrames

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 137 · function

```
int32 Audio::FRuntimeResampler::GetNumOutputFramesProducedByInputFrames(const int32 InNumInputFrames) const
```

AST · строки 137–188

```
139 Вызывает check(InNumInputFrames >= 0)
140 Если (InNumInputFrames <= 0)
142   Возвращает 0
145 Объявляет — const int64 InputFrameIndexFP = int64(InNumInputFrames - 1) * FPScale;
146 Объявляет — const int64 RelativeInputFrameIndexFP = InputFrameIndexFP - CurrentInputFrameIndexFP;
147 Объявляет — int32 OutputFrameIndex;
148 Если (RelativeInputFrameIndexFP <= 0)
151   Записывает в OutputFrameIndex значение -1
153 Иначе
153   Если (NumFramesToInterpolate > 0)
155     Объявляет — const int64 InputSampleAtBreakpointFP = MapOutputFrameToInputFrameFP(NumFramesToInterpolate);
156     Если (InputFrameIndexFP > InputSampleAtBreakpointFP)
158       Записывает в OutputFrameIndex значение NumFramesToInterpolate + (InputFrameIndexFP - InputSampleAtBreakpointFP - 1) / TargetFrameRatioFP
160     Иначе
163       Объявляет — int32 LowerFrameIndex = 0;
164       Объявляет — int32 UpperFrameIndex = NumFramesToInterpolate;
165       Цикл с условием — while (UpperFrameIndex > LowerFrameIndex + 1)
167         Объявляет — const int32 MidFrameIndex = (LowerFrameIndex + UpperFrameIndex) / 2;
168         Объявляет — const int64 InputAtMidOutputFP = MapOutputFrameToInputFrameFP(MidFrameIndex);
169         Если (InputAtMidOutputFP < InputFrameIndexFP)
171           Записывает в LowerFrameIndex значение MidFrameIndex
173         Иначе
175           Записывает в UpperFrameIndex значение MidFrameIndex
179       Записывает в OutputFrameIndex значение LowerFrameIndex
182   Иначе
184     Записывает в OutputFrameIndex значение int32((RelativeInputFrameIndexFP - 1) / TargetFrameRatioFP)
187 Возвращает OutputFrameIndex + 1
```

<a id="sym-1551613"></a>

## Audio::FRuntimeResampler::ProcessCircularBufferGeneric

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 191 · function

```
int32 Audio::FRuntimeResampler::ProcessCircularBufferGeneric(FMultichannelCircularBuffer & InAudio,OutputBufferType & OutAudio)
```

AST · строки 191–253

```
193 Объявляет — const int32 NumChannels = PreviousFrame.Num();
194 Вызывает check(InAudio.Num() == NumChannels && OutAudio.Num() == NumChannels)
196 Объявляет — ResamplingParameters Parameters;
197 Записывает в Parameters.InputAudio значение TempInputPointers
198 Записывает в Parameters.InputStride значение 1
199 Записывает в Parameters.OutputAudio значение TempOutputPointers
200 Записывает в Parameters.OutputStride значение 1
202 Объявляет — int32 NumFramesConsumed = 0;
203 Объявляет — int32 NumFramesProduced = 0;
206 Цикл — for (int32 SegmentIdx = 0; SegmentIdx < 2; ++SegmentIdx)
208   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
211     Объявляет — DisjointedArrayView<const float> InputView = InAudio[ChannelIdx].PeekInPlace(InAudio[ChannelIdx].Num());
212     Если (ChannelIdx == 0)
214       Записывает в Parameters.NumInputFrames значение InputView.FirstBuffer.Num()
216     Иначе
219       Вызывает check(Parameters.NumInputFrames == InputView.FirstBuffer.Num())
221     Записывает в TempInputPointers[ChannelIdx] значение InputView.FirstBuffer.GetData()
224     Объявляет — OutputChannelType& OutputChannel = OutAudio[ChannelIdx];
225     Записывает в TempOutputPointers[ChannelIdx] значение OutputChannel.GetData() + NumFramesProduced
226     Если (ChannelIdx == 0)
228       Записывает в Parameters.NumOutputFrames значение OutputChannel.Num() - NumFramesProduced
230     Иначе
232       Вызывает check(Parameters.NumOutputFrames == OutputChannel.Num() - NumFramesProduced)
237   Вызывает ProcessAudioInternal(Parameters)
238   Обновляет NumFramesConsumed операцией += с Parameters.OutNumInputFramesConsumed
239   Обновляет NumFramesProduced операцией += с Parameters.OutNumOutputFramesProduced
240   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
242     Вызывает InAudio[ChannelIdx].Pop(Parameters.OutNumInputFramesConsumed)
246   Если (NumFramesProduced == OutAudio[0].Num() || InAudio[0].Num() == 0)
248     Выходит из ближайшего цикла или switch — break;
252 Возвращает NumFramesProduced
```

<a id="sym-1551614"></a>

## Audio::FRuntimeResampler::ProcessCircularBuffer

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 255 · function

```
int32 Audio::FRuntimeResampler::ProcessCircularBuffer(FMultichannelCircularBuffer & InAudio,FMultichannelBuffer & OutAudio)
```

AST · строки 255–258

```
257 Возвращает ProcessCircularBufferGeneric<FMultichannelBuffer, FAlignedFloatBuffer>(InAudio, OutAudio)
```

<a id="sym-1551615"></a>

## Audio::FRuntimeResampler::ProcessCircularBuffer

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 260 · function

```
int32 Audio::FRuntimeResampler::ProcessCircularBuffer(FMultichannelCircularBuffer & InAudio,FMultichannelBufferView & OutAudio)
```

AST · строки 260–263

```
262 Возвращает ProcessCircularBufferGeneric<FMultichannelBufferView, TArrayView<float>>(InAudio, OutAudio)
```

<a id="sym-1551616"></a>

## Audio::FRuntimeResampler::ProcessInterleaved

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 265 · function

```
void Audio::FRuntimeResampler::ProcessInterleaved(const TArrayView<const float> Input,const TArrayView<float> Output,int32 & OutNumInputFramesConsumed,int32 & OutNumOutputFramesProduced)
```

AST · строки 265–286

```
267 Объявляет — const int32 NumChannels = PreviousFrame.Num();
268 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
270   Записывает в TempInputPointers[Channel] значение Input.GetData() + Channel
271   Записывает в TempOutputPointers[Channel] значение Output.GetData() + Channel
274 Объявляет — ResamplingParameters Params{};
275 Записывает в Params.InputAudio значение TempInputPointers
276 Записывает в Params.NumInputFrames значение Input.Num() / NumChannels
277 Записывает в Params.InputStride значение NumChannels
278 Записывает в Params.OutputAudio значение TempOutputPointers
279 Записывает в Params.NumOutputFrames значение Output.Num() / NumChannels
280 Записывает в Params.OutputStride значение NumChannels
282 Вызывает ProcessAudioInternal(Params)
284 Записывает в OutNumInputFramesConsumed значение Params.OutNumInputFramesConsumed
285 Записывает в OutNumOutputFramesProduced значение Params.OutNumOutputFramesProduced
```

<a id="sym-1551617"></a>

## Audio::FRuntimeResampler::ProcessAudioInternal

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 288 · function

```
void Audio::FRuntimeResampler::ProcessAudioInternal(ResamplingParameters & Parameters)
```

AST · строки 288–428

```
290 Вызывает check(Parameters.InputStride > 0 && Parameters.NumInputFrames >= 0 && Parameters.OutputStride > 0 && Parameters.NumOutputFrames >= 0)
293 Объявляет — const int32 NumChannels = PreviousFrame.Num();
294 Вызывает check(NumChannels > 0 && NumChannels == Parameters.InputAudio.Num() && NumChannels == Parameters.OutputAudio.Num())
297 Объявляет — const int32 MaxSamplesPerRun = 30000;
298 Если (Parameters.NumInputFrames > MaxSamplesPerRun)
300   Вызывает ProcessAudioInBatches(Parameters, MaxSamplesPerRun)
301   Завершает вызов без значения
305 Объявляет — int32 NumOutputFrames = Parameters.NumOutputFrames;
307 Если (NumOutputFrames < 1 || Parameters.NumInputFrames < 1)
309   Записывает в Parameters.OutNumInputFramesConsumed значение 0
310   Записывает в Parameters.OutNumOutputFramesProduced значение 0
311   Завершает вызов без значения
314 Объявляет — float const* const* const InputPointers = Parameters.InputAudio.GetData();
315 Объявляет — float* const* const OutputPointers = Parameters.OutputAudio.GetData();
317 Объявляет — uint32 InputFrameRatioFP = CurrentFrameRatioFP;
318 Объявляет — int32 InputFrameIndexFP = CurrentInputFrameIndexFP;
319 Объявляет — const int32 OutputStride = Parameters.OutputStride;
320 Объявляет — const int32 InputStride = Parameters.InputStride;
323 Если (CurrentInputFrameIndexFP == 0 && TargetFrameRatioFP == FPScale && NumFramesToInterpolate == 0)
325   Если (DoDirectCopy(Parameters))
327     Завершает вызов без значения
332 Вызывает checkf(InputFrameIndexFP >= -FPScale, TEXT("Input frame index references discarded data"))
335 Объявляет — const int32 NumFramesNeeded = GetNumInputFramesNeededToProduceOutputFrames(NumOutputFrames);
336 Если (NumFramesNeeded > Parameters.NumInputFrames)
338   Записывает в NumOutputFrames значение GetNumOutputFramesProducedByInputFrames(Parameters.NumInputFrames)
341 Объявляет — const int32 FinalNumFramesToInterpolate = FMath::Max(NumFramesToInterpolate - NumOutputFrames, 0);
342 Объявляет — const int32 OutputEndIndex = NumOutputFrames * Parameters.OutputStride;
343 Объявляет — int32 OutputSampleIndex = 0;
346 Цикл с условием — while (InputFrameIndexFP < 0 && OutputSampleIndex < OutputEndIndex)
348   Объявляет — const float Alpha = (InputFrameIndexFP + FPScale) / FPScaleFloat;
349   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
351     Записывает в OutputPointers[ChannelIdx][OutputSampleIndex] значение FMath::Lerp(PreviousFrame[ChannelIdx], InputPointers[ChannelIdx][0], Alpha)
354   Обновляет OutputSampleIndex операцией += с OutputStride
356   Если (NumFramesToInterpolate > 0)
358     Если (--NumFramesToInterpolate == 0)
360       Записывает в InputFrameRatioFP значение TargetFrameRatioFP
361       Записывает в FrameRatioFrameDeltaFP значение 0
363     Иначе
365       Обновляет InputFrameRatioFP операцией += с FrameRatioFrameDeltaFP
369   Обновляет InputFrameIndexFP операцией += с InputFrameRatioFP
373 Если (NumChannels == 1 && InputStride == 1 && OutputStride == 1)
375   Вызывает MonoResamplingCore(InputPointers[0], OutputPointers[0], InputFrameIndexFP, InputFrameRatioFP, OutputSampleIndex, OutputEndIndex)
377 Иначе
377   Если (NumChannels == 2 && InputStride == 2 && OutputStride == 2)
379     Вызывает StereoInterleavedResamplingCore(InputPointers[0], OutputPointers[0], InputFrameIndexFP, InputFrameRatioFP, OutputSampleIndex, OutputEndIndex)
381   Иначе
381     Если (NumChannels == 2 && InputStride == 1 && OutputStride == 1)
383       Вызывает StereoDeinterleavedResamplingCore(InputPointers[0], InputPointers[1], OutputPointers[0], OutputPointers[1], InputFrameIndexFP, InputFrameRatioFP, OutputSampleIndex, OutputEndIndex)
385     Иначе
387       Вызывает GenericResamplingCore(Parameters, InputFrameIndexFP, InputFrameRatioFP, OutputSampleIndex, OutputEndIndex)
390 Записывает в NumFramesToInterpolate значение FinalNumFramesToInterpolate
393 Объявляет — const uint32 NumInputFramesConsumed = InputFrameIndexFP < 0 ? 0 : FMath::Min(InputFrameIndexFP / FPScale + 1, Parameters.NumInputFrames);
394 Записывает в Parameters.OutNumInputFramesConsumed значение NumInputFramesConsumed
395 Записывает в Parameters.OutNumOutputFramesProduced значение NumOutputFrames
398 Вызывает check(NumOutputFrames > 0 || NumInputFramesConsumed > 0)
401 Если (NumInputFramesConsumed > 0)
403   Обновляет InputFrameIndexFP операцией -= с NumInputFramesConsumed * FPScale
406   Если (InputFrameIndexFP < 0)
408     Объявляет — const int32 SampleIndexToSave = (NumInputFramesConsumed - 1) * InputStride;
409     Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
411       Записывает в PreviousFrame[ChannelIdx] значение InputPointers[ChannelIdx][SampleIndexToSave]
416 Если (NumFramesToInterpolate <= 0)
418   Вызывает check(NumFramesToInterpolate == 0)
419   Записывает в CurrentFrameRatioFP значение TargetFrameRatioFP
420   Записывает в FrameRatioFrameDeltaFP значение 0
422 Иначе
424   Записывает в CurrentFrameRatioFP значение InputFrameRatioFP
427 Записывает в CurrentInputFrameIndexFP значение InputFrameIndexFP
```

<a id="sym-1551618"></a>

## Audio::FRuntimeResampler::ProcessAudioInBatches

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 430 · function

```
void Audio::FRuntimeResampler::ProcessAudioInBatches(ResamplingParameters & Parameters,const int32 MaxSamplesPerBatch)
```

AST · строки 430–462

```
432 Объявляет — const int32 NumChannels = PreviousFrame.Num();
434 Объявляет — int32 InputFramesRemaining = Parameters.NumInputFrames;
435 Записывает в Parameters.OutNumInputFramesConsumed значение 0
436 Записывает в Parameters.OutNumOutputFramesProduced значение 0
439 Объявляет — ResamplingParameters BatchParameters(Parameters);
440 Объявляет — TArray<const float*, TInlineAllocator<8>> BatchInputAudio(Parameters.InputAudio);
441 Объявляет — TArray<float*, TInlineAllocator<8>> BatchOutputAudio(Parameters.OutputAudio);
442 Записывает в BatchParameters.InputAudio значение BatchInputAudio
443 Записывает в BatchParameters.OutputAudio значение BatchOutputAudio
445 Цикл с условием — while (InputFramesRemaining > 0 && BatchParameters.NumOutputFrames > 0)
448   Записывает в BatchParameters.NumInputFrames значение FMath::Min(MaxSamplesPerBatch, InputFramesRemaining)
449   Вызывает ProcessAudioInternal(BatchParameters)
452   Обновляет Parameters.OutNumInputFramesConsumed операцией += с BatchParameters.OutNumInputFramesConsumed
453   Обновляет Parameters.OutNumOutputFramesProduced операцией += с BatchParameters.OutNumOutputFramesProduced
454   Обновляет InputFramesRemaining операцией -= с BatchParameters.OutNumInputFramesConsumed
455   Обновляет BatchParameters.NumOutputFrames операцией -= с BatchParameters.OutNumOutputFramesProduced
456   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
458     Обновляет BatchInputAudio[ChannelIdx] операцией += с BatchParameters.OutNumInputFramesConsumed * Parameters.InputStride
459     Обновляет BatchOutputAudio[ChannelIdx] операцией += с BatchParameters.OutNumOutputFramesProduced * Parameters.OutputStride
```

<a id="sym-1551619"></a>

## Audio::FRuntimeResampler::DoDirectCopy

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 464 · function

```
bool Audio::FRuntimeResampler::DoDirectCopy(ResamplingParameters & Parameters)
```

AST · строки 464–505

```
466 Объявляет — const int32 NumChannels = PreviousFrame.Num();
467 Объявляет — float const* const* const InputPointers = Parameters.InputAudio.GetData();
468 Объявляет — float* const* const OutputPointers = Parameters.OutputAudio.GetData();
470 Если (Parameters.InputStride == 1 && Parameters.OutputStride == 1)
473   Объявляет — const int32 CopyFrames = FMath::Min(Parameters.NumInputFrames, Parameters.NumOutputFrames);
474   Объявляет — const int32 CopyBytes = CopyFrames * sizeof(float);
475   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
477     Вызывает FMemory::Memcpy(OutputPointers[ChannelIdx], InputPointers[ChannelIdx], CopyBytes)
479   Записывает в Parameters.OutNumInputFramesConsumed значение CopyFrames
480   Записывает в Parameters.OutNumOutputFramesProduced значение CopyFrames
481   Возвращает true
483 Иначе
483   Если (Parameters.InputStride == NumChannels && Parameters.OutputStride == NumChannels)
486     Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
488       Если (InputPointers[ChannelIdx] != InputPointers[0] + ChannelIdx || OutputPointers[ChannelIdx] != OutputPointers[0] + ChannelIdx)
491         Возвращает false
496     Объявляет — const int32 CopyFrames = FMath::Min(Parameters.NumInputFrames, Parameters.NumOutputFrames);
497     Объявляет — const int32 CopyBytes = CopyFrames * NumChannels * sizeof(float);
498     Вызывает FMemory::Memcpy(OutputPointers[0], InputPointers[0], CopyBytes)
499     Записывает в Parameters.OutNumInputFramesConsumed значение CopyFrames
500     Записывает в Parameters.OutNumOutputFramesProduced значение CopyFrames
501     Возвращает true
504 Возвращает false
```

<a id="sym-1551620"></a>

## Audio::FRuntimeResampler::GenericResamplingCore

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 507 · function

```
void Audio::FRuntimeResampler::GenericResamplingCore(const ResamplingParameters & Parameters,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,const int32 OutputEndIndex)
```

AST · строки 507–551

```
509 Объявляет — const int32 NumChannels = PreviousFrame.Num();
510 Объявляет — const int32 OutputStride = Parameters.OutputStride;
511 Объявляет — const int32 InputStride = Parameters.InputStride;
512 Объявляет — float const* const* const InputPointers = Parameters.InputAudio.GetData();
513 Объявляет — float* const* const OutputPointers = Parameters.OutputAudio.GetData();
514 Объявляет — int32 InputFrameIndexFP = OutInputFrameIndexFP;
515 Объявляет — int32 InputFrameRatioFP = OutInputFrameRatioFP;
518 Объявляет — const int32 BatchEndIndex = FMath::Min(OutputEndIndex, OutputSampleIndex + NumFramesToInterpolate * OutputStride);
519 Цикл — for (; OutputSampleIndex < BatchEndIndex; OutputSampleIndex += OutputStride)
521   Объявляет — const int32 LowerSampleIndex = (InputFrameIndexFP / FPScale) * InputStride;
522   Объявляет — const int32 UpperSampleIndex = LowerSampleIndex + InputStride;
523   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
524   Вызывает checkSlow(UpperSampleIndex < Parameters.NumInputFrames * InputStride)
525   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
527     Записывает в OutputPointers[ChannelIdx][OutputSampleIndex] значение FMath::Lerp(InputPointers[ChannelIdx][LowerSampleIndex], InputPointers[ChannelIdx][UpperSampleIndex], Alpha)
530   Обновляет InputFrameRatioFP операцией += с FrameRatioFrameDeltaFP
531   Обновляет InputFrameIndexFP операцией += с InputFrameRatioFP
535 Цикл — for (; OutputSampleIndex < OutputEndIndex; OutputSampleIndex += OutputStride)
537   Объявляет — const int32 LowerSampleIndex = (InputFrameIndexFP / FPScale) * InputStride;
538   Объявляет — const int32 UpperSampleIndex = LowerSampleIndex + InputStride;
539   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
540   Вызывает checkSlow(UpperSampleIndex < Parameters.NumInputFrames * InputStride)
541   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
543     Записывает в OutputPointers[ChannelIdx][OutputSampleIndex] значение FMath::Lerp(InputPointers[ChannelIdx][LowerSampleIndex], InputPointers[ChannelIdx][UpperSampleIndex], Alpha)
546   Обновляет InputFrameIndexFP операцией += с TargetFrameRatioFP
549 Записывает в OutInputFrameIndexFP значение InputFrameIndexFP
550 Записывает в OutInputFrameRatioFP значение InputFrameRatioFP
```

<a id="sym-1551621"></a>

## Audio::FRuntimeResampler::MonoResamplingCore

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 553 · function

```
void Audio::FRuntimeResampler::MonoResamplingCore(const float * Input,float * Output,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,const int32 OutputEndIndex)
```

AST · строки 553–584

```
555 Объявляет — int32 InputFrameIndexFP = OutInputFrameIndexFP;
556 Объявляет — uint32 InputFrameRatioFP = OutInputFrameRatioFP;
559 Объявляет — const int32 BatchEndIndex = FMath::Min(OutputEndIndex, OutputSampleIndex + NumFramesToInterpolate);
560 Цикл — for (; OutputSampleIndex < BatchEndIndex; OutputSampleIndex++)
562   Объявляет — const int32 LowerSampleIndex = InputFrameIndexFP / FPScale;
563   Объявляет — const int32 UpperSampleIndex = LowerSampleIndex + 1;
564   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
565   Записывает в Output[OutputSampleIndex] значение FMath::Lerp(Input[LowerSampleIndex], Input[UpperSampleIndex], Alpha)
567   Обновляет InputFrameRatioFP операцией += с FrameRatioFrameDeltaFP
568   Обновляет InputFrameIndexFP операцией += с InputFrameRatioFP
572 Цикл — for (; OutputSampleIndex < OutputEndIndex; OutputSampleIndex++)
574   Объявляет — const int32 LowerSampleIndex = InputFrameIndexFP / FPScale;
575   Объявляет — const int32 UpperSampleIndex = LowerSampleIndex + 1;
576   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
577   Записывает в Output[OutputSampleIndex] значение FMath::Lerp(Input[LowerSampleIndex], Input[UpperSampleIndex], Alpha)
579   Обновляет InputFrameIndexFP операцией += с TargetFrameRatioFP
582 Записывает в OutInputFrameIndexFP значение InputFrameIndexFP
583 Записывает в OutInputFrameRatioFP значение InputFrameRatioFP
```

<a id="sym-1551622"></a>

## Audio::FRuntimeResampler::StereoInterleavedResamplingCore

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 586 · function

```
void Audio::FRuntimeResampler::StereoInterleavedResamplingCore(const float * Input,float * Output,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,const int32 OutputEndIndex)
```

AST · строки 586–617

```
588 Объявляет — int32 InputFrameIndexFP = OutInputFrameIndexFP;
589 Объявляет — int32 InputFrameRatioFP = OutInputFrameRatioFP;
592 Объявляет — const int32 BatchEndIndex = FMath::Min(OutputEndIndex, OutputSampleIndex + NumFramesToInterpolate * 2);
593 Цикл — for (; OutputSampleIndex < BatchEndIndex; OutputSampleIndex += 2)
595   Объявляет — const int32 LowerSampleIndex = (InputFrameIndexFP / FPScale) * 2;
596   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
597   Записывает в Output[OutputSampleIndex] значение FMath::Lerp(Input[LowerSampleIndex], Input[LowerSampleIndex + 2], Alpha)
598   Записывает в Output[OutputSampleIndex + 1] значение FMath::Lerp(Input[LowerSampleIndex + 1], Input[LowerSampleIndex + 3], Alpha)
600   Обновляет InputFrameRatioFP операцией += с FrameRatioFrameDeltaFP
601   Обновляет InputFrameIndexFP операцией += с InputFrameRatioFP
605 Цикл — for (; OutputSampleIndex < OutputEndIndex; OutputSampleIndex += 2)
607   Объявляет — const int32 LowerSampleIndex = (InputFrameIndexFP / FPScale) * 2;
608   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
609   Записывает в Output[OutputSampleIndex] значение FMath::Lerp(Input[LowerSampleIndex], Input[LowerSampleIndex + 2], Alpha)
610   Записывает в Output[OutputSampleIndex + 1] значение FMath::Lerp(Input[LowerSampleIndex + 1], Input[LowerSampleIndex + 3], Alpha)
612   Обновляет InputFrameIndexFP операцией += с TargetFrameRatioFP
615 Записывает в OutInputFrameIndexFP значение InputFrameIndexFP
616 Записывает в OutInputFrameRatioFP значение InputFrameRatioFP
```

<a id="sym-1551623"></a>

## Audio::FRuntimeResampler::StereoDeinterleavedResamplingCore

Source/Runtime/SignalProcessing/Private/RuntimeResampler.cpp, строка 619 · function

```
void Audio::FRuntimeResampler::StereoDeinterleavedResamplingCore(const float * InputLeft,const float * InputRight,float * OutputLeft,float * OutputRight,int32 & OutInputFrameIndexFP,uint32 & OutInputFrameRatioFP,int32 OutputSampleIndex,const int32 OutputEndIndex)
```

AST · строки 619–652

```
621 Объявляет — int32 InputFrameIndexFP = OutInputFrameIndexFP;
622 Объявляет — int32 InputFrameRatioFP = OutInputFrameRatioFP;
625 Объявляет — const int32 BatchEndIndex = FMath::Min(OutputEndIndex, OutputSampleIndex + NumFramesToInterpolate);
626 Цикл — for (; OutputSampleIndex < BatchEndIndex; OutputSampleIndex++)
628   Объявляет — const int32 LowerSampleIndex = InputFrameIndexFP / FPScale;
629   Объявляет — const int32 UpperSampleIndex = LowerSampleIndex + 1;
630   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
631   Записывает в OutputLeft[OutputSampleIndex] значение FMath::Lerp(InputLeft[LowerSampleIndex], InputLeft[UpperSampleIndex], Alpha)
632   Записывает в OutputRight[OutputSampleIndex] значение FMath::Lerp(InputRight[LowerSampleIndex], InputRight[UpperSampleIndex], Alpha)
634   Обновляет InputFrameRatioFP операцией += с FrameRatioFrameDeltaFP
635   Обновляет InputFrameIndexFP операцией += с InputFrameRatioFP
639 Цикл — for (; OutputSampleIndex < OutputEndIndex; OutputSampleIndex++)
641   Объявляет — const int32 LowerSampleIndex = InputFrameIndexFP / FPScale;
642   Объявляет — const int32 UpperSampleIndex = LowerSampleIndex + 1;
643   Объявляет — const float Alpha = (InputFrameIndexFP & (FPScale - 1)) / FPScaleFloat;
644   Записывает в OutputLeft[OutputSampleIndex] значение FMath::Lerp(InputLeft[LowerSampleIndex], InputLeft[UpperSampleIndex], Alpha)
645   Записывает в OutputRight[OutputSampleIndex] значение FMath::Lerp(InputRight[LowerSampleIndex], InputRight[UpperSampleIndex], Alpha)
647   Обновляет InputFrameIndexFP операцией += с TargetFrameRatioFP
650 Записывает в OutInputFrameIndexFP значение InputFrameIndexFP
651 Записывает в OutInputFrameRatioFP значение InputFrameRatioFP
```

<a id="sym-1551624"></a>

## Audio::FSampleBufferReader::FSampleBufferReader

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 8 · function

```
Audio::FSampleBufferReader::FSampleBufferReader()
```

AST · строки 8–36

```
9 Инициализирует — : BufferPtr(nullptr) , BufferNumSamples(0) , BufferNumFrames(0) , BufferSampleRate(0) , BufferNumChannels(0) , FadeFrames(512) , FadeValue(0.0f) , FadeIncrement(1.0f / (float)FadeFrames) , DeviceSampleRate(0.0f) , BasePitch(1.0f) , PitchScale(1.0f) , CurrentFrameIndex(0) , NextFrameIndex(0) , AlphaLerp(0.0f) , CurrentBufferFrameIndexInterpolated(0.0) , PlaybackProgress(0.0f) , ScrubAnchorFrame(0.0) , ScrubMinFrame(0.0) , ScrubMaxFrame(0.0) , ScrubWidthFrames(0.0) , CurrentSeekTime(0.0f) , CurrentScrubWidthSec(0.0f) , CurrentSeekType(ESeekType::FromBeginning) , bWrap(false) , bIsScrubMode(false) , bIsFinished(false)
35 Пустое тело функции.
```

<a id="sym-1551625"></a>

## Audio::FSampleBufferReader::~FSampleBufferReader

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 38 · function

```
Audio::FSampleBufferReader::~FSampleBufferReader()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1551626"></a>

## Audio::FSampleBufferReader::Init

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 42 · function

```
void Audio::FSampleBufferReader::Init(const int32 InSampleRate)
```

AST · строки 42–71

```
44 Записывает в DeviceSampleRate значение InSampleRate
46 Записывает в BufferPtr значение nullptr
47 Записывает в BufferNumSamples значение 0
48 Записывает в BufferNumFrames значение 0
49 Записывает в BufferSampleRate значение 0
50 Записывает в BufferNumChannels значение 0
52 Записывает в CurrentFrameIndex значение 0
53 Записывает в NextFrameIndex значение 0
54 Записывает в AlphaLerp значение 0.0f
56 Вызывает Pitch.Init(DeviceSampleRate)
57 Вызывает Pitch.SetValue(1.0, 0.0f)
59 Записывает в BasePitch значение 1.0f
61 Записывает в bIsFinished значение false
62 Записывает в CurrentBufferFrameIndexInterpolated значение 0.0
63 Записывает в ScrubAnchorFrame значение 0.0
64 Записывает в ScrubMinFrame значение 0.0
65 Записывает в ScrubMaxFrame значение 0.0
68 Записывает в bIsScrubMode значение false
69 Записывает в ScrubWidthFrames значение 0.1 * DeviceSampleRate
70 Записывает в PlaybackProgress значение 0.0f
```

<a id="sym-1551627"></a>

## Audio::FSampleBufferReader::SetBuffer

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 73 · function

```
void Audio::FSampleBufferReader::SetBuffer(const int16 * InBufferPtr,const int32 InNumBufferSamples,const int32 InNumChannels,const int32 InBufferSampleRate)
```

AST · строки 73–93

```
76 Вызывает Init(InBufferSampleRate)
78 Записывает в BufferPtr значение InBufferPtr
79 Записывает в BufferNumSamples значение InNumBufferSamples
80 Записывает в BufferNumChannels значение InNumChannels
81 Записывает в BufferSampleRate значение InBufferSampleRate
82 Записывает в BufferNumFrames значение BufferNumSamples / BufferNumChannels
85 Записывает в BasePitch значение BufferSampleRate / DeviceSampleRate
88 Вызывает Pitch.SetValueInterrupt(PitchScale * BasePitch)
90 Записывает в bIsFinished значение false
92 Вызывает UpdateScrubMinAndMax()
```

<a id="sym-1551628"></a>

## Audio::FSampleBufferReader::ClearBuffer

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 95 · function

```
void Audio::FSampleBufferReader::ClearBuffer()
```

AST · строки 95–102

```
97 Записывает в BufferPtr значение nullptr
98 Записывает в BufferNumSamples значение 0
99 Записывает в BufferNumChannels значение 0
100 Записывает в BufferSampleRate значение 0
101 Записывает в BufferNumFrames значение 0
```

<a id="sym-1551629"></a>

## Audio::FSampleBufferReader::UpdateSeekFrame

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 104 · function

```
void Audio::FSampleBufferReader::UpdateSeekFrame()
```

AST · строки 104–145

```
106 Если (BufferPtr)
108   Вызывает check(BufferNumChannels > 0)
109   Объявляет — const float CurrentSeekFrame = ((float)BufferSampleRate * CurrentSeekTime);
111   Если (CurrentSeekType == ESeekType::FromBeginning)
113     Записывает в CurrentBufferFrameIndexInterpolated значение (double)CurrentSeekFrame
115   Иначе
115     Если (CurrentSeekType == ESeekType::FromEnd)
117       Записывает в CurrentBufferFrameIndexInterpolated значение (double)(BufferNumFrames - CurrentSeekFrame - 1)
119     Иначе
121       Обновляет CurrentBufferFrameIndexInterpolated операцией += с (double)CurrentSeekFrame
124   Если (bWrap)
126     Цикл с условием — while (CurrentBufferFrameIndexInterpolated >= (double)BufferNumFrames)
128       Обновляет CurrentBufferFrameIndexInterpolated операцией -= с (double)BufferNumFrames
131     Цикл с условием — while (CurrentBufferFrameIndexInterpolated < 0.0)
133       Обновляет CurrentBufferFrameIndexInterpolated операцией += с (double)BufferNumFrames
136     Вызывает check(CurrentBufferFrameIndexInterpolated >= 0.0 && CurrentBufferFrameIndexInterpolated < (double)BufferNumFrames)
138   Иначе
140     Записывает в CurrentBufferFrameIndexInterpolated значение FMath::Clamp(CurrentBufferFrameIndexInterpolated, 0.0, (double)BufferNumFrames)
144 Записывает в ScrubAnchorFrame значение CurrentBufferFrameIndexInterpolated
```

<a id="sym-1551630"></a>

## Audio::FSampleBufferReader::SeekTime

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 147 · function

```
void Audio::FSampleBufferReader::SeekTime(const float InTimeSec,const ESeekType::Type InSeekType,const bool bInWrap)
```

AST · строки 147–162

```
149 Записывает в CurrentSeekTime значение InTimeSec
150 Записывает в CurrentSeekType значение InSeekType
151 Записывает в bWrap значение bInWrap
153 Если (bIsScrubMode)
155   Вызывает UpdateSeekFrame()
156   Вызывает UpdateScrubMinAndMax()
158 Иначе
160   Вызывает UpdateSeekFrame()
```

<a id="sym-1551631"></a>

## Audio::FSampleBufferReader::SetScrubTimeWidth

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 164 · function

```
void Audio::FSampleBufferReader::SetScrubTimeWidth(const float InScrubTimeWidthSec)
```

AST · строки 164–169

```
166 Записывает в CurrentScrubWidthSec значение InScrubTimeWidthSec
168 Вызывает UpdateScrubMinAndMax()
```

<a id="sym-1551632"></a>

## Audio::FSampleBufferReader::SetPitch

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 171 · function

```
void Audio::FSampleBufferReader::SetPitch(const float InPitch,const float InterpolationTimeSec)
```

AST · строки 171–175

```
173 Записывает в PitchScale значение InPitch
174 Вызывает Pitch.SetValue(PitchScale * BasePitch, InterpolationTimeSec)
```

<a id="sym-1551633"></a>

## Audio::FSampleBufferReader::SetScrubMode

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 177 · function

```
void Audio::FSampleBufferReader::SetScrubMode(const bool bInIsScrubMode)
```

AST · строки 177–185

```
179 Записывает в bIsScrubMode значение bInIsScrubMode
182 Записывает в ScrubAnchorFrame значение CurrentBufferFrameIndexInterpolated
183 Вызывает UpdateSeekFrame()
184 Вызывает UpdateScrubMinAndMax()
```

<a id="sym-1551634"></a>

## Audio::FSampleBufferReader::UpdateScrubMinAndMax

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 187 · function

```
void Audio::FSampleBufferReader::UpdateScrubMinAndMax()
```

AST · строки 187–202

```
189 Вызывает UpdateSeekFrame()
191 Если (BufferNumFrames > 0)
193   Записывает в ScrubWidthFrames значение (double)(DeviceSampleRate * FMath::Max(CurrentScrubWidthSec, 0.001f))
194   Записывает в ScrubWidthFrames значение FMath::Min((double)(BufferNumFrames - 1), ScrubWidthFrames)
197   Записывает в ScrubWidthFrames значение FMath::Max(ScrubWidthFrames, (double)2*FadeFrames)
199   Записывает в ScrubMinFrame значение ScrubAnchorFrame - 0.5 * ScrubWidthFrames
200   Записывает в ScrubMaxFrame значение ScrubAnchorFrame + 0.5 * ScrubWidthFrames
```

<a id="sym-1551635"></a>

## Audio::FSampleBufferReader::GetSampleValue

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 204 · function

```
float Audio::FSampleBufferReader::GetSampleValue(const int16 * InBuffer,const int32 SampleIndex)
```

AST · строки 204–208

```
206 Объявляет — int16 PCMSampleValue = InBuffer[SampleIndex];
207 Возвращает (float)PCMSampleValue / 32767.0f
```

<a id="sym-1551636"></a>

## Audio::FSampleBufferReader::Generate

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 210 · function

```
bool Audio::FSampleBufferReader::Generate(float * OutAudioBuffer,const int32 NumFrames,const int32 OutChannels,const bool bInWrap)
```

AST · строки 210–352

```
213 Объявляет — const int32 NumSamples = NumFrames * OutChannels;
214 Если (!HasBuffer() || bIsFinished)
216   Вызывает FMemory::Memzero(OutAudioBuffer, NumSamples * sizeof(float))
217   Возвращает false
220 Ветка препроцессора — #if 0
221   Объявляет — static FSineOsc SineOsc(48000.0f, 440.0f, 0.2f);
223   Объявляет — int32 SampleIndex = 0;
224   Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
226     Объявляет — const float Value = 0.1f * SineOsc.ProcessAudio();
227     Цикл — for (int32 Channel = 0; Channel < OutChannels; ++Channel)
229       Записывает в OutAudioBuffer[SampleIndex++] значение Value
232   Ветка препроцессора — #else
235     Объявляет — const bool bDoWrap = bInWrap || bIsScrubMode;
237     Объявляет — int32 OutSampleIndex = 0;
238     Цикл — for (int32 i = 0; i < NumFrames && !bIsFinished; ++i)
240       Объявляет — float CurrentPitch = Pitch.GetNextValue();
243       Если (FMath::IsNearlyZero(CurrentPitch))
245         Записывает в CurrentPitch значение SMALL_NUMBER
249       Если (CurrentPitch > 0.0f)
251         Записывает в CurrentFrameIndex значение FMath::FloorToInt(CurrentBufferFrameIndexInterpolated)
252         Записывает в NextFrameIndex значение CurrentFrameIndex + 1
253         Записывает в AlphaLerp значение CurrentBufferFrameIndexInterpolated - (double)CurrentFrameIndex
254         Если (!bIsScrubMode && !bWrap)
256           Если (NextFrameIndex >= BufferNumFrames)
258             Записывает в bIsFinished значение true
262       Иначе
264         Записывает в CurrentFrameIndex значение FMath::CeilToInt(CurrentBufferFrameIndexInterpolated)
265         Записывает в NextFrameIndex значение CurrentFrameIndex - 1
266         Записывает в AlphaLerp значение (double)CurrentFrameIndex - CurrentBufferFrameIndexInterpolated
267         Если (!bIsScrubMode && !bWrap)
269           Если (NextFrameIndex < 0)
271             Записывает в bIsFinished значение true
276       Если (!bIsFinished)
279         Если (bWrap || bIsScrubMode)
281           Объявляет — int32 MinWrapFrame = 0;
282           Объявляет — int32 MaxWrapFrame = BufferNumFrames;
283           Если (bIsScrubMode)
285             Записывает в MinWrapFrame значение ScrubMinFrame
286             Записывает в MaxWrapFrame значение ScrubMaxFrame
289           Если (CurrentPitch > 0.0f && NextFrameIndex >= MaxWrapFrame)
291             Записывает в NextFrameIndex значение MinWrapFrame
292             Записывает в CurrentFrameIndex значение (int32)(MaxWrapFrame - 1.0f)
293             Записывает в CurrentBufferFrameIndexInterpolated значение FMath::Fmod(CurrentBufferFrameIndexInterpolated, 1.0) + (double)(NextFrameIndex)
295           Иначе
295             Если (NextFrameIndex < MinWrapFrame)
297               Записывает в NextFrameIndex значение (int32)(MaxWrapFrame - 1)
298               Записывает в CurrentFrameIndex значение (int32)MinWrapFrame
299               Записывает в CurrentBufferFrameIndexInterpolated значение FMath::Fmod(CurrentBufferFrameIndexInterpolated, 1.0) + (double)NextFrameIndex
302           Записывает в CurrentFrameIndex значение FMath::CeilToInt(CurrentBufferFrameIndexInterpolated)
303           Записывает в NextFrameIndex значение CurrentFrameIndex - 1
304           Записывает в AlphaLerp значение (double)CurrentFrameIndex - CurrentBufferFrameIndexInterpolated
306           Записывает в FadeValue значение 1.0f
307           Объявляет — int32 MaxFadeInFrame = MinWrapFrame + FadeFrames;
308           Если (CurrentFrameIndex >= MinWrapFrame && CurrentFrameIndex < MaxFadeInFrame)
310             Записывает в FadeValue значение (float)(CurrentFrameIndex - MinWrapFrame) / FadeFrames
312           Иначе
312             Если (CurrentFrameIndex >= MaxWrapFrame - FadeFrames && CurrentFrameIndex < MaxWrapFrame)
314               Записывает в FadeValue значение 1.0f - (float)(CurrentFrameIndex - (MaxWrapFrame - FadeFrames)) / FadeFrames
317         Иначе
319           Записывает в FadeValue значение 1.0f
322         Если (OutChannels == BufferNumChannels)
324           Цикл — for (int32 Channel = 0; Channel < BufferNumChannels; ++Channel)
326             Записывает в OutAudioBuffer[OutSampleIndex++] значение FadeValue * GetSampleValueForChannel(Channel)
329         Иначе
329           Если (OutChannels == 1 && BufferNumChannels == 2)
331             Объявляет — float LeftChannel = FadeValue * GetSampleValueForChannel(0);
332             Объявляет — float RightChannel = FadeValue * GetSampleValueForChannel(1);
333             Записывает в OutAudioBuffer[OutSampleIndex++] значение 0.5f * (LeftChannel + RightChannel)
335           Иначе
335             Если (OutChannels == 2 && BufferNumChannels == 1)
337               Объявляет — float Sample = FadeValue * GetSampleValueForChannel(0);
338               Записывает в OutAudioBuffer[OutSampleIndex++] значение 0.5f * Sample
339               Записывает в OutAudioBuffer[OutSampleIndex++] значение 0.5f * Sample
342         Обновляет CurrentBufferFrameIndexInterpolated операцией += с CurrentPitch
346 Если (OutSampleIndex < NumSamples)
348   Вызывает FMemory::Memzero(&OutAudioBuffer[OutSampleIndex], (NumSamples - OutSampleIndex) * sizeof(float))
351 Возвращает bIsFinished
```

<a id="sym-1551637"></a>

## Audio::WrapIndex

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 354 · function

```
int32 Audio::WrapIndex(int32 Value,int32 Max)
```

AST · строки 354–365

```
356 Если (Value < 0)
358   Обновляет Value операцией += с Max
360 Иначе
360   Если (Value >= Max)
362     Обновляет Value операцией -= с Max
364 Возвращает Value
```

<a id="sym-1551638"></a>

## Audio::FSampleBufferReader::GetSampleValueForChannel

Source/Runtime/SignalProcessing/Private/SampleBufferReader.cpp, строка 367 · function

```
float Audio::FSampleBufferReader::GetSampleValueForChannel(const int32 Channel)
```

AST · строки 367–386

```
369 Если (BufferPtr)
372   Объявляет — int32 WrappedCurrentFrameIndex = WrapIndex(CurrentFrameIndex, BufferNumFrames);
373   Объявляет — int32 WrappedNextFrameIndex = WrapIndex(NextFrameIndex, BufferNumFrames);
376   Записывает в PlaybackProgress значение ((float)WrappedCurrentFrameIndex) / BufferSampleRate
378   Объявляет — const int32 CurrentBufferSampleIndex = BufferNumChannels * WrappedCurrentFrameIndex + Channel;
379   Объявляет — const int32 NextBufferSampleIndex = BufferNumChannels * WrappedNextFrameIndex + Channel;
381   Объявляет — const float CurrentSampleValue = GetSampleValue(BufferPtr, CurrentBufferSampleIndex);
382   Объявляет — const float NextSampleValue = GetSampleValue(BufferPtr, NextBufferSampleIndex);
383   Возвращает FMath::Lerp(CurrentSampleValue, NextSampleValue, AlphaLerp)
385 Возвращает 0.0f
```

<a id="sym-1551639"></a>

## Audio::GetFloatSampleValue

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 7 · function

```
float Audio::GetFloatSampleValue(const float InSampleValue)
```

AST · строки 7–10

```
9 Возвращает InSampleValue
```

<a id="sym-1551640"></a>

## Audio::GetFloatSampleValue

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 12 · function

```
float Audio::GetFloatSampleValue(const int16 InSampleValue)
```

AST · строки 12–15

```
14 Возвращает (float)InSampleValue / 32767.0f
```

<a id="sym-1551641"></a>

## Audio::FSampleRateConverter::FSampleRateConverter

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 20 · function

```
Audio::FSampleRateConverter::FSampleRateConverter()
```

AST · строки 20–32

```
21 Инициализирует — : CurrentFrameIndex(0) , NextFrameIndex(1) , FrameAlpha(0.0f) , NumChannels(0) , SampleRateRatio(1.0f) , TargetSampleRateRatio(1.0f) , SampleRatioDelta(0.0f) , NumSampleRatioFrameTicks(0) , CurrentSampleRatioFrameTick(0) , bUsePreviousChunkFrame(false)
31 Пустое тело функции.
```

<a id="sym-1551642"></a>

## Audio::FSampleRateConverter::~FSampleRateConverter

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 34 · function

```
Audio::FSampleRateConverter::~FSampleRateConverter()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1551643"></a>

## Audio::FSampleRateConverter::Init

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 36 · function

```
void Audio::FSampleRateConverter::Init(const float InSampleRateRatio,const int32 InNumChannels)
```

AST · строки 36–49

```
38 Записывает в CurrentFrameIndex значение 0
39 Записывает в NextFrameIndex значение 1
40 Записывает в FrameAlpha значение 0.0f
42 Вызывает SetSampleRateRatio(InSampleRateRatio, 0)
44 Записывает в NumChannels значение InNumChannels
46 Записывает в bUsePreviousChunkFrame значение false
47 Вызывает PreviousChunkFrame.Reset()
48 Вызывает PreviousChunkFrame.AddZeroed(NumChannels)
```

<a id="sym-1551644"></a>

## Audio::FSampleRateConverter::SetSampleRateRatio

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 51 · function

```
void Audio::FSampleRateConverter::SetSampleRateRatio(const float InSampleRateRatio,const int32 NumInterpolationFrames)
```

AST · строки 51–67

```
53 Записывает в NumSampleRatioFrameTicks значение FMath::Max(NumInterpolationFrames, 0)
54 Записывает в CurrentSampleRatioFrameTick значение 0
56 Если (NumSampleRatioFrameTicks == 0)
58   Записывает в SampleRateRatio значение InSampleRateRatio
59   Записывает в TargetSampleRateRatio значение SampleRateRatio
60   Записывает в SampleRatioDelta значение 0.0f
62 Иначе
64   Записывает в SampleRatioDelta значение (InSampleRateRatio - SampleRateRatio) / NumSampleRatioFrameTicks
65   Записывает в TargetSampleRateRatio значение InSampleRateRatio
```

<a id="sym-1551645"></a>

## Audio::FSampleRateConverter::ProcessChunkImpl

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 70 · function

```
int32 Audio::FSampleRateConverter::ProcessChunkImpl(const T * InBufferChunk,const int32 InNumSamples,const int32 RequestedFrames,TArray<float> & OutBuffer)
```

AST · строки 70–173

```
73 Вызывает OutBuffer.Reset()
77 Если (NumChannels == 0 || InNumSamples < NumChannels)
80   Возвращает 0
83 Объявляет — const int32 NumInputFrames = InNumSamples / NumChannels;
86 Объявляет — const int32 FramesToProcess = FMath::Min(NumInputFrames, RequestedFrames);
88 Объявляет — int32 NumFramesGenerated = 0;
91 Цикл с условием — while (NextFrameIndex < NumInputFrames)
94   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
96     Объявляет — float CurrentSample = 0.0f;
100     Если (bUsePreviousChunkFrame)
102       Записывает в CurrentSample значение PreviousChunkFrame[Channel]
104     Иначе
106       Объявляет — const int32 CurrentSampleIndex = NumChannels * CurrentFrameIndex + Channel;
107       Записывает в CurrentSample значение GetFloatSampleValue(InBufferChunk[CurrentSampleIndex])
110     Объявляет — const int32 NextSampleIndex = NumChannels * NextFrameIndex + Channel;
111     Объявляет — float NextSample = GetFloatSampleValue(InBufferChunk[NextSampleIndex]);
113     Объявляет — float OutSample = FMath::Lerp(CurrentSample, NextSample, FrameAlpha);
114     Вызывает OutBuffer.Add(OutSample)
117   Операция — ++NumFramesGenerated
120   Обновляет FrameAlpha операцией += с SampleRateRatio
123   Если (CurrentSampleRatioFrameTick < NumSampleRatioFrameTicks)
125     Обновляет SampleRateRatio операцией += с SampleRatioDelta
126     Операция — CurrentSampleRatioFrameTick++
128   Иначе
131     Записывает в SampleRateRatio значение TargetSampleRateRatio
136   Объявляет — int32 FrameAlphaRounded = (int32)FrameAlpha;
137   Если (FrameAlphaRounded > 0)
140     Записывает в bUsePreviousChunkFrame значение false
142     Обновляет CurrentFrameIndex операцией += с FrameAlphaRounded
143     Записывает в NextFrameIndex значение CurrentFrameIndex + 1
146     Обновляет FrameAlpha операцией -= с (float)FrameAlphaRounded
147     Вызывает check(FrameAlpha < 1.0f && FrameAlpha >= 0.0f)
154 Если (CurrentFrameIndex < NumInputFrames && NextFrameIndex >= NumInputFrames)
156   Записывает в bUsePreviousChunkFrame значение true
157   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
159     Объявляет — const int32 CurrentSampleIndex = NumChannels * CurrentFrameIndex + Channel;
160     Записывает в PreviousChunkFrame[Channel] значение GetFloatSampleValue(InBufferChunk[CurrentFrameIndex])
166 Если (CurrentFrameIndex >= NumInputFrames)
168   Обновляет CurrentFrameIndex операцией -= с NumInputFrames
169   Записывает в NextFrameIndex значение CurrentFrameIndex + 1
172 Возвращает NumFramesGenerated
```

<a id="sym-1551646"></a>

## Audio::FSampleRateConverter::ProcessFullbufferImpl

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 176 · function

```
int32 Audio::FSampleRateConverter::ProcessFullbufferImpl(const T * InBuffer,const int32 InNumSamples,TArray<float> & OutBuffer)
```

AST · строки 176–180

```
178 Объявляет — int32 NumFrames = InNumSamples / NumChannels;
179 Возвращает ProcessChunkImpl(InBuffer, InNumSamples, NumFrames, OutBuffer)
```

<a id="sym-1551647"></a>

## Audio::FSampleRateConverter::ProcessChunk

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 182 · function

```
int32 Audio::FSampleRateConverter::ProcessChunk(const int16 * BufferChunk,const int32 NumSamples,const int32 RequestedFrames,TArray<float> & OutBuffer)
```

Возвращает результат ProcessChunkImpl с аргументами BufferChunk, NumSamples, RequestedFrames, OutBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает ProcessChunkImpl(BufferChunk, NumSamples, RequestedFrames, OutBuffer)
```

<a id="sym-1551648"></a>

## Audio::FSampleRateConverter::ProcessChunk

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 187 · function

```
int32 Audio::FSampleRateConverter::ProcessChunk(const float * BufferChunk,const int32 NumSamples,const int32 RequestedFrames,TArray<float> & OutBuffer)
```

Возвращает результат ProcessChunkImpl с аргументами BufferChunk, NumSamples, RequestedFrames, OutBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает ProcessChunkImpl(BufferChunk, NumSamples, RequestedFrames, OutBuffer)
```

<a id="sym-1551649"></a>

## Audio::FSampleRateConverter::ProcessFullbuffer

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 192 · function

```
int32 Audio::FSampleRateConverter::ProcessFullbuffer(const int16 * InBuffer,const int32 InNumSamples,TArray<float> & OutBuffer)
```

Возвращает результат ProcessFullbufferImpl с аргументами InBuffer, InNumSamples, OutBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает ProcessFullbufferImpl(InBuffer, InNumSamples, OutBuffer)
```

<a id="sym-1551650"></a>

## Audio::FSampleRateConverter::ProcessFullbuffer

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 197 · function

```
int32 Audio::FSampleRateConverter::ProcessFullbuffer(const float * InBuffer,const int32 InNumSamples,TArray<float> & OutBuffer)
```

Возвращает результат ProcessFullbufferImpl с аргументами InBuffer, InNumSamples, OutBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает ProcessFullbufferImpl(InBuffer, InNumSamples, OutBuffer)
```

<a id="sym-1551651"></a>

## Audio::ISampleRateConverter::CreateSampleRateConverter

Source/Runtime/SignalProcessing/Private/SampleRateConverter.cpp, строка 220 · function

```
ISampleRateConverter * Audio::ISampleRateConverter::CreateSampleRateConverter()
```

AST · строки 220–223

```
222 Возвращает new Audio::FSampleRateConverter()
```

<a id="sym-1551652"></a>

## Audio::FSignalProcessingModule::StartupModule

Source/Runtime/SignalProcessing/Private/SignalProcessingModule.cpp, строка 22 · function

```
void Audio::FSignalProcessingModule::StartupModule()
```

AST · строки 22–29

```
25 Вызывает IModularFeatures::Get().RegisterModularFeature(IFFTAlgorithmFactory::GetModularFeatureName(), &VectorFFTAlgorithmFactory)
28 Вызывает IModularFeatures::Get().RegisterModularFeature(IConvolutionAlgorithmFactory::GetModularFeatureName(), &UniformPartitionConvolutionFactory)
```

<a id="sym-1551653"></a>

## Audio::FSignalProcessingModule::ShutdownModule

Source/Runtime/SignalProcessing/Private/SignalProcessingModule.cpp, строка 31 · function

```
void Audio::FSignalProcessingModule::ShutdownModule()
```

AST · строки 31–38

```
34 Вызывает IModularFeatures::Get().UnregisterModularFeature(IFFTAlgorithmFactory::GetModularFeatureName(), &VectorFFTAlgorithmFactory)
37 Вызывает IModularFeatures::Get().UnregisterModularFeature(IConvolutionAlgorithmFactory::GetModularFeatureName(), &UniformPartitionConvolutionFactory)
```

<a id="sym-1551654"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/SignalProcessing/Private/SignalProcessingModule.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY(LogSignalProcessing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1551655"></a>

## IMPLEMENT_MODULE

Source/Runtime/SignalProcessing/Private/SignalProcessingModule.cpp, строка 44 · prototype

```
IMPLEMENT_MODULE(Audio::FSignalProcessingModule,SignalProcessing)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1551656"></a>

## Audio::FSineOsc::FSineOsc

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 7 · function

```
Audio::FSineOsc::FSineOsc()
```

AST · строки 7–17

```
8 Инициализирует — : SampleRate(0) , FrequencyHz(440.0f) , B1(0.0f) , B2(0.0f) , Yn_1(0.0f) , Yn_2(0.0f) , Scale(1.0f) , Add(0.0f)
16 Пустое тело функции.
```

<a id="sym-1551657"></a>

## Audio::FSineOsc::FSineOsc

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 19 · function

```
Audio::FSineOsc::FSineOsc(const int32 InSampleRate,const float InFrequencyHz,const float InScale,const float InAdd)
```

AST · строки 19–30

```
20 Инициализирует — : SampleRate(0) , FrequencyHz(440.0f) , B1(0.0f) , B2(0.0f) , Yn_1(0.0f) , Yn_2(0.0f) , Scale(InScale) , Add(InAdd)
29 Вызывает Init(InSampleRate, InFrequencyHz)
```

<a id="sym-1551658"></a>

## Audio::FSineOsc::~FSineOsc

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 32 · function

```
Audio::FSineOsc::~FSineOsc()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1551659"></a>

## Audio::FSineOsc::Init

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 36 · function

```
void Audio::FSineOsc::Init(const int32 InSampleRate,const float InFrequencyHz,const float InScale,const float InAdd)
```

AST · строки 36–48

```
38 Вызывает check(InSampleRate > 0)
39 Вызывает check(InFrequencyHz > 0.0f)
41 Записывает в Scale значение InScale
42 Записывает в Add значение InAdd
44 Записывает в SampleRate значение InSampleRate
46 Записывает в FrequencyHz значение -1.0f
47 Вызывает SetFrequency(InFrequencyHz)
```

<a id="sym-1551660"></a>

## Audio::FSineOsc::SetScale

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 50 · function

```
void Audio::FSineOsc::SetScale(const float InScale)
```

Выполняет присваивание Scale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в Scale значение InScale
```

<a id="sym-1551661"></a>

## Audio::FSineOsc::SetAdd

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 55 · function

```
void Audio::FSineOsc::SetAdd(const float InAdd)
```

Выполняет присваивание Add из InAdd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в Add значение InAdd
```

<a id="sym-1551662"></a>

## Audio::FSineOsc::SetFrequency

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 60 · function

```
void Audio::FSineOsc::SetFrequency(const float InFrequencyHz)
```

AST · строки 60–102

```
62 Вызывает check(SampleRate > 0)
64 Если (FrequencyHz == InFrequencyHz)
66   Завершает вызов без значения
69 Записывает в FrequencyHz значение InFrequencyHz
72 Объявляет — const float OmegaT = 2.0f * PI * FrequencyHz / SampleRate;
75 Записывает в B1 значение -2.0f * FMath::Cos(OmegaT)
76 Записывает в B2 значение 1.0f
80 Записывает в Yn_1 значение FMath::Clamp(Yn_1, -1.0f, 1.0f)
83 Объявляет — const float OmegaTPrev = FMath::Asin(Yn_1);
86 Объявляет — float N = OmegaTPrev / FMath::Max(OmegaT, SMALL_NUMBER);
89 Если (Yn_1 > Yn_2)
92   Обновляет N операцией -= с 1.0f
95 Иначе
98   Обновляет N операцией += с 1.0f
101 Записывает в Yn_2 значение FMath::Sin(N * OmegaT)
```

<a id="sym-1551663"></a>

## Audio::FSineOsc::GetFrequency

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 104 · function

```
float Audio::FSineOsc::GetFrequency() const
```

AST · строки 104–107

```
106 Возвращает FrequencyHz
```

<a id="sym-1551664"></a>

## Audio::FSineOsc::ProcessAudio

Source/Runtime/SignalProcessing/Private/SinOsc.cpp, строка 109 · function

```
float Audio::FSineOsc::ProcessAudio()
```

AST · строки 109–119

```
113 Объявляет — const float Yn = -B1 * Yn_1 - B2 * Yn_2;
116 Записывает в Yn_2 значение Yn_1
117 Записывает в Yn_1 значение Yn
118 Возвращает Scale * Yn + Add
```

<a id="sym-1551665"></a>

## Audio::FSineWaveTableOsc::FSineWaveTableOsc

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 9 · function

```
Audio::FSineWaveTableOsc::FSineWaveTableOsc()
```

Передаёт управление SetFrequencyHz с аргументами FrequencyHz. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает SetFrequencyHz(FrequencyHz)
```

<a id="sym-1551666"></a>

## Audio::FSineWaveTableOsc::~FSineWaveTableOsc

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 14 · function

```
Audio::FSineWaveTableOsc::~FSineWaveTableOsc()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1551667"></a>

## Audio::FSineWaveTableOsc::Init

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 18 · function

```
void Audio::FSineWaveTableOsc::Init(const float InSampleRate,const float InFrequencyHz,const float InPhase)
```

AST · строки 18–27

```
20 Записывает в SampleRate значение FMath::Clamp(InSampleRate, 0.0f, InSampleRate)
21 Записывает в FrequencyHz значение FMath::Clamp(InFrequencyHz, 0.0f, InFrequencyHz)
22 Записывает в InitialPhase значение FMath::Clamp(InPhase, 0.0f, 1.0f)
23 Записывает в InstantaneousPhase значение InitialPhase
25 Вызывает Reset()
26 Вызывает UpdatePhaseIncrement()
```

<a id="sym-1551668"></a>

## Audio::FSineWaveTableOsc::SetSampleRate

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 29 · function

```
void Audio::FSineWaveTableOsc::SetSampleRate(const float InSampleRate)
```

AST · строки 29–33

```
31 Записывает в SampleRate значение FMath::Clamp(InSampleRate, 0.0f, InSampleRate)
31 Операция — ;
32 Вызывает UpdatePhaseIncrement()
```

<a id="sym-1551669"></a>

## Audio::FSineWaveTableOsc::Reset

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 35 · function

```
void Audio::FSineWaveTableOsc::Reset()
```

AST · строки 35–42

```
37 Записывает в ReadIndex значение InitialPhase * WaveTableBuffer.Num()
38 Цикл с условием — while (ReadIndex >= WaveTableBuffer.Num())
40   Обновляет ReadIndex операцией -= с WaveTableBuffer.Num()
```

<a id="sym-1551670"></a>

## Audio::FSineWaveTableOsc::SetFrequencyHz

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 44 · function

```
void Audio::FSineWaveTableOsc::SetFrequencyHz(const float InFrequencyHz)
```

AST · строки 44–48

```
46 Записывает в FrequencyHz значение FMath::Clamp(InFrequencyHz, 0.0f, InFrequencyHz)
46 Операция — ;
47 Вызывает UpdatePhaseIncrement()
```

<a id="sym-1551671"></a>

## Audio::FSineWaveTableOsc::SetPhase

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 50 · function

```
void Audio::FSineWaveTableOsc::SetPhase(const float InPhase)
```

AST · строки 50–69

```
52 Объявляет — float ClampedInPhase = FMath::Clamp(InPhase, 0.0f, 1.0f);
53 Если (!FMath::IsNearlyEqual(ClampedInPhase, InitialPhase))
55   Объявляет — float PhaseDiff = ClampedInPhase - InitialPhase;
57   Записывает в InstantaneousPhase значение ClampedInPhase
59   Обновляет ReadIndex операцией += с PhaseDiff * WaveTableBuffer.Num()
60   Цикл с условием — while (ReadIndex >= WaveTableBuffer.Num())
62     Обновляет ReadIndex операцией -= с WaveTableBuffer.Num()
64   Цикл с условием — while (ReadIndex < 0.0f)
66     Обновляет ReadIndex операцией += с WaveTableBuffer.Num()
```

<a id="sym-1551672"></a>

## Audio::FSineWaveTableOsc::UpdatePhaseIncrement

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 71 · function

```
void Audio::FSineWaveTableOsc::UpdatePhaseIncrement()
```

AST · строки 71–74

```
73 Записывает в PhaseIncrement значение (float)WaveTableBuffer.Num() * FrequencyHz / (float)SampleRate
```

<a id="sym-1551673"></a>

## Audio::FSineWaveTableOsc::Generate

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 76 · function

```
void Audio::FSineWaveTableOsc::Generate(float * OutBuffer,const int32 NumSamples)
```

AST · строки 76–116

```
79 Объявляет — const float HalfNumSamples = FMath::Max(1.f, static_cast<float>(NumSamples / 2));
80 Объявляет — float PhaseShiftTrianglePeak = 0.0f;
81 Объявляет — bool InterpolatePhase = !FMath::IsNearlyEqual(InitialPhase, InstantaneousPhase);
82 Если (InterpolatePhase)
84   Объявляет — float PhaseDiff = InstantaneousPhase - InitialPhase;
85   Записывает в PhaseShiftTrianglePeak значение PhaseDiff * 2 / NumSamples
86   Записывает в InitialPhase значение InstantaneousPhase
89 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
92   Объявляет — const int32 ReadIndexPrev = FMath::Clamp((int32)ReadIndex, 0, WaveTableBuffer.Num() - 1);
93   Объявляет — const float Alpha = FMath::Clamp(ReadIndex - (float)ReadIndexPrev, 0.f, 1.f);
95   Объявляет — const int32 ReadIndexNext = (ReadIndexPrev + 1) % WaveTableBuffer.Num();
96   Записывает в OutBuffer[SampleIndex] значение FMath::Lerp(WaveTableBuffer[ReadIndexPrev], WaveTableBuffer[ReadIndexNext], Alpha)
99   Если (InterpolatePhase)
102     Объявляет — float BlockFraction = static_cast<float>(SampleIndex);
103     Объявляет — float PhaseShift = PhaseShiftTrianglePeak * FMath::Abs((FMath::Abs(1.f - BlockFraction / HalfNumSamples) - 1.f));
104     Обновляет ReadIndex операцией += с PhaseIncrement + PhaseShift
106   Иначе
108     Обновляет ReadIndex операцией += с PhaseIncrement
111   Цикл с условием — while (ReadIndex >= WaveTableBuffer.Num())
113     Обновляет ReadIndex операцией -= с WaveTableBuffer.Num()
```

<a id="sym-1551674"></a>

## Audio::FSineWaveTableOsc::GetWaveTable

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 118 · function

```
const TArray<float> & Audio::FSineWaveTableOsc::GetWaveTable()
```

Границы Ctags · строки 118–136

```
120 Объявляет — auto MakeSineTable = []() -> const TArray<float> { // Generate the table TArray<float> WaveTable; WaveTable.AddUninitialized(SINE_WAVE_TABLE_SIZE); float* WaveTableData = WaveTable.GetData(); for (int32 i = 0; i < SINE_WAVE_TABLE_SIZE; ++i) { float Phase = (float)i / SINE_WAVE_TABLE_SIZE; WaveTableData[i] = FMath::Sin(Phase * 2.f * PI); } return WaveTable; };
134 Объявляет — static const TArray<float> SineWaveTable = MakeSineTable();
135 Возвращает SineWaveTable
```

<a id="sym-1551675"></a>

## Audio::FSineWaveTableOsc::GetWaveTable::__anon944d862c0102

Source/Runtime/SignalProcessing/Private/SineWaveTableOsc.cpp, строка 121 · function

```
const TArray<float> Audio::FSineWaveTableOsc::GetWaveTable::__anon944d862c0102()
```

Лямбда AST · строки 121–132

```
120 Захват лямбды — []
123 Объявляет — TArray<float> WaveTable;
124 Вызывает WaveTable.AddUninitialized(SINE_WAVE_TABLE_SIZE)
125 Объявляет — float* WaveTableData = WaveTable.GetData();
126 Цикл — for (int32 i = 0; i < SINE_WAVE_TABLE_SIZE; ++i)
128   Объявляет — float Phase = (float)i / SINE_WAVE_TABLE_SIZE;
129   Записывает в WaveTableData[i] значение FMath::Sin(Phase * 2.f * PI)
131 Возвращает WaveTable
```

<a id="sym-1551676"></a>

## Audio::FSpectrumBandExtractor::FBandSpec::FBandSpec

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 37 · function

```
Audio::FSpectrumBandExtractor::FBandSpec::FBandSpec(const FBandSettings & InBandSettings,const FSpectrumBandExtractorSettings & InSettings,const FSpectrumBandExtractorSpectrumSettings & InSpectrumSettings,int32 InOutIndex)
```

AST · строки 37–43

```
38 Инициализирует — : FBandSettings(InBandSettings) , OutIndex(InOutIndex) , PowerSpectrumScale(1.f)
42 Вызывает FBandSpec::Update(InSettings, InSpectrumSettings)
```

<a id="sym-1551677"></a>

## Audio::FSpectrumBandExtractor::FBandSpec::~FBandSpec

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 45 · function

```
Audio::FSpectrumBandExtractor::FBandSpec::~FBandSpec()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1551678"></a>

## Audio::FSpectrumBandExtractor::FBandSpec::Update

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 49 · function

```
void Audio::FSpectrumBandExtractor::FBandSpec::Update(const FSpectrumBandExtractorSettings & InSettings,const FSpectrumBandExtractorSpectrumSettings & InSpectrumSettings)
```

AST · строки 49–77

```
51 Записывает в PowerSpectrumScale значение 1.f
52 Объявляет — float FloatFFTSize = FMath::Max(static_cast<float>(InSpectrumSettings.FFTSize), 1.f);
54 Выбор ветви — switch (InSpectrumSettings.FFTScaling)
56   Ветка EFFTScaling::MultipliedByFFTSize
57     Записывает в PowerSpectrumScale значение 1.f / (FloatFFTSize * FloatFFTSize)
58     Выходит из ближайшего цикла или switch — break;
60   Ветка EFFTScaling::MultipliedBySqrtFFTSize
61     Записывает в PowerSpectrumScale значение 1.f / FloatFFTSize
62     Выходит из ближайшего цикла или switch — break;
64   Ветка EFFTScaling::DividedByFFTSize
65     Записывает в PowerSpectrumScale значение FloatFFTSize * FloatFFTSize
66     Выходит из ближайшего цикла или switch — break;
68   Ветка EFFTScaling::DividedBySqrtFFTSize
69     Записывает в PowerSpectrumScale значение FloatFFTSize
70     Выходит из ближайшего цикла или switch — break;
72   Ветка EFFTScaling::None
73   Ветка default
74     Записывает в PowerSpectrumScale значение 1.f
75     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551679"></a>

## Audio::FSpectrumBandExtractor::FBandSpec::UpdateOutputFromPowerSpectrum

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 80 · function

```
void Audio::FSpectrumBandExtractor::FBandSpec::UpdateOutputFromPowerSpectrum(const float * InputBuffer,int32 InNum,float * OutputBuffer,int32 OutNum) const
```

AST · строки 80–86

```
82 Вызывает check(OutIndex >= 0)
83 Вызывает check(OutIndex < OutNum)
85 Записывает в OutputBuffer[OutIndex] значение ExtractFromPowerSpectrum(InputBuffer, InNum) * PowerSpectrumScale
```

<a id="sym-1551680"></a>

## Audio::FSpectrumBandExtractor::FBandSpec::ExtractFromPowerSpectrum

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 88 · prototype

```
float Audio::FSpectrumBandExtractor::FBandSpec::ExtractFromPowerSpectrum(const float * InputBuffer,int32 InNum) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1551681"></a>

## Audio::FSpectrumBandExtractor::FNNBandSpec::Update

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 100 · function

```
void Audio::FSpectrumBandExtractor::FNNBandSpec::Update(const FSpectrumBandExtractorSettings & InSettings,const FSpectrumBandExtractorSpectrumSettings & InSpectrumSettings)
```

AST · строки 100–110

```
103 Вызывает FBandSpec::Update(InSettings, InSpectrumSettings)
106 Объявляет — const int32 MaxSpectrumIndex = InSpectrumSettings.FFTSize / 2;
107 Объявляет — const float Position = CenterFrequency / FMath::Max(InSpectrumSettings.SampleRate, 1.f) * InSpectrumSettings.FFTSize;
108 Записывает в Index значение FMath::RoundToInt(Position)
109 Записывает в Index значение FMath::Clamp(Index, 0, MaxSpectrumIndex)
```

<a id="sym-1551682"></a>

## Audio::FSpectrumBandExtractor::FNNBandSpec::ExtractFromPowerSpectrum

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 112 · function

```
float Audio::FSpectrumBandExtractor::FNNBandSpec::ExtractFromPowerSpectrum(const float * InputBuffer,int32 InNum) const
```

AST · строки 112–117

```
114 Объявляет — int32 SafeIndex = FMath::Clamp(Index, 0, InNum);
116 Возвращает InputBuffer[SafeIndex]
```

<a id="sym-1551683"></a>

## Audio::FSpectrumBandExtractor::FLerpBandSpec::Update

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 135 · function

```
void Audio::FSpectrumBandExtractor::FLerpBandSpec::Update(const FSpectrumBandExtractorSettings & InSettings,const FSpectrumBandExtractorSpectrumSettings & InSpectrumSettings)
```

AST · строки 135–151

```
138 Вызывает FBandSpec::Update(InSettings, InSpectrumSettings)
141 Объявляет — const int32 MaxSpectrumIndex = InSpectrumSettings.FFTSize / 2;
142 Объявляет — const float Position = CenterFrequency / FMath::Max(InSpectrumSettings.SampleRate, 1.f) * InSpectrumSettings.FFTSize;
144 Записывает в LowerIndex значение FMath::FloorToInt(Position)
145 Записывает в UpperIndex значение LowerIndex + 1
146 Записывает в Alpha значение Position - LowerIndex
148 Записывает в LowerIndex значение FMath::Clamp(LowerIndex, 0, MaxSpectrumIndex)
149 Записывает в UpperIndex значение FMath::Clamp(UpperIndex, 0, MaxSpectrumIndex)
150 Записывает в Alpha значение FMath::Clamp(Alpha, 0.f, 1.f)
```

<a id="sym-1551684"></a>

## Audio::FSpectrumBandExtractor::FLerpBandSpec::ExtractFromPowerSpectrum

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 153 · function

```
float Audio::FSpectrumBandExtractor::FLerpBandSpec::ExtractFromPowerSpectrum(const float * InputBuffer,int32 InNum) const
```

AST · строки 153–159

```
155 Объявляет — int32 SafeLowerIndex = FMath::Clamp(LowerIndex, 0, InNum);
156 Объявляет — int32 SafeUpperIndex = FMath::Clamp(UpperIndex, 0, InNum);
158 Возвращает FMath::Lerp<float>(InputBuffer[SafeLowerIndex], InputBuffer[SafeUpperIndex], Alpha)
```

<a id="sym-1551685"></a>

## Audio::FSpectrumBandExtractor::FQuadraticBandSpec::Update

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 186 · function

```
void Audio::FSpectrumBandExtractor::FQuadraticBandSpec::Update(const FSpectrumBandExtractorSettings & InSettings,const FSpectrumBandExtractorSpectrumSettings & InSpectrumSettings)
```

AST · строки 186–211

```
189 Вызывает FBandSpec::Update(InSettings, InSpectrumSettings)
191 Записывает в QFactor значение FMath::Clamp(QFactor, 0.0001f, 10000.f)
194 Объявляет — const int32 MaxSpectrumIndex = InSpectrumSettings.FFTSize / 2;
195 Объявляет — const float Position = CenterFrequency / FMath::Max(InSpectrumSettings.SampleRate, 1.f) * InSpectrumSettings.FFTSize;
197 Записывает в MidIndex значение FMath::RoundToInt(Position)
198 Записывает в LowerIndex значение MidIndex - 1
199 Записывает в UpperIndex значение MidIndex + 1
202 Объявляет — float RelativePosition = Position - LowerIndex;
204 Записывает в LowerWeight значение ((RelativePosition - 1.f) * (RelativePosition - 2.f)) / 2.f
205 Записывает в MidWeight значение (RelativePosition * (RelativePosition - 2.f)) / -1.f
206 Записывает в UpperWeight значение (RelativePosition * (RelativePosition - 1.f)) / 2.f
208 Записывает в LowerIndex значение FMath::Clamp(LowerIndex, 0, MaxSpectrumIndex)
209 Записывает в MidIndex значение FMath::Clamp(MidIndex, 0, MaxSpectrumIndex)
210 Записывает в UpperIndex значение FMath::Clamp(UpperIndex, 0, MaxSpectrumIndex)
```

<a id="sym-1551686"></a>

## Audio::FSpectrumBandExtractor::FQuadraticBandSpec::ExtractFromPowerSpectrum

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 213 · function

```
float Audio::FSpectrumBandExtractor::FQuadraticBandSpec::ExtractFromPowerSpectrum(const float * InputBuffer,int32 InNum) const
```

AST · строки 213–224

```
215 Объявляет — int32 SafeLowerIndex = FMath::Clamp(LowerIndex, 0, InNum);
216 Объявляет — int32 SafeMidIndex = FMath::Clamp(MidIndex, 0, InNum);
217 Объявляет — int32 SafeUpperIndex = FMath::Clamp(UpperIndex, 0, InNum);
219 Объявляет — const float LowerValue = InputBuffer[SafeLowerIndex];
220 Объявляет — const float MidValue = InputBuffer[SafeMidIndex];
221 Объявляет — const float UpperValue = InputBuffer[SafeUpperIndex];
223 Возвращает (LowerValue * LowerWeight) + (MidValue * MidWeight) + (UpperValue * UpperWeight)
```

<a id="sym-1551687"></a>

## Audio::FSpectrumBandExtractor::FCQTBandSpec::Update

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 242 · function

```
void Audio::FSpectrumBandExtractor::FCQTBandSpec::Update(const FSpectrumBandExtractorSettings & InSettings,const FSpectrumBandExtractorSpectrumSettings & InSpectrumSettings)
```

AST · строки 242–267

```
245 Вызывает FBandSpec::Update(InSettings, InSpectrumSettings)
248 Объявляет — const int32 MaxSpectrumIndex = InSpectrumSettings.FFTSize / 2;
249 Объявляет — const float Position = CenterFrequency / FMath::Max(InSpectrumSettings.SampleRate, 1.f) * InSpectrumSettings.FFTSize;
250 Объявляет — FPseudoConstantQBandSettings CQTBandSettings;
251 Записывает в CQTBandSettings.CenterFreq значение CenterFrequency
252 Записывает в CQTBandSettings.BandWidth значение FMath::Max(SMALL_NUMBER, CenterFrequency / FMath::Max(SMALL_NUMBER, QFactor))
253 Записывает в CQTBandSettings.FFTSize значение InSpectrumSettings.FFTSize
254 Записывает в CQTBandSettings.SampleRate значение FMath::Max(1.f, InSpectrumSettings.SampleRate)
255 Записывает в CQTBandSettings.Normalization значение EPseudoConstantQNormalization::EqualEnergy
257 Записывает в StartIndex значение 0
258 Вызывает Weights.Reset()
259 Вызывает WorkBuffer.Reset()
261 Вызывает FPseudoConstantQ::FillArrayWithConstantQBand(CQTBandSettings, Weights, StartIndex)
263 Если (Weights.Num() > 0)
265   Вызывает WorkBuffer.AddUninitialized(Weights.Num())
```

<a id="sym-1551688"></a>

## Audio::FSpectrumBandExtractor::FCQTBandSpec::ExtractFromPowerSpectrum

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 269 · function

```
float Audio::FSpectrumBandExtractor::FCQTBandSpec::ExtractFromPowerSpectrum(const float * InputBuffer,int32 InNum) const
```

AST · строки 269–292

```
271 Объявляет — int32 SafeStartIndex = FMath::Clamp(StartIndex, 0, InNum);
273 Если (ensure((SafeStartIndex + Weights.Num()) <= InNum))
276   Объявляет — float Value = 0.f;
277   Объявляет — int32 NumWeights = Weights.Num();
279   Если (NumWeights > 0)
281     Вызывает check(NumWeights == WorkBuffer.Num())
282     Вызывает FMemory::Memcpy(WorkBuffer.GetData(), &InputBuffer[SafeStartIndex], NumWeights * sizeof(float))
284     Вызывает ArrayMultiplyInPlace(Weights, WorkBuffer)
285     Вызывает ArraySum(WorkBuffer, Value)
288   Возвращает Value
291 Возвращает 0.f
```

<a id="sym-1551689"></a>

## Audio::FSpectrumBandExtractor::FAutoRange::FAutoRange

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 307 · function

```
Audio::FSpectrumBandExtractor::FAutoRange::FAutoRange(float InAttackTime=0.5f,float InReleaseTime=30.f)
```

AST · строки 307–316

```
308 Инициализирует — : CurrentMinimum(0.f) , CurrentMaximum(0.f) , AttackTimeConstant(1.f) , ReleaseTimeConstant(1.f) , bAreCurrentValuesValid(false)
314 Вызывает SetAttackTime(InAttackTime)
315 Вызывает SetReleaseTime(InReleaseTime)
```

<a id="sym-1551690"></a>

## Audio::FSpectrumBandExtractor::FAutoRange::Set

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 318 · function

```
void Audio::FSpectrumBandExtractor::FAutoRange::Set(float InMinimum,float InMaximum)
```

AST · строки 318–323

```
320 Записывает в CurrentMinimum значение InMinimum
321 Записывает в CurrentMaximum значение InMaximum
322 Записывает в bAreCurrentValuesValid значение true
```

<a id="sym-1551691"></a>

## Audio::FSpectrumBandExtractor::FAutoRange::Update

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 326 · function

```
void Audio::FSpectrumBandExtractor::FAutoRange::Update(float InMinimumValue,float InMaximumValue,float InTimeDelta)
```

AST · строки 326–366

```
328 Если (bAreCurrentValuesValid)
330   Записывает в InTimeDelta значение FMath::Max(0.f, InTimeDelta)
334   Объявляет — const float AttackCoef = InTimeDelta * AttackTimeConstant;
335   Объявляет — const float ReleaseCoef = InTimeDelta * ReleaseTimeConstant;
337   Объявляет — const float MaxDiff = InMaximumValue - CurrentMaximum;
339   Если (MaxDiff > 0.f)
341     Обновляет CurrentMaximum операцией += с MaxDiff * AttackCoef
343   Иначе
345     Обновляет CurrentMaximum операцией += с MaxDiff * ReleaseCoef
348   Объявляет — const float MinDiff = InMinimumValue - CurrentMinimum;
350   Если (MinDiff < 0.f)
352     Обновляет CurrentMinimum операцией += с MinDiff * AttackCoef
354   Иначе
356     Обновляет CurrentMinimum операцией += с MinDiff * ReleaseCoef
360 Иначе
363   Вызывает Set(InMinimumValue, InMaximumValue)
```

<a id="sym-1551692"></a>

## Audio::FSpectrumBandExtractor::FAutoRange::Normalize

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 369 · function

```
void Audio::FSpectrumBandExtractor::FAutoRange::Normalize(TArrayView<float> InValues) const
```

AST · строки 369–379

```
372 Вызывает ArrayClampInPlace(InValues, CurrentMinimum, CurrentMaximum)
374 Вызывает ArraySubtractByConstantInPlace(InValues, CurrentMinimum)
376 Объявляет — float Range = FMath::Max(SMALL_NUMBER, CurrentMaximum - CurrentMinimum);
378 Вызывает ArrayMultiplyByConstantInPlace(InValues, 1.f / Range)
```

<a id="sym-1551693"></a>

## Audio::FSpectrumBandExtractor::FAutoRange::SetAttackTime

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 381 · function

```
void Audio::FSpectrumBandExtractor::FAutoRange::SetAttackTime(float InAttackTime)
```

AST · строки 381–385

```
384 Записывает в AttackTimeConstant значение 0.9f / FMath::Max(0.001f, InAttackTime)
```

<a id="sym-1551694"></a>

## Audio::FSpectrumBandExtractor::FAutoRange::SetReleaseTime

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 387 · function

```
void Audio::FSpectrumBandExtractor::FAutoRange::SetReleaseTime(float InReleaseTime)
```

AST · строки 387–391

```
390 Записывает в ReleaseTimeConstant значение 0.9f / FMath::Max(0.001f, InReleaseTime)
```

<a id="sym-1551695"></a>

## Audio::FSpectrumBandExtractor::FSpectrumBandExtractor

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 397 · function

```
Audio::FSpectrumBandExtractor::FSpectrumBandExtractor(const FSpectrumBandExtractorSettings & InSettings)
```

AST · строки 397–403

```
398 Инициализирует — : Settings(InSettings) , LastTimestamp(0)
401 Вызывает AutoRange.SetAttackTime(Settings.AutoRangeAttackTimeInSeconds)
402 Вызывает AutoRange.SetReleaseTime(Settings.AutoRangeReleaseTimeInSeconds)
```

<a id="sym-1551696"></a>

## Audio::FSpectrumBandExtractor::SetSettings

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 405 · function

```
void Audio::FSpectrumBandExtractor::SetSettings(const FSpectrumBandExtractorSettings & InSettings)
```

AST · строки 405–410

```
407 Записывает в Settings значение InSettings
408 Вызывает AutoRange.SetAttackTime(Settings.AutoRangeAttackTimeInSeconds)
409 Вызывает AutoRange.SetReleaseTime(Settings.AutoRangeReleaseTimeInSeconds)
```

<a id="sym-1551697"></a>

## Audio::FSpectrumBandExtractor::SetSpectrumSettings

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 412 · function

```
void Audio::FSpectrumBandExtractor::SetSpectrumSettings(const FSpectrumBandExtractorSpectrumSettings & InSpectrumSettings)
```

AST · строки 412–424

```
414 Объявляет — bool bSpectrumSettingsChanged = (SpectrumSettings != InSpectrumSettings);
415 Записывает в SpectrumSettings значение InSpectrumSettings
417 Если (bSpectrumSettingsChanged)
422   Вызывает UpdateBandSpecs()
```

<a id="sym-1551698"></a>

## Audio::FSpectrumBandExtractor::RemoveAllBands

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 427 · function

```
void Audio::FSpectrumBandExtractor::RemoveAllBands()
```

AST · строки 427–433

```
429 Вызывает NNBandSpecs.Reset()
430 Вызывает LerpBandSpecs.Reset()
431 Вызывает QuadraticBandSpecs.Reset()
432 Вызывает CQTBandSpecs.Reset()
```

<a id="sym-1551699"></a>

## Audio::FSpectrumBandExtractor::GetNumBands

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 436 · function

```
int32 Audio::FSpectrumBandExtractor::GetNumBands() const
```

AST · строки 436–444

```
438 Объявляет — int32 Num = NNBandSpecs.Num();
439 Обновляет Num операцией += с LerpBandSpecs.Num()
440 Обновляет Num операцией += с QuadraticBandSpecs.Num()
441 Обновляет Num операцией += с CQTBandSpecs.Num()
443 Возвращает Num
```

<a id="sym-1551700"></a>

## Audio::FSpectrumBandExtractor::AddBand

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 446 · function

```
void Audio::FSpectrumBandExtractor::AddBand(const FBandSettings & InBandSettings)
```

AST · строки 446–467

```
448 Выбор ветви — switch (InBandSettings.Type)
450   Ветка EBandType::NearestNeighbor
451     Вызывает AddBand<FNNBandSpec>(NNBandSpecs, InBandSettings)
452     Выходит из ближайшего цикла или switch — break;
454   Ветка EBandType::Lerp
455     Вызывает AddBand<FLerpBandSpec>(LerpBandSpecs, InBandSettings)
456     Выходит из ближайшего цикла или switch — break;
458   Ветка EBandType::Quadratic
459     Вызывает AddBand<FQuadraticBandSpec>(QuadraticBandSpecs, InBandSettings)
460     Выходит из ближайшего цикла или switch — break;
462   Ветка EBandType::ConstantQ
463   Ветка default
464     Вызывает AddBand<FCQTBandSpec>(CQTBandSpecs, InBandSettings)
465     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551701"></a>

## Audio::FSpectrumBandExtractor::ExtractBands

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 471 · function

```
void Audio::FSpectrumBandExtractor::ExtractBands(const FAlignedFloatBuffer & InComplexBuffer,double InTimestamp,TArray<float> & OutValues)
```

AST · строки 471–519

```
473 Объявляет — const int32 NumComplex = InComplexBuffer.Num();
475 Объявляет — float TimeDelta = FMath::Max(0.0f, static_cast<float>(InTimestamp - LastTimestamp));
476 Записывает в LastTimestamp значение InTimestamp
478 Вызывает check(NumComplex == (SpectrumSettings.FFTSize + 2))
480 Вызывает OutValues.Reset()
481 Вызывает OutValues.AddZeroed(GetNumBands())
483 Вызывает PowerSpectrum.Reset()
484 Если (NumComplex > 1)
486   Вызывает PowerSpectrum.AddUninitialized(NumComplex / 2)
490 Вызывает ArrayComplexToPower(InComplexBuffer, PowerSpectrum)
492 Вызывает ExtractBands(PowerSpectrum, NNBandSpecs, OutValues)
493 Вызывает ExtractBands(PowerSpectrum, LerpBandSpecs, OutValues)
494 Вызывает ExtractBands(PowerSpectrum, QuadraticBandSpecs, OutValues)
495 Вызывает ExtractBands(PowerSpectrum, CQTBandSpecs, OutValues)
497 Вызывает ApplyMetric(OutValues)
499 Если (Settings.bDoAutoRange)
501   Вызывает Normalize(OutValues)
503   Объявляет — float* MinimumValuePtr = Algo::MinElement(OutValues);
504   Объявляет — float* MaximumValuePtr = Algo::MaxElement(OutValues);
506   Объявляет — float MinimumValue = MinimumValuePtr == nullptr ? 0.f : *MinimumValuePtr;
507   Объявляет — float MaximumValue = MaximumValuePtr == nullptr ? 0.f : *MaximumValuePtr;
509   Вызывает AutoRange.Update(MinimumValue, MaximumValue, TimeDelta)
511   Вызывает AutoRange.Normalize(OutValues)
513 Иначе
513   Если (Settings.bDoNormalize)
515     Вызывает Normalize(OutValues)
517     Вызывает ArrayClampInPlace(OutValues, 0.f, 1.f)
```

<a id="sym-1551702"></a>

## Audio::FSpectrumBandExtractor::AddBand

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 525 · function

```
T & Audio::FSpectrumBandExtractor::AddBand(TArray<T> & InBandSpecs,const FBandSettings & InBandSettings)
```

Границы Ctags · строки 525–533

```
527 Объявляет — int32 OutIndex = GetNumBands();
529 Объявляет — T BandSpec(InBandSettings, Settings, SpectrumSettings, OutIndex);
530 Вызывает BandSpec.Update(Settings, SpectrumSettings)
532 Возвращает InBandSpecs.Add_GetRef(MoveTemp(BandSpec))
```

<a id="sym-1551703"></a>

## Audio::FSpectrumBandExtractor::UpdateBandSpecs

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 537 · function

```
void Audio::FSpectrumBandExtractor::UpdateBandSpecs(TArray<T> & InSpecs)
```

AST · строки 537–543

```
539 Перебор — for (T& BandSpec : InSpecs)
541   Вызывает BandSpec.Update(Settings, SpectrumSettings)
```

<a id="sym-1551704"></a>

## Audio::FSpectrumBandExtractor::UpdateBandSpecs

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 546 · function

```
void Audio::FSpectrumBandExtractor::UpdateBandSpecs()
```

AST · строки 546–552

```
548 Вызывает UpdateBandSpecs<FNNBandSpec>(NNBandSpecs)
549 Вызывает UpdateBandSpecs<FLerpBandSpec>(LerpBandSpecs)
550 Вызывает UpdateBandSpecs<FQuadraticBandSpec>(QuadraticBandSpecs)
551 Вызывает UpdateBandSpecs<FCQTBandSpec>(CQTBandSpecs)
```

<a id="sym-1551705"></a>

## Audio::FSpectrumBandExtractor::ExtractBands

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 555 · function

```
void Audio::FSpectrumBandExtractor::ExtractBands(const FAlignedFloatBuffer & InPowerSpectrum,const TArray<T> & InBandSpecs,TArray<float> & OutValues) const
```

AST · строки 555–566

```
557 Объявляет — float* OutData = OutValues.GetData();
558 Объявляет — int32 OutNum = OutValues.Num();
559 Объявляет — const float* InData = InPowerSpectrum.GetData();
560 Объявляет — int32 InNum = InPowerSpectrum.Num();
562 Перебор — for (const T& Spec : InBandSpecs)
564   Вызывает Spec.UpdateOutputFromPowerSpectrum(InData, InNum, OutData, OutNum)
```

<a id="sym-1551706"></a>

## Audio::FSpectrumBandExtractor::ApplyMetric

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 569 · function

```
void Audio::FSpectrumBandExtractor::ApplyMetric(TArray<float> & InValues) const
```

AST · строки 569–586

```
572 Выбор ветви — switch (Settings.Metric)
574   Ветка FSpectrumBandExtractorSettings::EMetric::Magnitude
575     Вызывает ArraySqrtInPlace(InValues)
576     Выходит из ближайшего цикла или switch — break;
578   Ветка FSpectrumBandExtractorSettings::EMetric::Decibel
579     Вызывает ArrayPowerToDecibelInPlace(InValues, Settings.DecibelNoiseFloor)
580     Выходит из ближайшего цикла или switch — break;
582   Ветка FSpectrumBandExtractorSettings::EMetric::Power
583   Ветка default
584     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551707"></a>

## Audio::FSpectrumBandExtractor::Normalize

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 588 · function

```
void Audio::FSpectrumBandExtractor::Normalize(TArray<float> & InValues) const
```

AST · строки 588–609

```
591 Если (FSpectrumBandExtractorSettings::EMetric::Decibel == Settings.Metric)
593   Перебор — for (float& Value : InValues)
595     Если (!FMath::IsFinite(Value))
597       Записывает в Value значение Settings.DecibelNoiseFloor
601   Вызывает ArrayClampMinInPlace(InValues, Settings.DecibelNoiseFloor)
603   Вызывает ArraySubtractByConstantInPlace(InValues, Settings.DecibelNoiseFloor)
605   Объявляет — float Range = FMath::Max(0.01f, -Settings.DecibelNoiseFloor);
607   Вызывает ArrayMultiplyByConstantInPlace(InValues, 1.f / Range)
```

<a id="sym-1551708"></a>

## Audio::ISpectrumBandExtractor::CreateSpectrumBandExtractor

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 627 · function

```
TUniquePtr<ISpectrumBandExtractor> Audio::ISpectrumBandExtractor::CreateSpectrumBandExtractor(const FSpectrumBandExtractorSettings & InSettings)
```

AST · строки 627–630

```
629 Возвращает MakeUnique<FSpectrumBandExtractor>(InSettings)
```

<a id="sym-1551709"></a>

## Audio::FSpectrumAnalyzer::FSpectrumAnalyzer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 632 · function

```
Audio::FSpectrumAnalyzer::FSpectrumAnalyzer()
```

AST · строки 632–644

```
633 Инициализирует — : CurrentSettings(FSpectrumAnalyzerSettings()) , bSettingsWereUpdated(false) , bIsInitialized(false) , SampleRate(0.0f) , Window(CurrentSettings.WindowType, (int32)CurrentSettings.FFTSize, 1, false) , SampleCounter(0) , InputQueue(FMath::Max((int32)CurrentSettings.FFTSize * 4, 4096)) , FrequencyBuffer((int32)CurrentSettings.FFTSize) , LockedBufferTimestamp(0) , LockedFrequencyVector(nullptr)
643 Пустое тело функции.
```

<a id="sym-1551710"></a>

## Audio::FSpectrumAnalyzer::FSpectrumAnalyzer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 646 · function

```
Audio::FSpectrumAnalyzer::FSpectrumAnalyzer(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

AST · строки 646–659

```
647 Инициализирует — : CurrentSettings(InSettings) , bSettingsWereUpdated(false) , bIsInitialized(true) , SampleRate(InSampleRate) , Window(InSettings.WindowType, (int32)InSettings.FFTSize, 1, false) , SampleCounter(0) , InputQueue(FMath::Max((int32)CurrentSettings.FFTSize * 4, 4096)) , FrequencyBuffer((int32)InSettings.FFTSize) , LockedBufferTimestamp(0) , LockedFrequencyVector(nullptr)
658 Вызывает ResetSettings()
```

<a id="sym-1551711"></a>

## Audio::FSpectrumAnalyzer::FSpectrumAnalyzer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 661 · function

```
Audio::FSpectrumAnalyzer::FSpectrumAnalyzer(float InSampleRate)
```

AST · строки 661–674

```
662 Инициализирует — : CurrentSettings(FSpectrumAnalyzerSettings()) , bSettingsWereUpdated(false) , bIsInitialized(true) , SampleRate(InSampleRate) , Window(CurrentSettings.WindowType, (int32)CurrentSettings.FFTSize, 1, false) , SampleCounter(0) , InputQueue(FMath::Max((int32)CurrentSettings.FFTSize * 4, 4096)) , FrequencyBuffer((int32)CurrentSettings.FFTSize) , LockedBufferTimestamp(0) , LockedFrequencyVector(nullptr)
673 Вызывает ResetSettings()
```

<a id="sym-1551712"></a>

## Audio::FSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 676 · function

```
void Audio::FSpectrumAnalyzer::Init(float InSampleRate)
```

AST · строки 676–680

```
678 Объявляет — FSpectrumAnalyzerSettings DefaultSettings = FSpectrumAnalyzerSettings();
679 Вызывает Init(DefaultSettings, InSampleRate)
```

<a id="sym-1551713"></a>

## Audio::FSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 682 · function

```
void Audio::FSpectrumAnalyzer::Init(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

AST · строки 682–693

```
684 Записывает в CurrentSettings значение InSettings
685 Записывает в bSettingsWereUpdated значение false
686 Записывает в SampleRate значение InSampleRate
687 Вызывает SampleCounter.Set(0)
688 Вызывает InputQueue.SetCapacity(FMath::Max((int32)CurrentSettings.FFTSize * 4, 4096))
689 Вызывает FrequencyBuffer.Reset((int32)CurrentSettings.FFTSize)
690 Вызывает ResetSettings()
692 Записывает в bIsInitialized значение true
```

<a id="sym-1551714"></a>

## Audio::FSpectrumAnalyzer::ResetSettings

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 695 · function

```
void Audio::FSpectrumAnalyzer::ResetSettings()
```

AST с фрагментами · строки 695–766

```
699 Если (LockedFrequencyVector != nullptr)
701   Завершает вызов без значения
704 Записывает в Window значение FWindow(CurrentSettings.WindowType, (int32)CurrentSettings.FFTSize, 1, false)
705 Записывает в FFTSize значение (int32) CurrentSettings.FFTSize
706 Объявляет — int32 Log2FFTSize = 9;
707 Если (FFTSize > 0)
710   Вызывает check(FMath::CountBits(FFTSize) == 1)
711   Записывает в Log2FFTSize значение FMath::CountTrailingZeros(FFTSize)
714 Вызывает AnalysisTimeDomainBuffer.Reset()
716 Если (FMath::IsNearlyZero(CurrentSettings.HopSize))
718   Записывает в HopInSamples значение GetCOLAHopSizeForWindow(CurrentSettings.WindowType, (uint32)CurrentSettings.FFTSize)
720 Иначе
722   Записывает в HopInSamples значение FMath::FloorToInt((float)CurrentSettings.FFTSize * CurrentSettings.HopSize)
726 Объявляет — FFFTSettings FFTSettings;
727 Записывает в FFTSettings.Log2Size значение Log2FFTSize
728 Записывает в FFTSettings.bArrays128BitAligned значение true
729 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
731 Записывает в FFT значение FFFTFactory::NewFFTAlgorithm(FFTSettings)
733 Если (!FFT.IsValid())
735   Если (FFFTFactory::AreFFTSettingsSupported(FFTSettings))
737     Вызывает UE_LOGF(LogSignalProcessing, Error, "Failed to create fft for supported settings.")
739   Иначе
741     Вызывает UE_LOGF(LogSignalProcessing, Warning, "FFT Settings are unsupported.")
743   Записывает в FFTScaling значение EFFTScaling::None
745   Если (FFTSize > 0)
747     Вызывает AnalysisTimeDomainBuffer.AddZeroed(FFTSize)
748     Вызывает FrequencyBuffer.Reset(FFTSize)
751 Иначе
753   Объявляет — int32 NumFFTInput = FFT->NumInputFloats();
754   Объявляет — int32 NumFFTOutput = FFT->NumOutputFloats();
755   Записывает в FFTScaling значение FFT->ForwardScaling()
757   Если (NumFFTInput > 0)
759     Вызывает AnalysisTimeDomainBuffer.AddUninitialized(NumFFTInput)
762   Вызывает FrequencyBuffer.Reset(NumFFTOutput)
765 Записывает в bSettingsWereUpdated значение false
```

<a id="sym-1551715"></a>

## Audio::FSpectrumAnalyzer::PerformInterpolation

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 768 · function

```
void Audio::FSpectrumAnalyzer::PerformInterpolation(const FAlignedFloatBuffer & InComplexBuffer,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod,const float InFreq,float & OutReal,float & OutImag)
```

AST · строки 768–843

```
770 Объявляет — const float* InComplexData = InComplexBuffer.GetData();
771 Объявляет — const int32 VectorLength = InComplexBuffer.Num();
772 Объявляет — const int32 NyquistPosition = VectorLength - 2;
774 Объявляет — const float Nyquist = SampleRate / 2.f;
778 Объявляет — const float NormalizedFreq = (InFreq / Nyquist);
779 Объявляет — float Position = InFreq >= 0 ? (NormalizedFreq * VectorLength) : 0.f;
781 Выбор ветви — switch (InMethod)
783   Ветка Audio::FSpectrumAnalyzer::EPeakInterpolationMethod::NearestNeighbor
785     Объявляет — int32 Index = FMath::RoundToInt(Position) & SpectrumAnalyzerIntrinsics::EvenNumberMask;
787     Записывает в Index значение FMath::Clamp(Index, 0, NyquistPosition)
789     Записывает в OutReal значение InComplexData[Index]
790     Записывает в OutImag значение InComplexData[Index + 1]
792     Выходит из ближайшего цикла или switch — break;
795   Ветка Audio::FSpectrumAnalyzer::EPeakInterpolationMethod::Linear
797     Объявляет — int32 LowerIndex = FMath::FloorToInt(Position) & SpectrumAnalyzerIntrinsics::EvenNumberMask;
798     Объявляет — int32 UpperIndex = LowerIndex + 2;
800     Записывает в LowerIndex значение FMath::Clamp(LowerIndex, 0, NyquistPosition)
801     Записывает в UpperIndex значение FMath::Clamp(UpperIndex, 0, NyquistPosition)
803     Объявляет — const float PositionFraction = Position - LowerIndex;
805     Объявляет — const float y1Real = InComplexData[LowerIndex];
806     Объявляет — const float y2Real = InComplexData[UpperIndex];
808     Записывает в OutReal значение FMath::Lerp<float>(y1Real, y1Real, PositionFraction)
810     Объявляет — const float y1Imag = InComplexData[LowerIndex + 1];
811     Объявляет — const float y2Imag = InComplexData[UpperIndex + 1];
813     Записывает в OutImag значение FMath::Lerp<float>(y1Imag, y2Imag, PositionFraction)
814     Выходит из ближайшего цикла или switch — break;
816   Ветка Audio::FSpectrumAnalyzer::EPeakInterpolationMethod::Quadratic
819     Объявляет — const int32 MidIndex = FMath::Clamp(FMath::RoundToInt(Position) & SpectrumAnalyzerIntrinsics::EvenNumberMask, 0, NyquistPosition);
820     Объявляет — const int32 LowerIndex = FMath::Max(0, MidIndex - 2);
821     Объявляет — const int32 UpperIndex = FMath::Min(NyquistPosition, MidIndex + 2);
823     Объявляет — const float y1Real = InComplexData[LowerIndex];
824     Объявляет — const float y2Real = InComplexData[MidIndex];
825     Объявляет — const float y3Real = InComplexData[UpperIndex];
827     Объявляет — const float InterpReal = (y3Real - y1Real) / (2.f * (2.f * y2Real - y1Real - y3Real));
829     Записывает в OutReal значение InterpReal
831     Объявляет — const float y1Imag = InComplexData[LowerIndex + 1];
832     Объявляет — const float y2Imag = InComplexData[MidIndex + 1];
833     Объявляет — const float y3Imag = InComplexData[UpperIndex + 1];
834     Объявляет — const float InterpImag = (y3Imag - y1Imag) / (2.f * (2.f * y2Imag - y1Imag - y3Imag));
836     Записывает в OutImag значение InterpImag
837     Выходит из ближайшего цикла или switch — break;
840   Ветка default
841     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1551716"></a>

## Audio::FSpectrumAnalyzer::SetSettings

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 845 · function

```
void Audio::FSpectrumAnalyzer::SetSettings(const FSpectrumAnalyzerSettings & InSettings)
```

AST · строки 845–849

```
847 Записывает в CurrentSettings значение InSettings
848 Записывает в bSettingsWereUpdated значение true
```

<a id="sym-1551717"></a>

## Audio::FSpectrumAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 851 · function

```
void Audio::FSpectrumAnalyzer::GetSettings(FSpectrumAnalyzerSettings & OutSettings)
```

Выполняет присваивание OutSettings из CurrentSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 851–854

```
853 Записывает в OutSettings значение CurrentSettings
```

<a id="sym-1551718"></a>

## Audio::FSpectrumAnalyzer::GetMagnitudeForFrequency

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 856 · function

```
float Audio::FSpectrumAnalyzer::GetMagnitudeForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod)
```

AST · строки 856–897

```
858 Если (!bIsInitialized)
860   Возвращает 0.f
863 Объявляет — const FAlignedFloatBuffer* OutVector = nullptr;
864 Объявляет — bool bShouldUnlockBuffer = true;
866 Если (LockedFrequencyVector)
868   Записывает в OutVector значение LockedFrequencyVector
869   Записывает в bShouldUnlockBuffer значение false
871 Иначе
873   Записывает в OutVector значение &FrequencyBuffer.LockMostRecentBuffer()
877 Если (OutVector)
879   Объявляет — float OutMagnitude = 0.0f;
881   Объявляет — float InterpolatedReal, InterpolatedImag;
882   Вызывает PerformInterpolation(*OutVector, InMethod, InFrequency, InterpolatedReal, InterpolatedImag)
884   Записывает в OutMagnitude значение FMath::Sqrt((InterpolatedReal * InterpolatedReal) + (InterpolatedImag * InterpolatedImag))
886   Если (bShouldUnlockBuffer)
888     Вызывает FrequencyBuffer.UnlockBuffer()
889     Записывает в LockedBufferTimestamp значение 0.0
892   Возвращает OutMagnitude
896 Возвращает 0.0f
```

<a id="sym-1551719"></a>

## Audio::FSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 899 · function

```
float Audio::FSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency(float InFrequency,EPeakInterpolationMethod InMethod)
```

AST · строки 899–909

```
901 Объявляет — float Norm = static_cast<uint16>(CurrentSettings.FFTSize) * 0.5f;
903 Если (Norm > 0.0f)
905   Возвращает GetMagnitudeForFrequency(InFrequency, InMethod) / Norm
908 Возвращает 0.f
```

<a id="sym-1551720"></a>

## Audio::FSpectrumAnalyzer::GetPhaseForFrequency

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 911 · function

```
float Audio::FSpectrumAnalyzer::GetPhaseForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod)
```

AST · строки 911–952

```
913 Если (!bIsInitialized)
915   Возвращает 0.f
918 Объявляет — const FAlignedFloatBuffer* OutVector = nullptr;
919 Объявляет — bool bShouldUnlockBuffer = true;
921 Если (LockedFrequencyVector)
923   Записывает в OutVector значение LockedFrequencyVector
924   Записывает в bShouldUnlockBuffer значение false
926 Иначе
928   Записывает в OutVector значение &FrequencyBuffer.LockMostRecentBuffer()
932 Если (OutVector)
934   Объявляет — float OutPhase = 0.0f;
936   Объявляет — float InterpolatedReal, InterpolatedImag;
937   Вызывает PerformInterpolation(*OutVector, InMethod, InFrequency, InterpolatedReal, InterpolatedImag)
939   Записывает в OutPhase значение FMath::Atan2(InterpolatedImag, InterpolatedReal)
941   Если (bShouldUnlockBuffer)
943     Вызывает FrequencyBuffer.UnlockBuffer()
944     Записывает в LockedBufferTimestamp значение 0.0
947   Возвращает OutPhase
951 Возвращает 0.0f
```

<a id="sym-1551721"></a>

## Audio::FSpectrumAnalyzer::GetBands

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 955 · function

```
void Audio::FSpectrumAnalyzer::GetBands(ISpectrumBandExtractor & InExtractor,TArray<float> & OutValues)
```

AST · строки 955–997

```
957 Вызывает OutValues.Reset()
959 Если (!bIsInitialized)
961   Завершает вызов без значения
964 Объявляет — const FAlignedFloatBuffer* AnalysisBuffer = nullptr;
965 Объявляет — bool bShouldUnlockBuffer = true;
967 Объявляет — FSpectrumBandExtractorSpectrumSettings ExtractorSettings;
968 Записывает в ExtractorSettings.SampleRate значение SampleRate
969 Записывает в ExtractorSettings.FFTSize значение FFTSize
970 Записывает в ExtractorSettings.FFTScaling значение FFTScaling
971 Записывает в ExtractorSettings.WindowType значение Window.GetWindowType()
974 Вызывает InExtractor.SetSpectrumSettings(ExtractorSettings)
976 Если (LockedFrequencyVector)
978   Записывает в AnalysisBuffer значение LockedFrequencyVector
979   Записывает в bShouldUnlockBuffer значение false
981 Иначе
983   Записывает в AnalysisBuffer значение &FrequencyBuffer.LockMostRecentBuffer(LockedBufferTimestamp)
987 Если (AnalysisBuffer)
989   Вызывает InExtractor.ExtractBands(*AnalysisBuffer, LockedBufferTimestamp, OutValues)
991   Если (bShouldUnlockBuffer)
993     Вызывает FrequencyBuffer.UnlockBuffer()
994     Записывает в LockedBufferTimestamp значение 0.0
```

<a id="sym-1551722"></a>

## Audio::FSpectrumAnalyzer::LockOutputBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 999 · function

```
void Audio::FSpectrumAnalyzer::LockOutputBuffer()
```

AST · строки 999–1013

```
1001 Если (!bIsInitialized)
1003   Завершает вызов без значения
1006 Если (LockedFrequencyVector != nullptr)
1008   Вызывает FrequencyBuffer.UnlockBuffer()
1009   Записывает в LockedBufferTimestamp значение 0.0
1012 Записывает в LockedFrequencyVector значение &FrequencyBuffer.LockMostRecentBuffer(LockedBufferTimestamp)
```

<a id="sym-1551723"></a>

## Audio::FSpectrumAnalyzer::UnlockOutputBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1015 · function

```
void Audio::FSpectrumAnalyzer::UnlockOutputBuffer()
```

AST · строки 1015–1028

```
1017 Если (!bIsInitialized)
1019   Завершает вызов без значения
1022 Если (LockedFrequencyVector != nullptr)
1024   Вызывает FrequencyBuffer.UnlockBuffer()
1025   Записывает в LockedFrequencyVector значение nullptr
1026   Записывает в LockedBufferTimestamp значение 0.0
```

<a id="sym-1551724"></a>

## Audio::FSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1030 · function

```
bool Audio::FSpectrumAnalyzer::PushAudio(const TSampleBuffer<float> & InBuffer)
```

AST · строки 1030–1034

```
1032 Вызывает check(InBuffer.GetNumChannels() == 1)
1033 Возвращает PushAudio(InBuffer.GetData(), InBuffer.GetNumSamples())
```

<a id="sym-1551725"></a>

## Audio::FSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1036 · function

```
bool Audio::FSpectrumAnalyzer::PushAudio(const float * InBuffer,int32 NumSamples)
```

AST · строки 1036–1041

```
1038 Вызывает SampleCounter.Add(NumSamples)
1040 Возвращает InputQueue.Push(InBuffer, NumSamples) == NumSamples
```

<a id="sym-1551726"></a>

## Audio::FSpectrumAnalyzer::PerformAnalysisIfPossible

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1043 · function

```
bool Audio::FSpectrumAnalyzer::PerformAnalysisIfPossible(bool bUseLatestAudio)
```

AST · строки 1043–1115

```
1045 Если (!IsInitialized())
1047   Возвращает false
1051 Если (bSettingsWereUpdated)
1053   Вызывает ResetSettings()
1057 Объявляет — FAlignedFloatBuffer& FFTOutput = FrequencyBuffer.StartWorkOnBuffer();
1061 Объявляет — uint32 RequiredSize = FMath::Max(FFTSize, HopInSamples);
1062 Если (InputQueue.Num() >= RequiredSize)
1064   Объявляет — int64 WindowSampleCenterIndex = 0;
1066   Объявляет — float* TimeDomainBuffer = AnalysisTimeDomainBuffer.GetData();
1068   Если (bUseLatestAudio)
1070     Записывает в WindowSampleCenterIndex значение SampleCounter.GetValue() - (FFTSize / 2)
1073     Вызывает InputQueue.SetNum((uint32)FFTSize)
1074     Вызывает InputQueue.Pop(TimeDomainBuffer, FFTSize)
1076   Иначе
1078     Записывает в WindowSampleCenterIndex значение SampleCounter.GetValue() - InputQueue.Num() + (FFTSize / 2)
1081     Вызывает InputQueue.Peek(TimeDomainBuffer, FFTSize)
1082     Вызывает InputQueue.Pop(HopInSamples)
1085   Объявляет — double Timestamp = static_cast<double>(WindowSampleCenterIndex) / FMath::Max(SampleRate, 1.f);
1088   Вызывает Window.ApplyToBuffer(TimeDomainBuffer)
1091   Если (FFT.IsValid())
1093     Вызывает check(AnalysisTimeDomainBuffer.Num() == FFT->NumInputFloats())
1094     Вызывает check(FFTOutput.Num() == FFT->NumOutputFloats())
1096     Вызывает FFT->ForwardRealToComplex(TimeDomainBuffer, FFTOutput.GetData())
1098   Иначе
1100     Если (FFTOutput.Num() > 0)
1102       Вызывает FMemory::Memset(FFTOutput.GetData(), 0, sizeof(float) * FFTOutput.Num())
1107   Вызывает FrequencyBuffer.StopWorkOnBuffer(Timestamp)
1109   Возвращает true
1111 Иначе
1113   Возвращает false
```

<a id="sym-1551727"></a>

## Audio::FSpectrumAnalyzer::IsInitialized

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1117 · function

```
bool Audio::FSpectrumAnalyzer::IsInitialized()
```

AST · строки 1117–1120

```
1119 Возвращает bIsInitialized
```

<a id="sym-1551728"></a>

## Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1124 · function

```
Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer()
```

AST · строки 1124–1128

```
1125 Инициализирует — : OutputIndex(0) , InputIndex(0)
1127 Пустое тело функции.
```

<a id="sym-1551729"></a>

## Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1130 · function

```
Audio::FSpectrumAnalyzerBuffer::FSpectrumAnalyzerBuffer(int32 InNum)
```

Передаёт управление Reset с аргументами InNum. Сам вызов записан как отдельная инструкция.

AST · строки 1130–1133

```
1132 Вызывает Reset(InNum)
```

<a id="sym-1551730"></a>

## Audio::FSpectrumAnalyzerBuffer::Reset

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1135 · function

```
void Audio::FSpectrumAnalyzerBuffer::Reset(int32 InNum)
```

AST · строки 1135–1158

```
1137 Объявляет — FScopeLock ScopeLock(&BufferIndicesCriticalSection);
1139 Операция — static_assert(SpectrumAnalyzerBufferSize > 2, "Please ensure that SpectrumAnalyzerBufferSize is greater than 2.");
1141 Вызывает ComplexBuffers.Reset()
1143 Цикл — for (int32 Index = 0; Index < SpectrumAnalyzerBufferSize; Index++)
1145   Объявляет — FAlignedFloatBuffer& Buffer = ComplexBuffers.Emplace_GetRef();
1147   Если (InNum > 0)
1149     Вызывает Buffer.AddZeroed(InNum)
1153 Вызывает Timestamps.Reset()
1154 Вызывает Timestamps.AddZeroed(SpectrumAnalyzerBufferSize)
1156 Записывает в InputIndex значение 0
1157 Записывает в OutputIndex значение 0
```

<a id="sym-1551731"></a>

## Audio::FSpectrumAnalyzerBuffer::IncrementInputIndex

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1160 · function

```
void Audio::FSpectrumAnalyzerBuffer::IncrementInputIndex()
```

AST · строки 1160–1171

```
1162 Объявляет — FScopeLock ScopeLock(&BufferIndicesCriticalSection);
1164 Записывает в InputIndex значение (InputIndex + 1) % SpectrumAnalyzerBufferSize
1165 Если (InputIndex == OutputIndex)
1167   Записывает в InputIndex значение (InputIndex + 1) % SpectrumAnalyzerBufferSize
1170 Вызывает check(InputIndex != OutputIndex)
```

<a id="sym-1551732"></a>

## Audio::FSpectrumAnalyzerBuffer::IncrementOutputIndex

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1173 · function

```
void Audio::FSpectrumAnalyzerBuffer::IncrementOutputIndex()
```

AST · строки 1173–1184

```
1175 Объявляет — FScopeLock ScopeLock(&BufferIndicesCriticalSection);
1177 Записывает в OutputIndex значение (OutputIndex + 1) % SpectrumAnalyzerBufferSize
1178 Если (InputIndex == OutputIndex)
1180   Записывает в OutputIndex значение (OutputIndex + 1) % SpectrumAnalyzerBufferSize
1183 Вызывает check(InputIndex != OutputIndex)
```

<a id="sym-1551733"></a>

## Audio::FSpectrumAnalyzerBuffer::StartWorkOnBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1186 · function

```
FAlignedFloatBuffer & Audio::FSpectrumAnalyzerBuffer::StartWorkOnBuffer()
```

Границы Ctags · строки 1186–1190

```
1188 Объявляет — FScopeLock ScopeLock(&BufferIndicesCriticalSection);
1189 Возвращает ComplexBuffers[InputIndex]
```

<a id="sym-1551734"></a>

## Audio::FSpectrumAnalyzerBuffer::StopWorkOnBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1192 · function

```
void Audio::FSpectrumAnalyzerBuffer::StopWorkOnBuffer(double InTimestamp)
```

AST · строки 1192–1197

```
1194 Объявляет — FScopeLock ScopeLock(&BufferIndicesCriticalSection);
1195 Записывает в Timestamps[InputIndex] значение InTimestamp
1196 Вызывает IncrementInputIndex()
```

<a id="sym-1551735"></a>

## Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1199 · function

```
const FAlignedFloatBuffer & Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer(double & OutTimestamp) const
```

Границы Ctags · строки 1199–1204

```
1201 Объявляет — FScopeLock ScopeLock(&BufferIndicesCriticalSection);
1202 Записывает в OutTimestamp значение Timestamps[OutputIndex]
1203 Возвращает ComplexBuffers[OutputIndex]
```

<a id="sym-1551736"></a>

## Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1206 · function

```
const FAlignedFloatBuffer & Audio::FSpectrumAnalyzerBuffer::LockMostRecentBuffer() const
```

Границы Ctags · строки 1206–1210

```
1208 Объявляет — FScopeLock ScopeLock(&BufferIndicesCriticalSection);
1209 Возвращает ComplexBuffers[OutputIndex]
```

<a id="sym-1551737"></a>

## Audio::FSpectrumAnalyzerBuffer::UnlockBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1212 · function

```
void Audio::FSpectrumAnalyzerBuffer::UnlockBuffer()
```

Передаёт управление IncrementOutputIndex без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1212–1215

```
1214 Вызывает IncrementOutputIndex()
```

<a id="sym-1551738"></a>

## Audio::FSpectrumAnalysisAsyncWorker::DoWork

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1218 · function

```
void Audio::FSpectrumAnalysisAsyncWorker::DoWork()
```

AST · строки 1218–1230

```
1220 Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
1222 Если (!bIsAbandoned)
1224   Объявляет — TSharedPtr<FSpectrumAnalyzer, ESPMode::ThreadSafe> AnalyzerSharedPtr = AnalyzerWeakPtr.Pin();
1225   Если (AnalyzerSharedPtr.IsValid())
1227     Вызывает AnalyzerSharedPtr->PerformAnalysisIfPossible(bUseLatestAudio)
```

<a id="sym-1551739"></a>

## Audio::FSpectrumAnalysisAsyncWorker::Abandon

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1232 · function

```
void Audio::FSpectrumAnalysisAsyncWorker::Abandon()
```

AST · строки 1232–1236

```
1234 Объявляет — FScopeLock AbandonLock(&NonAbandonableSection);
1235 Записывает в bIsAbandoned значение true
```

<a id="sym-1551740"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1238 · function

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer()
```

AST · строки 1238–1241

```
1239 Инициализирует — : Analyzer(MakeShared<FSpectrumAnalyzer, ESPMode::ThreadSafe>())
1240 Пустое тело функции.
```

<a id="sym-1551741"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1242 · function

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer(float InSampleRate)
```

AST · строки 1242–1245

```
1243 Инициализирует — : Analyzer(MakeShared<FSpectrumAnalyzer, ESPMode::ThreadSafe>(InSampleRate))
1244 Пустое тело функции.
```

<a id="sym-1551742"></a>

## Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1247 · function

```
Audio::FAsyncSpectrumAnalyzer::FAsyncSpectrumAnalyzer(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

AST · строки 1247–1250

```
1248 Инициализирует — : Analyzer(MakeShared<FSpectrumAnalyzer, ESPMode::ThreadSafe>(InSettings, InSampleRate))
1249 Пустое тело функции.
```

<a id="sym-1551743"></a>

## Audio::FAsyncSpectrumAnalyzer::~FAsyncSpectrumAnalyzer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1252 · function

```
Audio::FAsyncSpectrumAnalyzer::~FAsyncSpectrumAnalyzer()
```

AST · строки 1252–1266

```
1254 Если (AsyncAnalysisTask.IsValid())
1256   Если (!AsyncAnalysisTask->IsDone())
1258     Если (!AsyncAnalysisTask->Cancel())
1260       Объявляет — const bool bDoWorkOnThisThreadIfNotStarted = true;
1261       Вызывает AsyncAnalysisTask->EnsureCompletion(bDoWorkOnThisThreadIfNotStarted)
```

<a id="sym-1551744"></a>

## Audio::FAsyncSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1268 · function

```
void Audio::FAsyncSpectrumAnalyzer::Init(float InSampleRate)
```

Передаёт управление Analyzer->Init с аргументами InSampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 1268–1271

```
1270 Вызывает Analyzer->Init(InSampleRate)
```

<a id="sym-1551745"></a>

## Audio::FAsyncSpectrumAnalyzer::Init

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1273 · function

```
void Audio::FAsyncSpectrumAnalyzer::Init(const FSpectrumAnalyzerSettings & InSettings,float InSampleRate)
```

Передаёт управление Analyzer->Init с аргументами InSettings, InSampleRate. Сам вызов записан как отдельная инструкция.

AST · строки 1273–1276

```
1275 Вызывает Analyzer->Init(InSettings, InSampleRate)
```

<a id="sym-1551746"></a>

## Audio::FAsyncSpectrumAnalyzer::IsInitialized

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1278 · function

```
bool Audio::FAsyncSpectrumAnalyzer::IsInitialized()
```

Возвращает результат Analyzer->IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1281

```
1280 Возвращает Analyzer->IsInitialized()
```

<a id="sym-1551747"></a>

## Audio::FAsyncSpectrumAnalyzer::SetSettings

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1283 · function

```
void Audio::FAsyncSpectrumAnalyzer::SetSettings(const FSpectrumAnalyzerSettings & InSettings)
```

Передаёт управление Analyzer->SetSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 1283–1286

```
1285 Вызывает Analyzer->SetSettings(InSettings)
```

<a id="sym-1551748"></a>

## Audio::FAsyncSpectrumAnalyzer::GetSettings

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1288 · function

```
void Audio::FAsyncSpectrumAnalyzer::GetSettings(FSpectrumAnalyzerSettings & OutSettings)
```

Передаёт управление Analyzer->GetSettings с аргументами OutSettings. Сам вызов записан как отдельная инструкция.

AST · строки 1288–1291

```
1290 Вызывает Analyzer->GetSettings(OutSettings)
```

<a id="sym-1551749"></a>

## Audio::FAsyncSpectrumAnalyzer::GetMagnitudeForFrequency

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1293 · function

```
float Audio::FAsyncSpectrumAnalyzer::GetMagnitudeForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod)
```

Возвращает результат Analyzer->GetMagnitudeForFrequency с аргументами InFrequency, InMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1293–1296

```
1295 Возвращает Analyzer->GetMagnitudeForFrequency(InFrequency, InMethod)
```

<a id="sym-1551750"></a>

## Audio::FAsyncSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1298 · function

```
float Audio::FAsyncSpectrumAnalyzer::GetNormalizedMagnitudeForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod)
```

Возвращает результат Analyzer->GetNormalizedMagnitudeForFrequency с аргументами InFrequency, InMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1298–1301

```
1300 Возвращает Analyzer->GetNormalizedMagnitudeForFrequency(InFrequency, InMethod)
```

<a id="sym-1551751"></a>

## Audio::FAsyncSpectrumAnalyzer::GetPhaseForFrequency

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1303 · function

```
float Audio::FAsyncSpectrumAnalyzer::GetPhaseForFrequency(float InFrequency,FSpectrumAnalyzer::EPeakInterpolationMethod InMethod)
```

Возвращает результат Analyzer->GetPhaseForFrequency с аргументами InFrequency, InMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1303–1306

```
1305 Возвращает Analyzer->GetPhaseForFrequency(InFrequency, InMethod)
```

<a id="sym-1551752"></a>

## Audio::FAsyncSpectrumAnalyzer::GetBands

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1308 · function

```
void Audio::FAsyncSpectrumAnalyzer::GetBands(ISpectrumBandExtractor & InExtractor,TArray<float> & OutValues)
```

Передаёт управление Analyzer->GetBands с аргументами InExtractor, OutValues. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1311

```
1310 Вызывает Analyzer->GetBands(InExtractor, OutValues)
```

<a id="sym-1551753"></a>

## Audio::FAsyncSpectrumAnalyzer::LockOutputBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1313 · function

```
void Audio::FAsyncSpectrumAnalyzer::LockOutputBuffer()
```

Передаёт управление Analyzer->LockOutputBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1313–1316

```
1315 Вызывает Analyzer->LockOutputBuffer()
```

<a id="sym-1551754"></a>

## Audio::FAsyncSpectrumAnalyzer::UnlockOutputBuffer

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1318 · function

```
void Audio::FAsyncSpectrumAnalyzer::UnlockOutputBuffer()
```

Передаёт управление Analyzer->UnlockOutputBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1318–1321

```
1320 Вызывает Analyzer->UnlockOutputBuffer()
```

<a id="sym-1551755"></a>

## Audio::FAsyncSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1323 · function

```
bool Audio::FAsyncSpectrumAnalyzer::PushAudio(const TSampleBuffer<float> & InBuffer)
```

Возвращает результат Analyzer->PushAudio с аргументами InBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1323–1326

```
1325 Возвращает Analyzer->PushAudio(InBuffer)
```

<a id="sym-1551756"></a>

## Audio::FAsyncSpectrumAnalyzer::PushAudio

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1328 · function

```
bool Audio::FAsyncSpectrumAnalyzer::PushAudio(const float * InBuffer,int32 NumSamples)
```

Возвращает результат Analyzer->PushAudio с аргументами InBuffer, NumSamples. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1328–1331

```
1330 Возвращает Analyzer->PushAudio(InBuffer, NumSamples)
```

<a id="sym-1551757"></a>

## Audio::FAsyncSpectrumAnalyzer::PerformAnalysisIfPossible

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1333 · function

```
bool Audio::FAsyncSpectrumAnalyzer::PerformAnalysisIfPossible(bool bUseLatestAudio)
```

Возвращает результат Analyzer->PerformAnalysisIfPossible с аргументами bUseLatestAudio. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1333–1336

```
1335 Возвращает Analyzer->PerformAnalysisIfPossible(bUseLatestAudio)
```

<a id="sym-1551758"></a>

## Audio::FAsyncSpectrumAnalyzer::PerformAsyncAnalysisIfPossible

Source/Runtime/SignalProcessing/Private/SpectrumAnalyzer.cpp, строка 1338 · function

```
bool Audio::FAsyncSpectrumAnalyzer::PerformAsyncAnalysisIfPossible(bool bUseLatestAudio)
```

AST · строки 1338–1357

```
1340 Если (!IsInitialized())
1342   Возвращает false
1346 Если (!AsyncAnalysisTask.IsValid())
1348   Вызывает AsyncAnalysisTask.Reset(new FSpectrumAnalyzerTask(Analyzer, bUseLatestAudio))
1349   Вызывает AsyncAnalysisTask->StartBackgroundTask()
1351 Иначе
1351   Если (AsyncAnalysisTask->IsDone())
1353     Вызывает AsyncAnalysisTask->StartBackgroundTask()
1356 Возвращает true
```

<a id="sym-1551759"></a>

## Audio::SphericalHarmonicsPrivate::FTrigCache::FTrigCache

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 55 · function

```
Audio::SphericalHarmonicsPrivate::FTrigCache::FTrigCache(const float Azimuth,const float Elevation,const int32 Order)
```

AST · строки 55–69

```
56 Инициализирует — : SinElevation(FMath::Sin(Elevation)) , CosElevation(FMath::Cos(Elevation))
59 Вызывает check(Order >= 0 && Order <= MaxOrder)
62 Записывает в SinAzimuthOrder[0] значение 0.f
63 Записывает в CosAzimuthOrder[0] значение 1.f
64 Цикл — for (int32 i = 1; i <= Order; ++i)
66   Записывает в SinAzimuthOrder[i] значение FMath::Sin(i * Azimuth)
67   Записывает в CosAzimuthOrder[i] значение FMath::Cos(i * Azimuth)
```

<a id="sym-1551760"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_0

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 73 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_0(const FTrigCache &)
```

AST · строки 73–76

```
75 Возвращает 1.0f
```

<a id="sym-1551761"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_1

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 78 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_1(const FTrigCache & T)
```

AST · строки 78–81

```
80 Возвращает -SQRT_3 * T.CosElevation * T.SinAzimuthOrder[1]
```

<a id="sym-1551762"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_2

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 83 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_2(const FTrigCache & T)
```

AST · строки 83–86

```
85 Возвращает SQRT_3 * T.SinElevation
```

<a id="sym-1551763"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_3

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 88 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_3(const FTrigCache & T)
```

AST · строки 88–91

```
90 Возвращает -SQRT_3 * T.CosElevation * T.CosAzimuthOrder[1]
```

<a id="sym-1551764"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_4

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 97 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_4(const FTrigCache & T)
```

AST · строки 97–100

```
99 Возвращает 0.645497f * T.CosElevation * T.SinAzimuthOrder[2]
```

<a id="sym-1551765"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_5

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 102 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_5(const FTrigCache & T)
```

AST · строки 102–108

```
104 Объявляет — const float S= T.SinElevation;
105 Объявляет — const float P21 = 3.f * S* T.CosElevation;
106 Объявляет — constexpr float N2_1 = 1.290994f;
107 Возвращает -N2_1 * P21 * T.SinAzimuthOrder[1]
```

<a id="sym-1551766"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_6

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 110 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_6(const FTrigCache & T)
```

AST · строки 110–115

```
112 Объявляет — const float S= T.SinElevation;
113 Объявляет — const float P20 = 0.5f * (3.f * S*S - 1.f);
114 Возвращает 2.236068f * P20
```

<a id="sym-1551767"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_7

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 117 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_7(const FTrigCache & T)
```

AST · строки 117–123

```
119 Объявляет — const float S= T.SinElevation;
120 Объявляет — const float P21 = 3.f * S* T.CosElevation;
121 Объявляет — constexpr float N2_1 = 1.290994f;
122 Возвращает -N2_1 * P21 * T.CosAzimuthOrder[1]
```

<a id="sym-1551768"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_8

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 125 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_8(const FTrigCache & T)
```

AST · строки 125–131

```
127 Объявляет — const float C = T.CosElevation;
128 Объявляет — const float P22 = 3.f * C * C;
129 Объявляет — constexpr float N2_2 = 0.645497f;
130 Возвращает N2_2 * P22 * T.CosAzimuthOrder[2]
```

<a id="sym-1551769"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_9

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 137 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_9(const FTrigCache & T)
```

AST · строки 137–143

```
139 Объявляет — const float C = T.CosElevation;
140 Объявляет — const float P33 = C * C * C;
141 Объявляет — constexpr float N3_3 = 2.092034f;
142 Возвращает -N3_3 * P33 * T.SinAzimuthOrder[3]
```

<a id="sym-1551770"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_10

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 145 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_10(const FTrigCache & T)
```

AST · строки 145–149

```
147 Объявляет — constexpr float N3D_3_2 = 0.0963537f;
148 Возвращает N3D_3_2 * T.CosElevation * T.SinAzimuthOrder[2]
```

<a id="sym-1551771"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_11

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 151 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_11(const FTrigCache & T)
```

AST · строки 151–157

```
153 Объявляет — const float S= T.SinElevation;
154 Объявляет — const float P31 = 3.f * S* T.CosElevation;
155 Объявляет — constexpr float N3_1 = 1.145644f;
156 Возвращает -N3_1 * P31 * T.SinAzimuthOrder[1]
```

<a id="sym-1551772"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_12

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 159 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_12(const FTrigCache & T)
```

AST · строки 159–164

```
161 Объявляет — const float S= T.SinElevation;
162 Объявляет — const float P30 = 0.5f * (5.f * S*S*S - 3.f * S);
163 Возвращает 2.645751f * P30
```

<a id="sym-1551773"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_13

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 166 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_13(const FTrigCache & T)
```

AST · строки 166–172

```
168 Объявляет — const float S= T.SinElevation;
169 Объявляет — const float P31 = 3.f * S* T.CosElevation;
170 Объявляет — constexpr float N3_1 = 1.145644f;
171 Возвращает -N3_1 * P31 * T.CosAzimuthOrder[1]
```

<a id="sym-1551774"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_14

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 174 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_14(const FTrigCache & T)
```

AST · строки 174–180

```
176 Объявляет — const float C = T.CosElevation;
177 Объявляет — const float P32 = 3.f * C * C;
178 Объявляет — constexpr float N3_2 = 1.207615f;
179 Возвращает N3_2 * P32 * T.CosAzimuthOrder[2]
```

<a id="sym-1551775"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_15

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 182 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_15(const FTrigCache & T)
```

AST · строки 182–188

```
184 Объявляет — const float C = T.CosElevation;
185 Объявляет — const float P33 = C * C * C;
186 Объявляет — constexpr float N3_3 = 2.092034f;
187 Возвращает -N3_3 * P33 * T.CosAzimuthOrder[3]
```

<a id="sym-1551776"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_16

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 194 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_16(const FTrigCache & T)
```

AST · строки 194–198

```
196 Объявляет — constexpr float N3D_4_4 = 0.0059603f;
197 Возвращает N3D_4_4 * T.CosElevation * T.SinAzimuthOrder[4]
```

<a id="sym-1551777"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_17

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 200 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_17(const FTrigCache & T)
```

AST · строки 200–207

```
202 Объявляет — const float S = T.SinElevation;
203 Объявляет — const float C = T.CosElevation;
204 Объявляет — const float P43 = 15.f * S* C * C * C;
205 Объявляет — constexpr float N4_3 = 0.4183301f;
206 Возвращает -N4_3 * P43 * T.SinAzimuthOrder[3]
```

<a id="sym-1551778"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_18

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 209 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_18(const FTrigCache & T)
```

AST · строки 209–213

```
211 Объявляет — constexpr float N3D_4_2 = 0.0630783f;
212 Возвращает N3D_4_2 * T.CosElevation * T.SinAzimuthOrder[2]
```

<a id="sym-1551779"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_19

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 215 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_19(const FTrigCache & T)
```

AST · строки 215–222

```
217 Объявляет — const float S = T.SinElevation;
218 Объявляет — const float C = T.CosElevation;
219 Объявляет — const float P41 = 2.5f * S* (7.f * S*S - 3.f) * C;
220 Объявляет — constexpr float N4_1 = 0.9486833f;
221 Возвращает -N4_1 * P41 * T.SinAzimuthOrder[1]
```

<a id="sym-1551780"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_20

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 224 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_20(const FTrigCache & T)
```

AST · строки 224–230

```
226 Объявляет — const float S = T.SinElevation;
227 Объявляет — const float s2 = S*S;
228 Объявляет — const float P40 = 0.125f * (35.f * s2*s2 - 30.f * s2 + 3.f);
229 Возвращает 3.0f * P40
```

<a id="sym-1551781"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_21

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 232 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_21(const FTrigCache & T)
```

AST · строки 232–239

```
234 Объявляет — const float S = T.SinElevation;
235 Объявляет — const float C = T.CosElevation;
236 Объявляет — const float P41 = 2.5f * S* (7.f * S*S - 3.f) * C;
237 Объявляет — constexpr float N4_1 = 0.9486833f;
238 Возвращает -N4_1 * P41 * T.CosAzimuthOrder[1]
```

<a id="sym-1551782"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_22

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 241 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_22(const FTrigCache & T)
```

AST · строки 241–248

```
243 Объявляет — const float S = T.SinElevation;
244 Объявляет — const float S2 = S*S;
245 Объявляет — const float P42 = -0.5f * (105.f * S2*S2 - 120.f * S2 + 15.f);
246 Объявляет — constexpr float N4_2 = 0.2236068f;
247 Возвращает N4_2 * P42 * T.CosAzimuthOrder[2]
```

<a id="sym-1551783"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_23

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 250 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_23(const FTrigCache & T)
```

AST · строки 250–257

```
252 Объявляет — const float S = T.SinElevation;
253 Объявляет — const float C = T.CosElevation;
254 Объявляет — const float P43 = 15.f * S * C * C * C;
255 Объявляет — constexpr float N4_3 = 0.4183301f;
256 Возвращает -N4_3 * P43 * T.CosAzimuthOrder[3]
```

<a id="sym-1551784"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_24

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 259 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_24(const FTrigCache & T)
```

AST · строки 259–265

```
261 Объявляет — const float C = T.CosElevation;
262 Объявляет — const float P44 = C * C * C * C;
263 Объявляет — constexpr float N4_4 = 2.218528f;
264 Возвращает N4_4 * P44 * T.CosAzimuthOrder[4]
```

<a id="sym-1551785"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_25

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 267 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_25(const FTrigCache & T)
```

AST · строки 267–273

```
269 Объявляет — const float C = T.CosElevation;
270 Объявляет — const float P55 = -945.f * C*C*C*C*C;
271 Объявляет — constexpr float N5_5 = 0.0024619f;
272 Возвращает N5_5 * P55 * T.SinAzimuthOrder[5]
```

<a id="sym-1551786"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_26

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 275 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_26(const FTrigCache & T)
```

AST · строки 275–279

```
277 Объявляет — constexpr float N3D_5_4 = 0.0012290f;
278 Возвращает N3D_5_4 * T.CosElevation * T.SinAzimuthOrder[4]
```

<a id="sym-1551787"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_27

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 281 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_27(const FTrigCache & T)
```

AST · строки 281–288

```
283 Объявляет — const float S = T.SinElevation;
284 Объявляет — const float x2 = S*S;
285 Объявляет — const float P53 = -FMath::Pow(1.f - x2, 1.5f) * (3780.f * x2 - 420.f) * 0.125f;
286 Объявляет — constexpr float N5_3 = 0.03303437f;
287 Возвращает N5_3 * P53 * T.SinAzimuthOrder[3]
```

<a id="sym-1551788"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_28

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 290 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_28(const FTrigCache & T)
```

AST · строки 290–294

```
292 Объявляет — constexpr float N3D_5_2 = 0.0413065f;
293 Возвращает N3D_5_2 * T.CosElevation * T.SinAzimuthOrder[2]
```

<a id="sym-1551789"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_29

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 296 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_29(const FTrigCache & T)
```

AST · строки 296–303

```
298 Объявляет — const float S = T.SinElevation;
299 Объявляет — const float x2 = S*S;
300 Объявляет — const float P51 = -FMath::Sqrt(1.f - x2) * ((315.f * x2*x2 - 210.f * x2 + 15.f) * 0.125f);
301 Объявляет — constexpr float N5_1 = 0.85634918f;
302 Возвращает N5_1 * P51 * T.SinAzimuthOrder[1]
```

<a id="sym-1551790"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_30

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 305 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_30(const FTrigCache & T)
```

AST · строки 305–311

```
307 Объявляет — const float S = T.SinElevation;
308 Объявляет — const float P50 = 0.125f * (63.f * S*S*S*S*S - 70.f * S*S*S + 15.f * S);
309 Объявляет — constexpr float N5_0 = 3.31662479f;
310 Возвращает N5_0 * P50
```

<a id="sym-1551791"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_31

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 313 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_31(const FTrigCache & T)
```

AST · строки 313–320

```
315 Объявляет — const float S = T.SinElevation;
316 Объявляет — const float x2 = S*S;
317 Объявляет — const float P51 = -FMath::Sqrt(1.f - x2) * ((315.f * x2*x2 - 210.f*x2 + 15.f) * 0.125f);
318 Объявляет — constexpr float N5_1 = 0.85634918f;
319 Возвращает N5_1 * P51 * T.CosAzimuthOrder[1]
```

<a id="sym-1551792"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_32

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 322 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_32(const FTrigCache & T)
```

AST · строки 322–329

```
324 Объявляет — const float S = T.SinElevation;
325 Объявляет — const float x2 = S*S;
326 Объявляет — const float P52 = 52.5f * S* (3.f * x2 - 1.f) * (1.f - x2);
327 Объявляет — constexpr float N5_2 = 0.161835f;
328 Возвращает N5_2 * P52 * T.CosAzimuthOrder[2]
```

<a id="sym-1551793"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_33

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 331 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_33(const FTrigCache & T)
```

AST · строки 331–339

```
333 Объявляет — const float S = T.SinElevation;
334 Объявляет — const float C = T.CosElevation;
335 Объявляет — const float x2 = S*S;
336 Объявляет — const float P53 = -0.125f * (3780.f * x2 - 420.f) * (C * C * C);
337 Объявляет — constexpr float N5_3 = 0.03303437f;
338 Возвращает N5_3 * P53 * T.CosAzimuthOrder[3]
338 Операция — ;
```

<a id="sym-1551794"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_34

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 341 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_34(const FTrigCache & T)
```

AST · строки 341–348

```
343 Объявляет — const float S = T.SinElevation;
344 Объявляет — const float S2 = S*S;
345 Объявляет — const float P54 = 945.f * S * (1.f - S2) * (1.f - S2);
346 Объявляет — constexpr float N5_4 = 0.007786274f;
347 Возвращает N5_4 * P54 * T.CosAzimuthOrder[4]
```

<a id="sym-1551795"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_35

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 350 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_35(const FTrigCache & T)
```

AST · строки 350–356

```
352 Объявляет — const float C = T.CosElevation;
353 Объявляет — const float P55 = -945.f * C * C * C * C * C;
354 Объявляет — constexpr float N5_5 = 0.00246216f;
355 Возвращает N5_5 * P55 * T.CosAzimuthOrder[5]
```

<a id="sym-1551796"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_36

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 362 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_36(const FTrigCache & T)
```

AST · строки 362–366

```
364 Объявляет — constexpr float N3D_6_6 = 0.0000657f;
365 Возвращает N3D_6_6 * T.CosElevation * T.SinAzimuthOrder[6]
```

<a id="sym-1551797"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_37

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 368 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_37(const FTrigCache & T)
```

AST · строки 368–375

```
370 Объявляет — const float S = T.SinElevation;
371 Объявляет — const float C = T.CosElevation;
372 Объявляет — const float P65 = -10395.f * S * C * C * C * C * C;
373 Объявляет — constexpr float N6_5 = 0.00080696f;
374 Возвращает N6_5 * P65 * T.SinAzimuthOrder[5]
```

<a id="sym-1551798"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_38

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 377 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_38(const FTrigCache & T)
```

AST · строки 377–381

```
379 Объявляет — constexpr float N3D_6_4 = 0.0010679f;
380 Возвращает N3D_6_4 * T.CosElevation * T.SinAzimuthOrder[4]
```

<a id="sym-1551799"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_39

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 383 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_39(const FTrigCache & T)
```

AST · строки 383–391

```
385 Объявляет — const float S = T.SinElevation;
386 Объявляет — const float S2 = S*S;
387 Объявляет — const float OneMinus_s2 = 1.f - S2;
388 Объявляет — const float P63 = ((-1732.5f * S*S*S) + (472.5F * S)) * OneMinus_s2 * T.CosElevation;
389 Объявляет — constexpr float N6_3 = 0.0207339f;
390 Возвращает N6_3 * P63 * T.SinAzimuthOrder[3]
```

<a id="sym-1551800"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_40

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 393 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_40(const FTrigCache & T)
```

AST · строки 393–397

```
395 Объявляет — constexpr float N3D_6_2 = 0.0350935f;
396 Возвращает N3D_6_2 * T.CosElevation * T.SinAzimuthOrder[2]
```

<a id="sym-1551801"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_41

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 399 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_41(const FTrigCache & T)
```

AST · строки 399–406

```
401 Объявляет — const float S = T.SinElevation;
402 Объявляет — const float X2 = S*S;
403 Объявляет — const float P61 = -0.0625f * (1386.f * S*X2*X2 -1260.f * S*X2 + 210.f * S) * T.CosElevation;
404 Объявляет — constexpr float N6_1 = 0.786800f;
405 Возвращает N6_1 * P61 * T.SinAzimuthOrder[1]
```

<a id="sym-1551802"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_42

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 408 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_42(const FTrigCache & T)
```

AST · строки 408–417

```
410 Объявляет — const float S = T.SinElevation;
411 Объявляет — const float S2 = S*S;
412 Объявляет — const float S4 = S2*S2;
413 Объявляет — const float S6 = S4*S2;
414 Объявляет — const float P60 = 0.0625F * (231.F * S6 - 315.F * S4 + 105.F * S2 - 5.F);
415 Объявляет — constexpr float N6_0 = 3.605551f;
416 Возвращает N6_0 * P60
```

<a id="sym-1551803"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_43

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 419 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_43(const FTrigCache & T)
```

AST · строки 419–426

```
421 Объявляет — const float S = T.SinElevation;
422 Объявляет — const float X2 = S*S;
423 Объявляет — const float P61 = -0.0625f * (1386.f * S*X2*X2 -1260.f * S*X2 + 210.f * S) * T.CosElevation;
424 Объявляет — constexpr float N6_1 = 0.786800f;
425 Возвращает N6_1 * P61 * T.CosAzimuthOrder[1]
```

<a id="sym-1551804"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_44

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 428 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_44(const FTrigCache & T)
```

AST · строки 428–437

```
430 Объявляет — const float S = T.SinElevation;
431 Объявляет — const float S2 = S * S;
432 Объявляет — const float S4 = S2 * S2;
433 Объявляет — const float S6 = S4 * S2;
434 Объявляет — const float P62 = (-3465.f * S6 + 5355.f * S4 - 1995.f * S2 + 105.f) * 0.125f;
435 Объявляет — constexpr float N6_2 = 0.1244032f;
436 Возвращает N6_2 * P62 * T.CosAzimuthOrder[2]
```

<a id="sym-1551805"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_45

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 439 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_45(const FTrigCache & T)
```

AST · строки 439–447

```
441 Объявляет — const float S = T.SinElevation;
442 Объявляет — const float S2 = S * S;
443 Объявляет — const float OneMinusS2 = 1.f - S2;
444 Объявляет — const float P63 = ((-1732.5f * S* S * S) + (472.5f * S)) * OneMinusS2 * T.CosElevation;
445 Объявляет — constexpr float N6_3 = 0.0207339f;
446 Возвращает N6_3 * P63 * T.CosAzimuthOrder[3]
446 Операция — ;
```

<a id="sym-1551806"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_46

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 449 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_46(const FTrigCache & T)
```

AST · строки 449–457

```
451 Объявляет — const float S = T.SinElevation;
452 Объявляет — const float S2 = S * S;
453 Объявляет — const float OneMinusS2 = 1.f - S2;
454 Объявляет — const float P64 = 0.5f * (10395.f * S2 - 945.f) * OneMinusS2 * OneMinusS2;
455 Объявляет — constexpr float N6_4 = 0.003785f;
456 Возвращает N6_4 * P64 * T.CosAzimuthOrder[4]
```

<a id="sym-1551807"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_47

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 459 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_47(const FTrigCache & T)
```

AST · строки 459–466

```
461 Объявляет — const float S = T.SinElevation;
462 Объявляет — const float C = T.CosElevation;
463 Объявляет — const float P65 = -10395.f * S * C * C * C * C * C;
464 Объявляет — constexpr float N6_5 = 0.0008070657f;
465 Возвращает N6_5 * P65 * T.CosAzimuthOrder[5]
```

<a id="sym-1551808"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_48

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 468 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_48(const FTrigCache & T)
```

AST · строки 468–474

```
470 Объявляет — const float S = T.SinElevation;
471 Объявляет — const float P66 = 10395.f * FMath::Pow(1.f - S*S, 3);
472 Объявляет — constexpr float N6_6 = 0.00023317f;
473 Возвращает N6_6 * P66 * T.CosAzimuthOrder[6]
```

<a id="sym-1551809"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_49

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 480 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_49(const FTrigCache & T)
```

AST · строки 480–486

```
482 Объявляет — const float C = T.CosElevation;
483 Объявляет — const float P77 = 135135.f * C * C * C * C * C * C * C;
484 Объявляет — constexpr float N7_7 = 1.85505e-05f;
485 Возвращает -N7_7 * P77 * T.SinAzimuthOrder[7]
```

<a id="sym-1551810"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_50

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 488 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_50(const FTrigCache & T)
```

AST · строки 488–492

```
490 Объявляет — constexpr float N3D_7_6 = 0.0000196f;
491 Возвращает N3D_7_6 * T.CosElevation * T.SinAzimuthOrder[6]
```

<a id="sym-1551811"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_51

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 494 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_51(const FTrigCache & T)
```

AST · строки 494–501

```
496 Объявляет — const float S = T.SinElevation;
497 Объявляет — const float C = T.CosElevation;
498 Объявляет — const float P75 = -((67567.5f * S*S - 5197.5f) * C * C * C * C * C);
499 Объявляет — constexpr float N7_5 = 0.0003539220f;
500 Возвращает N7_5 * P75 * T.SinAzimuthOrder[5]
```

<a id="sym-1551812"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_52

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 503 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_52(const FTrigCache & T)
```

AST · строки 503–507

```
505 Объявляет — constexpr float N3D_7_4 = 0.0005990f;
506 Возвращает N3D_7_4 * T.CosElevation * T.SinAzimuthOrder[4]
```

<a id="sym-1551813"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_53

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 509 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_53(const FTrigCache & T)
```

AST · строки 509–518

```
511 Объявляет — const float S = T.SinElevation;
512 Объявляет — const float C = T.CosElevation;
513 Объявляет — const float X2 = S * S;
514 Объявляет — const float P7 = (90090.f * X2 * X2 - 41580.f * X2 + 1890.f) * 0.0625f;
515 Объявляет — const float P73 = C * C * C * P7;
516 Объявляет — constexpr float N7_3 = 0.0140849f;
517 Возвращает -N7_3 * P73 * T.SinAzimuthOrder[3]
517 Операция — ;
```

<a id="sym-1551814"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_54

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 520 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_54(const FTrigCache & T)
```

AST · строки 520–524

```
522 Объявляет — constexpr float N3D_7_2 = 0.0280973f;
523 Возвращает N3D_7_2 * T.CosElevation * T.SinAzimuthOrder[2]
```

<a id="sym-1551815"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_55

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 528 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_55(const FTrigCache & T)
```

AST · строки 528–536

```
530 Объявляет — const float S = T.SinElevation;
531 Объявляет — const float C = T.CosElevation;
532 Объявляет — const float X2 = S*S;
533 Объявляет — const float P7d = (3003.f * X2*X2*X2 -3465.f * X2*X2 + 945.f * X2 - 35.f) * 0.0625f;
534 Объявляет — const float P71 = -C * P7d;
535 Возвращает N7_1_CAL * P71 * T.SinAzimuthOrder[1]
```

<a id="sym-1551816"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_56

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 538 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_56(const FTrigCache & T)
```

AST · строки 538–548

```
540 Объявляет — const float S = T.SinElevation;
541 Объявляет — const float S2 = S * S;
542 Объявляет — const float S3 = S2 * S;
543 Объявляет — const float S5 = S3 * S2;
544 Объявляет — const float S7 = S5 * S2;
545 Объявляет — const float P70 = 0.0625f * (429.f * S7 - 693.f * S5 + 315.f * S3 - 35.f * S);
546 Объявляет — constexpr float N7_0 = 3.872983f;
547 Возвращает N7_0 * P70
```

<a id="sym-1551817"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_57

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 550 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_57(const FTrigCache & T)
```

AST · строки 550–558

```
552 Объявляет — const float S = T.SinElevation;
553 Объявляет — const float C = T.CosElevation;
554 Объявляет — const float X2 = S*S;
555 Объявляет — const float P7d = (3003.f * X2*X2*X2 -3465.f * X2*X2 + 945.f * X2 - 35.f) * 0.0625f;
556 Объявляет — const float P71 = -C * P7d;
557 Возвращает N7_1_CAL * P71 * T.CosAzimuthOrder[1]
```

<a id="sym-1551818"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_58

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 560 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_58(const FTrigCache & T)
```

AST · строки 560–567

```
562 Объявляет — const float S = T.SinElevation;
563 Объявляет — const float X2 = S*S;
564 Объявляет — const float P72 = 0.125f * (945.f * S*X2*X2 -1575.f * S*X2 + 525.f * S) * (1.f - X2);
565 Объявляет — constexpr float N7_2 = 1.0159443f;
566 Возвращает N7_2 * P72 * T.CosAzimuthOrder[2]
```

<a id="sym-1551819"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_59

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 569 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_59(const FTrigCache & T)
```

AST · строки 569–578

```
571 Объявляет — const float S = T.SinElevation;
572 Объявляет — const float C = T.CosElevation;
573 Объявляет — const float X2 = S*S;
574 Объявляет — const float P7 = (90090.f * X2 * X2 - 41580.f * X2 + 1890.f) * 0.0625f;
575 Объявляет — const float P73 = C * C * C * P7;
576 Объявляет — constexpr float N7_3 = 1.127530f / 80.05332f;
577 Возвращает -N7_3 * P73 * T.CosAzimuthOrder[3]
```

<a id="sym-1551820"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_60

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 580 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_60(const FTrigCache & T)
```

AST · строки 580–589

```
582 Объявляет — const float S = T.SinElevation;
583 Объявляет — const float X2 = S * S;
584 Объявляет — const float OneMinusX2 = 1.f - X2;
585 Объявляет — const float A = (360360.f * S * X2 - 83160.f * S) * 0.0625f;
586 Объявляет — const float P74 = OneMinusX2 * OneMinusX2 * A;
587 Объявляет — constexpr float N7_4 = 0.00212334f;
588 Возвращает N7_4 * P74 * T.CosAzimuthOrder[4]
```

<a id="sym-1551821"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_61

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 591 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_61(const FTrigCache & T)
```

AST · строки 591–598

```
593 Объявляет — const float S = T.SinElevation;
594 Объявляет — const float C = T.CosElevation;
595 Объявляет — const float P75 = 5197.5f * (1.f - 13.f * S * S) * C * C * C * C * C;
596 Объявляет — constexpr float N7_5 = 0.0003539217f;
597 Возвращает N7_5 * P75 * T.CosAzimuthOrder[5]
```

<a id="sym-1551822"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_62

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 600 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_62(const FTrigCache & T)
```

AST · строки 600–607

```
602 Объявляет — const float S = T.SinElevation;
603 Объявляет — const float OneMinusS2 = 1.f - S*S;
604 Объявляет — const float P76 = 135135.f * S * OneMinusS2 * OneMinusS2 * OneMinusS2;
605 Объявляет — constexpr float N7_6 = 0.829055f / 11944.359359455508f;
606 Возвращает N7_6 * P76 * T.CosAzimuthOrder[6]
```

<a id="sym-1551823"></a>

## Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_63

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 609 · function

```
float Audio::SphericalHarmonicsPrivate::SHBasisFunction_ACN_63(const FTrigCache & T)
```

AST · строки 609–616

```
611 Объявляет — const float S = T.SinElevation;
612 Объявляет — const float OneMinusS2 = 1.f - S*S;
613 Объявляет — const float P77 = -135135.f * OneMinusS2 * OneMinusS2 * OneMinusS2 * FMath::Sqrt(OneMinusS2);
614 Объявляет — constexpr float N7_7 = 0.221574f / 11944.359359455508f;
615 Возвращает N7_7 * P77 * T.CosAzimuthOrder[7]
```

<a id="sym-1551824"></a>

## FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 620 · function

```
void FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(const int32 Order,const float Azimuth,const float Elevation,float * OutGains)
```

AST · строки 620–623

```
622 Вызывает ComputeSoundfieldChannelGains(Order, Azimuth, Elevation, MakeArrayView(OutGains, OrderToNumChannels(Order)))
```

<a id="sym-1551825"></a>

## FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 625 · function

```
void FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(const int32 Order,const float Azimuth,const float Elevation,TArrayView<float> OutGains)
```

AST · строки 625–720

```
628 Объявляет — using namespace Audio::SphericalHarmonicsPrivate;
629 Вызывает check(Order >= 0 && Order <= 7)
630 Вызывает check(OutGains.Num() >= OrderToNumChannels(Order))
632 Объявляет — using namespace Audio;
633 Объявляет — const FTrigCache TrigCache(Azimuth, Elevation, Order);
635 Выбор ветви — switch (Order)
637   Ветка 7
638     Записывает в OutGains[63] значение SHBasisFunction_ACN_63(TrigCache)
639     Записывает в OutGains[62] значение SHBasisFunction_ACN_62(TrigCache)
640     Записывает в OutGains[61] значение SHBasisFunction_ACN_61(TrigCache)
641     Записывает в OutGains[60] значение SHBasisFunction_ACN_60(TrigCache)
642     Записывает в OutGains[59] значение SHBasisFunction_ACN_59(TrigCache)
643     Записывает в OutGains[58] значение SHBasisFunction_ACN_58(TrigCache)
644     Записывает в OutGains[57] значение SHBasisFunction_ACN_57(TrigCache)
645     Записывает в OutGains[56] значение SHBasisFunction_ACN_56(TrigCache)
646     Записывает в OutGains[55] значение SHBasisFunction_ACN_55(TrigCache)
647     Записывает в OutGains[54] значение SHBasisFunction_ACN_54(TrigCache)
648     Записывает в OutGains[53] значение SHBasisFunction_ACN_53(TrigCache)
649     Записывает в OutGains[52] значение SHBasisFunction_ACN_52(TrigCache)
650     Записывает в OutGains[51] значение SHBasisFunction_ACN_51(TrigCache)
651     Записывает в OutGains[50] значение SHBasisFunction_ACN_50(TrigCache)
652     Записывает в OutGains[49] значение SHBasisFunction_ACN_49(TrigCache)
653     Операция — [[fallthrough]];
654   Ветка 6
655     Записывает в OutGains[48] значение SHBasisFunction_ACN_48(TrigCache)
656     Записывает в OutGains[47] значение SHBasisFunction_ACN_47(TrigCache)
657     Записывает в OutGains[46] значение SHBasisFunction_ACN_46(TrigCache)
658     Записывает в OutGains[45] значение SHBasisFunction_ACN_45(TrigCache)
659     Записывает в OutGains[44] значение SHBasisFunction_ACN_44(TrigCache)
660     Записывает в OutGains[43] значение SHBasisFunction_ACN_43(TrigCache)
661     Записывает в OutGains[42] значение SHBasisFunction_ACN_42(TrigCache)
662     Записывает в OutGains[41] значение SHBasisFunction_ACN_41(TrigCache)
663     Записывает в OutGains[40] значение SHBasisFunction_ACN_40(TrigCache)
664     Записывает в OutGains[39] значение SHBasisFunction_ACN_39(TrigCache)
665     Записывает в OutGains[38] значение SHBasisFunction_ACN_38(TrigCache)
666     Записывает в OutGains[37] значение SHBasisFunction_ACN_37(TrigCache)
667     Записывает в OutGains[36] значение SHBasisFunction_ACN_36(TrigCache)
668     Операция — [[fallthrough]];
669   Ветка 5
670     Записывает в OutGains[35] значение SHBasisFunction_ACN_35(TrigCache)
671     Записывает в OutGains[34] значение SHBasisFunction_ACN_34(TrigCache)
672     Записывает в OutGains[33] значение SHBasisFunction_ACN_33(TrigCache)
673     Записывает в OutGains[32] значение SHBasisFunction_ACN_32(TrigCache)
674     Записывает в OutGains[31] значение SHBasisFunction_ACN_31(TrigCache)
675     Записывает в OutGains[30] значение SHBasisFunction_ACN_30(TrigCache)
676     Записывает в OutGains[29] значение SHBasisFunction_ACN_29(TrigCache)
677     Записывает в OutGains[28] значение SHBasisFunction_ACN_28(TrigCache)
678     Записывает в OutGains[27] значение SHBasisFunction_ACN_27(TrigCache)
679     Записывает в OutGains[26] значение SHBasisFunction_ACN_26(TrigCache)
680     Записывает в OutGains[25] значение SHBasisFunction_ACN_25(TrigCache)
681     Операция — [[fallthrough]];
682   Ветка 4
683     Записывает в OutGains[24] значение SHBasisFunction_ACN_24(TrigCache)
684     Записывает в OutGains[23] значение SHBasisFunction_ACN_23(TrigCache)
685     Записывает в OutGains[22] значение SHBasisFunction_ACN_22(TrigCache)
686     Записывает в OutGains[21] значение SHBasisFunction_ACN_21(TrigCache)
687     Записывает в OutGains[20] значение SHBasisFunction_ACN_20(TrigCache)
688     Записывает в OutGains[19] значение SHBasisFunction_ACN_19(TrigCache)
689     Записывает в OutGains[18] значение SHBasisFunction_ACN_18(TrigCache)
690     Записывает в OutGains[17] значение SHBasisFunction_ACN_17(TrigCache)
691     Записывает в OutGains[16] значение SHBasisFunction_ACN_16(TrigCache)
692     Операция — [[fallthrough]];
693   Ветка 3
694     Записывает в OutGains[15] значение SHBasisFunction_ACN_15(TrigCache)
695     Записывает в OutGains[14] значение SHBasisFunction_ACN_14(TrigCache)
696     Записывает в OutGains[13] значение SHBasisFunction_ACN_13(TrigCache)
697     Записывает в OutGains[12] значение SHBasisFunction_ACN_12(TrigCache)
698     Записывает в OutGains[11] значение SHBasisFunction_ACN_11(TrigCache)
699     Записывает в OutGains[10] значение SHBasisFunction_ACN_10(TrigCache)
700     Записывает в OutGains[9] значение SHBasisFunction_ACN_9(TrigCache)
701     Операция — [[fallthrough]];
702   Ветка 2
703     Записывает в OutGains[8] значение SHBasisFunction_ACN_8(TrigCache)
704     Записывает в OutGains[7] значение SHBasisFunction_ACN_7(TrigCache)
705     Записывает в OutGains[6] значение SHBasisFunction_ACN_6(TrigCache)
706     Записывает в OutGains[5] значение SHBasisFunction_ACN_5(TrigCache)
707     Записывает в OutGains[4] значение SHBasisFunction_ACN_4(TrigCache)
708     Операция — [[fallthrough]];
709   Ветка 1
710     Записывает в OutGains[3] значение SHBasisFunction_ACN_3(TrigCache)
711     Записывает в OutGains[2] значение SHBasisFunction_ACN_2(TrigCache)
712     Записывает в OutGains[1] значение SHBasisFunction_ACN_1(TrigCache)
713     Операция — [[fallthrough]];
714   Ветка 0
715     Записывает в OutGains[0] значение SHBasisFunction_ACN_0(TrigCache)
716     Выходит из ближайшего цикла или switch — break;
717   Ветка default
718     Вызывает checkNoEntry()
```

<a id="sym-1551826"></a>

## FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenRadians

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 723 · function

```
void FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenRadians(const float RotXRadians,const float RotYRadians,const float RotZRadians,FMatrix & OutMatrix)
```

AST · строки 723–748

```
725 Объявляет — const float SinX = FMath::Sin(RotXRadians);
726 Объявляет — const float SinY = FMath::Sin(RotYRadians);
727 Объявляет — const float SinZ = FMath::Sin(RotZRadians);
729 Объявляет — const float CosX = FMath::Cos(RotXRadians);
730 Объявляет — const float CosY = FMath::Cos(RotYRadians);
731 Объявляет — const float CosZ = FMath::Cos(RotZRadians);
735 Вызывает OutMatrix.SetIdentity()
741 Записывает в OutMatrix.M[1][1] значение (CosX * CosZ) + (SinX * SinY * SinZ)
741 Записывает в OutMatrix.M[1][2] значение -SinX * CosY
741 Записывает в OutMatrix.M[1][3] значение (CosX * SinZ) - (SinX * SinY * CosZ)
744 Записывает в OutMatrix.M[2][1] значение (SinX * CosZ) - (CosX * SinY * SinZ)
744 Записывает в OutMatrix.M[2][2] значение CosX * CosY
744 Записывает в OutMatrix.M[2][3] значение (CosX * SinY * CosZ) + (SinX * SinZ)
747 Записывает в OutMatrix.M[3][1] значение -CosY * SinZ
747 Записывает в OutMatrix.M[3][2] значение -SinY
747 Записывает в OutMatrix.M[3][3] значение CosY * CosZ
```

<a id="sym-1551827"></a>

## FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenDegrees

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 750 · function

```
void FSphericalHarmonicCalculator::GenerateFirstOrderRotationMatrixGivenDegrees(const float RotXDegrees,const float RotYDegrees,const float RotZDegrees,FMatrix & OutMatrix)
```

AST · строки 750–754

```
752 Объявляет — constexpr const float DEG_2_RAD = PI / 180.0f;
753 Вызывает GenerateFirstOrderRotationMatrixGivenRadians(RotXDegrees * DEG_2_RAD, RotYDegrees * DEG_2_RAD, RotZDegrees * DEG_2_RAD, OutMatrix)
```

<a id="sym-1551828"></a>

## FSphericalHarmonicCalculator::IndexToOrderAndDegree

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 756 · function

```
bool FSphericalHarmonicCalculator::IndexToOrderAndDegree(const int32 InChannelIndex,int32 & OutOrder,int32 & OutDegree)
```

AST · строки 756–768

```
758 Если (InChannelIndex >= 0)
760   Записывает в OutOrder значение FMath::FloorToInt(FMath::Sqrt(static_cast<float>(InChannelIndex)))
761   Цикл — for (; OutOrder * (OutOrder + 1) > InChannelIndex; --OutOrder)
764   Записывает в OutDegree значение InChannelIndex - OutOrder * (OutOrder + 1) - OutOrder
765   Возвращает true
767 Возвращает false
```

<a id="sym-1551829"></a>

## FSphericalHarmonicCalculator::NormalizeGains

Source/Runtime/SignalProcessing/Private/SphericalHarmonicCalculator.cpp, строка 770 · function

```
void FSphericalHarmonicCalculator::NormalizeGains(TArrayView<float> Gains)
```

AST · строки 770–786

```
773 Объявляет — float SumSqr = 0.f;
774 Цикл — for (int32 i = 0; i < Gains.Num(); ++i)
776   Обновляет SumSqr операцией += с Gains[i]*Gains[i]
778 Если (!FMath::IsNearlyZero(SumSqr))
780   Объявляет — const float InverseLength = 1.0f / FMath::Sqrt(SumSqr);
781   Цикл — for (int32 i = 0; i < Gains.Num(); ++i)
783     Обновляет Gains[i] операцией *= с InverseLength
```

<a id="sym-1551830"></a>

## Audio::PitchShiftUtils::GetPitchShiftClamped

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 9 · function

```
float Audio::PitchShiftUtils::GetPitchShiftClamped(const float InPitchShift)
```

Возвращает результат FMath::Clamp с аргументами InPitchShift, -12.0f * FTapDelayPitchShifter::MaxAbsPitchShiftInOctaves, 12.0f * FTapDelayPitchShifter::MaxAbsPitchShiftInOctaves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FMath::Clamp(InPitchShift, -12.0f * FTapDelayPitchShifter::MaxAbsPitchShiftInOctaves, 12.0f * FTapDelayPitchShifter::MaxAbsPitchShiftInOctaves)
```

<a id="sym-1551831"></a>

## Audio::PitchShiftUtils::GetDelayLengthClamped

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 14 · function

```
float Audio::PitchShiftUtils::GetDelayLengthClamped(const float InBufferLength)
```

Возвращает результат FMath::Clamp с аргументами InBufferLength, FTapDelayPitchShifter::MinDelayLength, FTapDelayPitchShifter::MaxDelayLength. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FMath::Clamp(InBufferLength, FTapDelayPitchShifter::MinDelayLength, FTapDelayPitchShifter::MaxDelayLength)
```

<a id="sym-1551832"></a>

## Audio::FTapDelayPitchShifter::FTapDelayPitchShifter

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 20 · function

```
Audio::FTapDelayPitchShifter::FTapDelayPitchShifter()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1551833"></a>

## Audio::FTapDelayPitchShifter::~FTapDelayPitchShifter

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 24 · function

```
Audio::FTapDelayPitchShifter::~FTapDelayPitchShifter()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1551834"></a>

## Audio::FTapDelayPitchShifter::Init

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 28 · function

```
void Audio::FTapDelayPitchShifter::Init(const float InSampleRate,const float InPitchShift,const float InDelayLength)
```

AST · строки 28–37

```
30 Записывает в SampleRate значение InSampleRate
31 Записывает в CurrentTargetDelayLength значение PitchShiftUtils::GetDelayLengthClamped(InDelayLength)
32 Вызывает CurrentDelayLength.Init(CurrentTargetDelayLength)
33 Записывает в CurrentPitchShift значение PitchShiftUtils::GetPitchShiftClamped(InPitchShift)
34 Записывает в CurrentPitchShiftRatio значение Audio::GetFrequencyMultiplier(CurrentPitchShift)
36 Вызывает UpdatePhasorPhaseIncrement()
```

<a id="sym-1551835"></a>

## Audio::FTapDelayPitchShifter::UpdatePhasorPhaseIncrement

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 39 · function

```
void Audio::FTapDelayPitchShifter::UpdatePhasorPhaseIncrement()
```

AST · строки 39–44

```
41 Объявляет — const float CurrentLengthSecondsClamped = 0.001f * FMath::Max(CurrentDelayLength.PeekCurrentValue(), 1.0f);
42 Объявляет — const float PhasorFrequency = (1.0f - CurrentPitchShiftRatio) / CurrentLengthSecondsClamped;
43 Записывает в PhasorPhaseIncrement значение PhasorFrequency / SampleRate
```

<a id="sym-1551836"></a>

## Audio::FTapDelayPitchShifter::SetDelayLength

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 47 · function

```
void Audio::FTapDelayPitchShifter::SetDelayLength(const float InDelayLength)
```

AST · строки 47–56

```
49 Объявляет — const float NewDelayLength = PitchShiftUtils::GetDelayLengthClamped(InDelayLength);
50 Если (!FMath::IsNearlyEqual(NewDelayLength, CurrentTargetDelayLength))
52   Записывает в CurrentTargetDelayLength значение InDelayLength
53   Вызывает CurrentDelayLength.SetValue(NewDelayLength)
54   Вызывает UpdatePhasorPhaseIncrement()
```

<a id="sym-1551837"></a>

## Audio::FTapDelayPitchShifter::SetPitchShift

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 58 · function

```
void Audio::FTapDelayPitchShifter::SetPitchShift(const float InPitchShift)
```

AST · строки 58–67

```
60 Объявляет — const float NewPitchShift = PitchShiftUtils::GetPitchShiftClamped(InPitchShift);
61 Если (!FMath::IsNearlyEqual(NewPitchShift, CurrentPitchShift))
63   Записывает в CurrentPitchShift значение NewPitchShift
64   Записывает в CurrentPitchShiftRatio значение Audio::GetFrequencyMultiplier(CurrentPitchShift)
65   Вызывает UpdatePhasorPhaseIncrement()
```

<a id="sym-1551838"></a>

## Audio::FTapDelayPitchShifter::SetPitchShiftRatio

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 69 · function

```
void Audio::FTapDelayPitchShifter::SetPitchShiftRatio(const float InPitchShiftRatio)
```

AST · строки 69–76

```
71 Если (!FMath::IsNearlyEqual(InPitchShiftRatio, CurrentPitchShiftRatio))
73   Записывает в CurrentPitchShiftRatio значение InPitchShiftRatio
74   Вызывает UpdatePhasorPhaseIncrement()
```

<a id="sym-1551839"></a>

## Audio::FTapDelayPitchShifter::ReadDopplerShiftedTapFromDelay

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 78 · function

```
float Audio::FTapDelayPitchShifter::ReadDopplerShiftedTapFromDelay(const Audio::FDelay & InDelayBuffer,const float InReadOffsetMilliseconds)
```

AST · строки 78–106

```
81 Если (!CurrentDelayLength.IsDone())
83   Вызывает UpdatePhasorPhaseIncrement()
84   Вызывает CurrentDelayLength.GetNextValue()
88 Объявляет — const float PhasorPhaseOffset = FMath::Fmod(PhasorPhase + 0.5f, 1.0f);
89 Объявляет — const float DelayTapRead1 = InReadOffsetMilliseconds + CurrentDelayLength.PeekCurrentValue() * PhasorPhase;
90 Объявляет — const float DelayTapRead2 = InReadOffsetMilliseconds + CurrentDelayLength.PeekCurrentValue() * PhasorPhaseOffset;
93 Объявляет — const float DelayTapGain1 = FMath::Cos(PI * (PhasorPhase - 0.5f));
94 Объявляет — const float DelayTapGain2 = FMath::Cos(PI * (PhasorPhaseOffset - 0.5f));
97 Обновляет PhasorPhase операцией += с PhasorPhaseIncrement
99 Записывает в PhasorPhase значение FMath::Wrap(PhasorPhase, 0.0f, 1.0f)
102 Объявляет — const float Sample1 = DelayTapGain1 * InDelayBuffer.ReadDelayAt(DelayTapRead1);
103 Объявляет — const float Sample2 = DelayTapGain2 * InDelayBuffer.ReadDelayAt(DelayTapRead2);
105 Возвращает Sample1 + Sample2
```

<a id="sym-1551840"></a>

## Audio::FTapDelayPitchShifter::ProcessAudio

Source/Runtime/SignalProcessing/Private/TapDelayPitchShifter.cpp, строка 108 · function

```
void Audio::FTapDelayPitchShifter::ProcessAudio(Audio::FDelay & InDelayBuffer,const float * InAudioBuffer,const int32 InNumFrames,float * OutAudioBuffer)
```

AST · строки 108–115

```
110 Цикл — for (int32 FrameIndex = 0; FrameIndex < InNumFrames; ++FrameIndex)
112   Записывает в OutAudioBuffer[FrameIndex] значение ReadDopplerShiftedTapFromDelay(InDelayBuffer)
113   Вызывает InDelayBuffer.WriteDelayAndInc(InAudioBuffer[FrameIndex])
```

<a id="sym-1551841"></a>

## Audio::FUniformPartitionConvolution::FUniformPartitionConvolution

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 29 · function

```
Audio::FUniformPartitionConvolution::FUniformPartitionConvolution(const FUniformPartitionConvolutionSettings & InSettings,FSharedFFTRef InFFTAlgorithm)
```

AST · строки 29–69

```
30 Инициализирует — : Settings(InSettings) , BlockSize(0) , NumFFTOutputFloats(0) , NumBlocks(0) , FFTAlgorithm(InFFTAlgorithm)
38 Записывает в BlockSize значение FFTAlgorithm->Size() / 2
40 Вызывает check(BlockSize > 0)
43 Записывает в NumFFTOutputFloats значение FFTAlgorithm->NumOutputFloats()
45 Вызывает TransformedAndScaledInput.AddUninitialized(NumFFTOutputFloats)
47 Записывает в NumBlocks значение Settings.MaxNumImpulseResponseSamples / BlockSize
49 Обновляет NumBlocks операцией += с Settings.MaxNumImpulseResponseSamples % BlockSize == 0 ? 0 : 1
52 Цикл — for (int32 i = 0; i < Settings.NumInputChannels; i++)
54   Вызывает Inputs.Emplace(FFTAlgorithm)
58 Цикл — for (int32 i = 0; i < Settings.NumImpulseResponses; i++)
60   Вызывает ImpulseResponses.Emplace(NumBlocks, FFTAlgorithm)
64 Цикл — for (int32 i = 0; i < Settings.NumOutputChannels; i++)
66   Вызывает Outputs.Emplace(NumBlocks, FFTAlgorithm)
68 Вызывает IsOutputZero.Init(true, Settings.NumOutputChannels)
```

<a id="sym-1551842"></a>

## Audio::FUniformPartitionConvolution::~FUniformPartitionConvolution

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 71 · function

```
Audio::FUniformPartitionConvolution::~FUniformPartitionConvolution()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-1551843"></a>

## Audio::FUniformPartitionConvolution::GetNumSamplesInBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 76 · function

```
int32 Audio::FUniformPartitionConvolution::GetNumSamplesInBlock() const
```

AST · строки 76–79

```
78 Возвращает BlockSize
```

<a id="sym-1551844"></a>

## Audio::FUniformPartitionConvolution::GetNumAudioInputs

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 82 · function

```
int32 Audio::FUniformPartitionConvolution::GetNumAudioInputs() const
```

AST · строки 82–85

```
84 Возвращает Settings.NumInputChannels
```

<a id="sym-1551845"></a>

## Audio::FUniformPartitionConvolution::GetNumAudioOutputs

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 88 · function

```
int32 Audio::FUniformPartitionConvolution::GetNumAudioOutputs() const
```

AST · строки 88–91

```
90 Возвращает Settings.NumOutputChannels
```

<a id="sym-1551846"></a>

## Audio::FUniformPartitionConvolution::ProcessAudioBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 101 · function

```
void Audio::FUniformPartitionConvolution::ProcessAudioBlock(const float * const InSamples[],float * const OutSamples[])
```

AST · строки 101–156

```
105 Цикл — for (int32 i = 0; i < Settings.NumInputChannels; i++)
107   Вызывает Inputs[i].PushBlock(InSamples[i])
111 Перебор — for (auto GainMatrixEntry : NonZeroGains)
114   Объявляет — const FInputTransformOutputGroup& Group = GainMatrixEntry.Key;
116   Объявляет — const FInput& Input = Inputs[Group.GetInputIndex()];
117   Объявляет — const FImpulseResponse& Transform = ImpulseResponses[Group.GetTransformIndex()];
118   Объявляет — FOutput& Output = Outputs[Group.GetOutputIndex()];
121   Объявляет — const float Gain = GainMatrixEntry.Value;
124   Объявляет — const int32 NumBlocksToProcess = Transform.GetNumActiveBlocks();
126   Если (NumBlocksToProcess > 0)
129     Вызывает VectorMultiplyByConstant(Input.GetTransformedBlock(), Gain, TransformedAndScaledInput)
133     Цикл — for (int32 i = 0; i < NumBlocksToProcess; i++)
135       Вызывает VectorComplexMultiplyAdd(TransformedAndScaledInput, Transform.GetTransformedBlock(i), Output.GetTransformedBlock(i))
141 Цикл — for (int32 i = 0; i < Settings.NumOutputChannels; i++)
143   Если (IsOutputZero[i])
145     Вызывает FMemory::Memset(OutSamples[i], 0, sizeof(float) * BlockSize)
149     Вызывает Outputs[i].PopBlock()
151   Иначе
153     Вызывает Outputs[i].PopBlock(OutSamples[i])
```

<a id="sym-1551847"></a>

## Audio::FUniformPartitionConvolution::ResetAudioHistory

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 159 · function

```
void Audio::FUniformPartitionConvolution::ResetAudioHistory()
```

AST · строки 159–170

```
161 Цикл — for (int32 i = 0; i < Settings.NumInputChannels; i++)
163   Вызывает Inputs[i].Reset()
166 Цикл — for (int32 i = 0; i < Settings.NumOutputChannels; i++)
168   Вызывает Outputs[i].Reset()
```

<a id="sym-1551848"></a>

## Audio::FUniformPartitionConvolution::GetMaxNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 173 · function

```
int32 Audio::FUniformPartitionConvolution::GetMaxNumImpulseResponseSamples() const
```

AST · строки 173–176

```
175 Возвращает Settings.MaxNumImpulseResponseSamples
```

<a id="sym-1551849"></a>

## Audio::FUniformPartitionConvolution::GetNumImpulseResponses

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 179 · function

```
int32 Audio::FUniformPartitionConvolution::GetNumImpulseResponses() const
```

AST · строки 179–182

```
181 Возвращает Settings.NumImpulseResponses
```

<a id="sym-1551850"></a>

## Audio::FUniformPartitionConvolution::GetNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 185 · function

```
int32 Audio::FUniformPartitionConvolution::GetNumImpulseResponseSamples(int32 InImpulseResponseIndex) const
```

AST · строки 185–188

```
187 Возвращает ImpulseResponses[InImpulseResponseIndex].GetNumImpulseResponseSamples()
```

<a id="sym-1551851"></a>

## Audio::FUniformPartitionConvolution::SetImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 191 · function

```
void Audio::FUniformPartitionConvolution::SetImpulseResponse(int32 InImpulseResponseIndex,const float * InSamples,int32 InNumSamples)
```

AST · строки 191–195

```
193 Вызывает check(InNumSamples <= Settings.MaxNumImpulseResponseSamples)
194 Вызывает ImpulseResponses[InImpulseResponseIndex].SetImpulseResponse(InSamples, InNumSamples)
```

<a id="sym-1551852"></a>

## Audio::FUniformPartitionConvolution::SetMatrixGain

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 201 · function

```
void Audio::FUniformPartitionConvolution::SetMatrixGain(int32 InAudioInputIndex,int32 InImpulseResponseIndex,int32 InAudioOutputIndex,float InGain)
```

AST · строки 201–230

```
204 Объявляет — const FInputTransformOutputGroup Group(InAudioInputIndex, InImpulseResponseIndex, InAudioOutputIndex);
206 Если (InGain == 0.f)
209   Вызывает NonZeroGains.Remove(Group)
212   Записывает в IsOutputZero[InAudioOutputIndex] значение true
215   Перебор — for (auto GainMapEntry : NonZeroGains)
217     Если (GainMapEntry.Key.GetOutputIndex() == InAudioOutputIndex)
220       Записывает в IsOutputZero[InAudioOutputIndex] значение false
221       Выходит из ближайшего цикла или switch — break;
225 Иначе
227   Вызывает NonZeroGains.Add(Group, InGain)
228   Записывает в IsOutputZero[InAudioOutputIndex] значение false
```

<a id="sym-1551853"></a>

## Audio::FUniformPartitionConvolution::GetMatrixGain

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 236 · function

```
float Audio::FUniformPartitionConvolution::GetMatrixGain(int32 InAudioInputIndex,int32 InImpulseResponseIndex,int32 InAudioOutputIndex) const
```

AST · строки 236–247

```
238 Объявляет — float OutGain = 0.f;
240 Объявляет — const FInputTransformOutputGroup Group(InAudioInputIndex, InImpulseResponseIndex, InAudioOutputIndex);
241 Если (NonZeroGains.Contains(Group))
243   Записывает в OutGain значение NonZeroGains[Group]
246 Возвращает OutGain
```

<a id="sym-1551854"></a>

## Audio::FUniformPartitionConvolution::VectorComplexMultiplyAdd

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 253 · function

```
void Audio::FUniformPartitionConvolution::VectorComplexMultiplyAdd(const FAlignedFloatBuffer & InA,const FAlignedFloatBuffer & InB,FAlignedFloatBuffer & Out) const
```

Передаёт управление ArrayComplexMultiplyAdd с аргументами InA, InB, Out. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает ArrayComplexMultiplyAdd(InA, InB, Out)
```

<a id="sym-1551855"></a>

## Audio::FUniformPartitionConvolution::VectorMultiplyByConstant

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 259 · function

```
void Audio::FUniformPartitionConvolution::VectorMultiplyByConstant(const FAlignedFloatBuffer & InBuffer,float InConstant,FAlignedFloatBuffer & OutBuffer) const
```

AST · строки 259–284

```
261 Вызывает check(InBuffer.Num() == OutBuffer.Num())
263 Объявляет — VectorRegister4Float VectorConstant = MakeVectorRegisterFloat(InConstant, InConstant, InConstant, InConstant);
265 Объявляет — const int32 Num = InBuffer.Num();
266 Объявляет — const int32 NumSimd = Num & NumSimdMask;
268 Объявляет — const float* InData = InBuffer.GetData();
269 Объявляет — float* OutData = OutBuffer.GetData();
271 Цикл — for (int32 i = 0; i < NumSimd; i += 4)
273   Объявляет — VectorRegister4Float VectorIn = VectorLoad(&InData[i]);
275   Объявляет — VectorRegister4Float VectorOut = VectorMultiply(VectorIn, VectorConstant);
277   Вызывает VectorStore(VectorOut, &OutData[i])
280 Цикл — for (int32 i = NumSimd; i < Num; i++)
282   Записывает в OutData[i] значение InData[i] * InConstant
```

<a id="sym-1551856"></a>

## Audio::FUniformPartitionConvolution::FInput::FInput

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 286 · function

```
Audio::FUniformPartitionConvolution::FInput::FInput(FSharedFFTRef InFFTAlgorithm)
```

Границы Ctags · строки 286–294

```
290 Вызывает check(BlockSize > 0)
292 Вызывает InputBuffer.AddZeroed(FFTAlgorithm->NumInputFloats())
293 Вызывает OutputBuffer.AddUninitialized(FFTAlgorithm->NumOutputFloats())
```

<a id="sym-1551857"></a>

## Audio::FUniformPartitionConvolution::FInput::PushBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 296 · function

```
void Audio::FUniformPartitionConvolution::FInput::PushBlock(const float * InSamples)
```

Границы Ctags · строки 296–308

```
298 Объявляет — float* InputData = InputBuffer.GetData();
299 Объявляет — float* OutputData = OutputBuffer.GetData();
303 Вызывает FMemory::Memcpy(&InputData[BlockSize], InSamples, BlockSize * sizeof(float))
305 Вызывает FFTAlgorithm->ForwardRealToComplex(InputData, OutputData)
307 Вызывает FMemory::Memcpy(InputData, InSamples, BlockSize * sizeof(float))
```

<a id="sym-1551858"></a>

## Audio::FUniformPartitionConvolution::FInput::GetTransformedBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 310 · function

```
const FAlignedFloatBuffer & Audio::FUniformPartitionConvolution::FInput::GetTransformedBlock() const
```

Границы Ctags · строки 310–313

```
312 Возвращает OutputBuffer
```

<a id="sym-1551859"></a>

## Audio::FUniformPartitionConvolution::FInput::Reset

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 315 · function

```
void Audio::FUniformPartitionConvolution::FInput::Reset()
```

Границы Ctags · строки 315–319

```
317 Вызывает FMemory::Memset(InputBuffer.GetData(), 0, sizeof(float) * InputBuffer.Num())
318 Вызывает FMemory::Memset(OutputBuffer.GetData(), 0, sizeof(float) * OutputBuffer.Num())
```

<a id="sym-1551860"></a>

## Audio::FUniformPartitionConvolution::FOutput::FOutput

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 321 · function

```
Audio::FUniformPartitionConvolution::FOutput::FOutput(int32 InNumBlocks,FSharedFFTRef InFFTAlgorithm)
```

Границы Ctags · строки 321–336

```
328 Вызывает Blocks.AddDefaulted(NumBlocks)
330 Цикл — for (int32 i = 0; i < NumBlocks; i++)
332   Вызывает Blocks[i].AddZeroed(NumFFTOutputFloats)
335 Вызывает OutputBuffer.AddZeroed(FFTAlgorithm->NumInputFloats())
```

<a id="sym-1551861"></a>

## Audio::FUniformPartitionConvolution::FOutput::~FOutput

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 339 · function

```
Audio::FUniformPartitionConvolution::FOutput::~FOutput()
```

Границы Ctags · строки 339–341

```
340 Пустое тело функции.
```

<a id="sym-1551862"></a>

## Audio::FUniformPartitionConvolution::FOutput::GetTransformedBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 343 · function

```
FAlignedFloatBuffer & Audio::FUniformPartitionConvolution::FOutput::GetTransformedBlock(int32 InBlockIndex)
```

Границы Ctags · строки 343–349

```
346 Записывает в InBlockIndex значение (HeadBlockIndex + InBlockIndex) % NumBlocks
348 Возвращает Blocks[InBlockIndex]
```

<a id="sym-1551863"></a>

## Audio::FUniformPartitionConvolution::FOutput::PopBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 351 · function

```
void Audio::FUniformPartitionConvolution::FOutput::PopBlock()
```

Границы Ctags · строки 351–362

```
353 Объявляет — const int32 TailBlockIndex = HeadBlockIndex;
356 Записывает в HeadBlockIndex значение (HeadBlockIndex + 1) % NumBlocks
359 Объявляет — FAlignedFloatBuffer& TailBuffer = Blocks[TailBlockIndex];
360 Вызывает FMemory::Memset(TailBuffer.GetData(), 0, NumFFTOutputFloats * sizeof(float))
```

<a id="sym-1551864"></a>

## Audio::FUniformPartitionConvolution::FOutput::PopBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 364 · function

```
void Audio::FUniformPartitionConvolution::FOutput::PopBlock(float * OutSamples)
```

Границы Ctags · строки 364–376

```
366 Объявляет — const FAlignedFloatBuffer& HeadBuffer = Blocks[HeadBlockIndex];
367 Объявляет — float* OutputData = OutputBuffer.GetData();
369 Вызывает FFTAlgorithm->InverseComplexToReal(HeadBuffer.GetData(), OutputData)
372 Вызывает FMemory::Memcpy(OutSamples, &OutputData[BlockSize], sizeof(float) * BlockSize)
375 Вызывает PopBlock()
```

<a id="sym-1551865"></a>

## Audio::FUniformPartitionConvolution::FOutput::Reset

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 378 · function

```
void Audio::FUniformPartitionConvolution::FOutput::Reset()
```

Границы Ctags · строки 378–386

```
380 Цикл — for (int32 i = 0; i < NumBlocks; i++)
382   Вызывает FMemory::Memset(Blocks[i].GetData(), 0, sizeof(float) * NumFFTOutputFloats)
385 Вызывает FMemory::Memset(OutputBuffer.GetData(), 0, sizeof(float) * 2 * BlockSize)
```

<a id="sym-1551866"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::FImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 390 · function

```
Audio::FUniformPartitionConvolution::FImpulseResponse::FImpulseResponse(int32 InNumBlocks,FSharedFFTRef InFFTAlgorithm)
```

Границы Ctags · строки 390–410

```
398 Вызывает check(FFTAlgorithm->Size() > 0)
399 Вызывает check(NumFFTOutputFloats > 0)
400 Вызывает check(BlockSize > 0)
402 Вызывает FFTInput.AddZeroed(FFTAlgorithm->Size())
404 Вызывает Blocks.AddDefaulted(NumBlocks)
406 Цикл — for (int32 i = 0; i < NumBlocks; i++)
408   Вызывает Blocks[i].AddZeroed(NumFFTOutputFloats)
```

<a id="sym-1551867"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::~FImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 412 · function

```
Audio::FUniformPartitionConvolution::FImpulseResponse::~FImpulseResponse()
```

Границы Ctags · строки 412–414

```
413 Пустое тело функции.
```

<a id="sym-1551868"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::SetImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 416 · function

```
void Audio::FUniformPartitionConvolution::FImpulseResponse::SetImpulseResponse(const float * InSamples,int32 InNum)
```

Границы Ctags · строки 416–456

```
418 Вызывает check(InNum >= 0)
421 Объявляет — const int32 MaxNumSamples = NumBlocks * BlockSize;
422 Если (InNum > MaxNumSamples)
424   Вызывает UE_LOGF(LogSignalProcessing, Warning, "Truncating impulse response of %d samples to maximum length of %d samples", InNum, MaxNumSamples)
425   Записывает в InNum значение MaxNumSamples
427 Записывает в NumImpulseResponseSamples значение InNum
430 Цикл — for (int32 i = 0; i < NumBlocks; i++)
432   Вызывает FMemory::Memset(Blocks[i].GetData(), 0, sizeof(float) * NumFFTOutputFloats)
435 Записывает в NumActiveBlocks значение InNum / BlockSize
437 Обновляет NumActiveBlocks операцией += с InNum % BlockSize == 0 ? 0 : 1
440 Цикл — for (int32 i = 0; i < NumActiveBlocks; i++)
443   Объявляет — const int32 ReadPos = i * BlockSize;
444   Объявляет — const int32 NumSamplesToCopy = FMath::Min(BlockSize, NumImpulseResponseSamples - ReadPos);
445   Объявляет — const int32 NumSamplesToZero = BlockSize - NumSamplesToCopy;
447   Вызывает FMemory::Memcpy(FFTInput.GetData(), &InSamples[ReadPos], NumSamplesToCopy * sizeof(float))
448   Если (NumSamplesToZero > 0)
450     Вызывает FMemory::Memset(&FFTInput.GetData()[NumSamplesToCopy], 0, NumSamplesToZero * sizeof(float))
454   Вызывает FFTAlgorithm->ForwardRealToComplex(FFTInput.GetData(), Blocks[i].GetData())
```

<a id="sym-1551869"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::GetTransformedBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 458 · function

```
const FAlignedFloatBuffer & Audio::FUniformPartitionConvolution::FImpulseResponse::GetTransformedBlock(int32 InBlockIndex) const
```

Возвращает результат индексирования Blocks значением InBlockIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Blocks.

Границы Ctags · строки 458–461

```
460 Возвращает Blocks[InBlockIndex]
```

<a id="sym-1551870"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumActiveBlocks

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 463 · function

```
int32 Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumActiveBlocks() const
```

Границы Ctags · строки 463–466

```
465 Возвращает NumActiveBlocks
```

<a id="sym-1551871"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 468 · function

```
int32 Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumImpulseResponseSamples() const
```

Границы Ctags · строки 468–471

```
470 Возвращает NumImpulseResponseSamples
```

<a id="sym-1551872"></a>

## Audio::FUniformPartitionConvolutionFactory::~FUniformPartitionConvolutionFactory

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 474 · function

```
Audio::FUniformPartitionConvolutionFactory::~FUniformPartitionConvolutionFactory()
```

AST · строки 474–476

```
475 Пустое тело функции.
```

<a id="sym-1551873"></a>

## Audio::FUniformPartitionConvolutionFactory::GetFactoryName

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 479 · function

```
const FName Audio::FUniformPartitionConvolutionFactory::GetFactoryName() const
```

AST · строки 479–483

```
481 Объявляет — static const FName FactoryName("UniformPartitionConvolutionFactory");
482 Возвращает FactoryName
```

<a id="sym-1551874"></a>

## Audio::FUniformPartitionConvolutionFactory::IsHardwareAccelerated

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 486 · function

```
bool Audio::FUniformPartitionConvolutionFactory::IsHardwareAccelerated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 486–489

```
488 Возвращает false
```

<a id="sym-1551875"></a>

## Audio::FUniformPartitionConvolutionFactory::AreConvolutionSettingsSupported

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 492 · function

```
bool Audio::FUniformPartitionConvolutionFactory::AreConvolutionSettingsSupported(const FConvolutionSettings & InSettings) const
```

AST · строки 492–513

```
494 Объявляет — bool bIsValidNumInputs = InSettings.NumInputChannels > 0;
495 Объявляет — bool bIsValidNumOutputs = InSettings.NumOutputChannels > 0;
496 Объявляет — bool bIsValidNumImpulseResponses = InSettings.NumImpulseResponses > 0;
497 Объявляет — bool bIsValidMaxNumImpulseResponseSamples = InSettings.MaxNumImpulseResponseSamples > 0;
499 Объявляет — bool bIsValidBlockSize = (InSettings.BlockNumSamples > 0) && (FMath::CountBits(InSettings.BlockNumSamples) == 1);
502 Объявляет — FFFTSettings FFTSettings = FUniformPartitionConvolutionFactory::FFTSettingsFromConvolutionSettings(InSettings);
503 Объявляет — bool bSupportedFFTSettings = FFFTFactory::AreFFTSettingsSupported(FFTSettings);
505 Объявляет — bool bIsSupported = bIsValidNumInputs;
506 Обновляет bIsSupported операцией &= с bIsValidNumOutputs
507 Обновляет bIsSupported операцией &= с bIsValidNumImpulseResponses
508 Обновляет bIsSupported операцией &= с bIsValidMaxNumImpulseResponseSamples
509 Обновляет bIsSupported операцией &= с bIsValidBlockSize
510 Обновляет bIsSupported операцией &= с bSupportedFFTSettings
512 Возвращает bIsSupported
```

<a id="sym-1551876"></a>

## Audio::FUniformPartitionConvolutionFactory::NewConvolutionAlgorithm

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 516 · function

```
TUniquePtr<IConvolutionAlgorithm> Audio::FUniformPartitionConvolutionFactory::NewConvolutionAlgorithm(const FConvolutionSettings & InSettings)
```

AST · строки 516–542

```
518 Вызывает check(AreConvolutionSettingsSupported(InSettings))
521 Объявляет — FFFTSettings FFTSettings = FUniformPartitionConvolutionFactory::FFTSettingsFromConvolutionSettings(InSettings);
524 Объявляет — TUniquePtr<IFFTAlgorithm> UniqueFFTAlgorithm = FFFTFactory::NewFFTAlgorithm(FFTSettings);
525 Если (!UniqueFFTAlgorithm.IsValid())
527   Вызывает UE_LOGF(LogSignalProcessing, Error, "Failed to create uniform partition convolution algorithm due to failed FFT creation")
528   Возвращает TUniquePtr<IConvolutionAlgorithm>()
532 Объявляет — TSharedRef<IFFTAlgorithm> FFTRef(UniqueFFTAlgorithm.Release());
535 Объявляет — FUniformPartitionConvolutionSettings UPConvSettings;
536 Записывает в UPConvSettings.NumInputChannels значение InSettings.NumInputChannels
537 Записывает в UPConvSettings.NumOutputChannels значение InSettings.NumOutputChannels
538 Записывает в UPConvSettings.NumImpulseResponses значение InSettings.NumImpulseResponses
539 Записывает в UPConvSettings.MaxNumImpulseResponseSamples значение InSettings.MaxNumImpulseResponseSamples
541 Возвращает MakeUnique<FUniformPartitionConvolution>(UPConvSettings, FFTRef)
```

<a id="sym-1551877"></a>

## Audio::FUniformPartitionConvolutionFactory::FFTSettingsFromConvolutionSettings

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.cpp, строка 544 · function

```
FFFTSettings Audio::FUniformPartitionConvolutionFactory::FFTSettingsFromConvolutionSettings(const FConvolutionSettings & InConvolutionSettings)
```

AST · строки 544–562

```
546 Объявляет — FFFTSettings FFTSettings;
547 Записывает в FFTSettings.bEnableHardwareAcceleration значение InConvolutionSettings.bEnableHardwareAcceleration
548 Записывает в FFTSettings.bArrays128BitAligned значение true
550 Объявляет — int32 Log2FFTSize = 0;
552 Если (InConvolutionSettings.BlockNumSamples)
554   Объявляет — int32 Log2BlockSize = FMath::CountTrailingZeros(InConvolutionSettings.BlockNumSamples);
556   Записывает в Log2FFTSize значение Log2BlockSize + 1
559 Записывает в FFTSettings.Log2Size значение Log2FFTSize
561 Возвращает FFTSettings
```

<a id="sym-1551878"></a>

## Audio::FUniformPartitionConvolution::FUniformPartitionConvolution

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 53 · prototype

```
Audio::FUniformPartitionConvolution::FUniformPartitionConvolution(const FUniformPartitionConvolutionSettings & InSettings,FSharedFFTRef InFFTAlgorithm)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551841)

Комментарий исходника

```
Create a Uniform Partition Convolution Algorithm

@params InSettings - Settings for algorithm.
@param InFFTAlgorithm - FFTAlgorithm used to transform inputs, outputs and impulse responses.
```

<a id="sym-1551879"></a>

## Audio::FUniformPartitionConvolution::~FUniformPartitionConvolution

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 56 · prototype

```
Audio::FUniformPartitionConvolution::~FUniformPartitionConvolution()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551842)

Комментарий исходника

```
Destructor.
```

<a id="sym-1551880"></a>

## Audio::FUniformPartitionConvolution::GetNumSamplesInBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 59 · prototype

```
int32 Audio::FUniformPartitionConvolution::GetNumSamplesInBlock() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551843)

Комментарий исходника

```
Returns the number of samples in an audio block.
```

<a id="sym-1551881"></a>

## Audio::FUniformPartitionConvolution::GetNumAudioInputs

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 62 · prototype

```
int32 Audio::FUniformPartitionConvolution::GetNumAudioInputs() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551844)

Комментарий исходника

```
Returns number of audio inputs.
```

<a id="sym-1551882"></a>

## Audio::FUniformPartitionConvolution::GetNumAudioOutputs

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 65 · prototype

```
int32 Audio::FUniformPartitionConvolution::GetNumAudioOutputs() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551845)

Комментарий исходника

```
Returns number of audio outputs.
```

<a id="sym-1551883"></a>

## Audio::FUniformPartitionConvolution::ProcessAudioBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 75 · prototype

```
void Audio::FUniformPartitionConvolution::ProcessAudioBlock(const float * const InSamples[],float * const OutSamples[])
```

[Разбор связанной реализации](symbols-1552.md#sym-1551846)

Комментарий исходника

```
Process one block of audio.

InSamples is processed by the impulse responses. The output is placed in OutSamples.

@params InSamples - A 2D array of input deinterleaved audio samples. InSamples[GetNumAudioInputs()][GetNumSamplesInBlock()]
@params OutSamples - A 2D array of output deinterleaved audio samples. OutSamples[GetNumAudioOutputs()][GetNumSamplesInBlock()]
```

<a id="sym-1551884"></a>

## Audio::FUniformPartitionConvolution::ResetAudioHistory

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 78 · prototype

```
void Audio::FUniformPartitionConvolution::ResetAudioHistory()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551847)

Комментарий исходника

```
Reset internal history buffer for all audio inputs.
```

<a id="sym-1551885"></a>

## Audio::FUniformPartitionConvolution::GetMaxNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 81 · prototype

```
int32 Audio::FUniformPartitionConvolution::GetMaxNumImpulseResponseSamples() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551848)

Комментарий исходника

```
Maximum supported length of impulse response.
```

<a id="sym-1551886"></a>

## Audio::FUniformPartitionConvolution::GetNumImpulseResponses

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 84 · prototype

```
int32 Audio::FUniformPartitionConvolution::GetNumImpulseResponses() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551849)

Комментарий исходника

```
Return the number of impulse responses.
```

<a id="sym-1551887"></a>

## Audio::FUniformPartitionConvolution::GetNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 87 · prototype

```
int32 Audio::FUniformPartitionConvolution::GetNumImpulseResponseSamples(int32 InImpulseResponseIndex) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551850)

Комментарий исходника

```
Return the number of samples in an impulse response.
```

<a id="sym-1551888"></a>

## Audio::FUniformPartitionConvolution::SetImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 90 · prototype

```
void Audio::FUniformPartitionConvolution::SetImpulseResponse(int32 InImpulseResponseIndex,const float * InSamples,int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551851)

Комментарий исходника

```
Set impulse response values.
```

<a id="sym-1551889"></a>

## Audio::FUniformPartitionConvolution::SetMatrixGain

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 96 · prototype

```
void Audio::FUniformPartitionConvolution::SetMatrixGain(int32 InAudioInputIndex,int32 InImpulseResponseIndex,int32 InAudioOutputIndex,float InGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551852)

Комментарий исходника

```
Sets the gain between an audio input channel, impulse response and audio output channel.

([audio inputs] * [impulse responses]) x [gain matrix] = [audio outputs]
```

<a id="sym-1551890"></a>

## Audio::FUniformPartitionConvolution::GetMatrixGain

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 102 · prototype

```
float Audio::FUniformPartitionConvolution::GetMatrixGain(int32 InAudioInputIndex,int32 InImpulseResponseIndex,int32 InAudioOutputIndex) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551853)

Комментарий исходника

```
Gets the gain between an audio input channel, impulse response and audio output channel.

([audio inputs] * [impulse responses]) x [gain matrix] = [audio outputs]
```

<a id="sym-1551891"></a>

## Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::FInputTransformOutputGroup

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 112 · function

```
Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::FInputTransformOutputGroup(int32 InInputIndex,int32 InTransformIndex,int32 InOutputIndex)
```

AST · строки 112–114

```
113 Инициализирует — : TTuple<int32, int32, int32>(InInputIndex, InTransformIndex, InOutputIndex)
114 Пустое тело функции.
```

<a id="sym-1551892"></a>

## Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::GetInputIndex

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 116 · function

```
int32 Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::GetInputIndex() const
```

AST · строки 116–119

```
118 Возвращает Get<0>()
```

<a id="sym-1551893"></a>

## Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::GetTransformIndex

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 121 · function

```
int32 Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::GetTransformIndex() const
```

AST · строки 121–124

```
123 Возвращает Get<1>()
```

<a id="sym-1551894"></a>

## Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::GetOutputIndex

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 126 · function

```
int32 Audio::FUniformPartitionConvolution::FInputTransformOutputGroup::GetOutputIndex() const
```

AST · строки 126–129

```
128 Возвращает Get<2>()
```

<a id="sym-1551895"></a>

## Audio::FUniformPartitionConvolution::VectorComplexMultiplyAdd

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 133 · prototype

```
void Audio::FUniformPartitionConvolution::VectorComplexMultiplyAdd(const FAlignedFloatBuffer & InA,const FAlignedFloatBuffer & InB,FAlignedFloatBuffer & Out) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551854)

Комментарий исходника

```
Vector optimized complex multiply add
```

<a id="sym-1551896"></a>

## Audio::FUniformPartitionConvolution::VectorMultiplyByConstant

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 136 · prototype

```
void Audio::FUniformPartitionConvolution::VectorMultiplyByConstant(const FAlignedFloatBuffer & InBuffer,float InConstant,FAlignedFloatBuffer & OutBuffer) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551855)

Комментарий исходника

```
Vector optimized multiply
```

<a id="sym-1551897"></a>

## Audio::FUniformPartitionConvolution::FInput::FInput

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 144 · prototype

```
Audio::FUniformPartitionConvolution::FInput::FInput(FSharedFFTRef InFFTAlgorithm)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551856)

<a id="sym-1551898"></a>

## Audio::FUniformPartitionConvolution::FInput::PushBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 147 · prototype

```
void Audio::FUniformPartitionConvolution::FInput::PushBlock(const float * InSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551857)

Комментарий исходника

```
Add one block of audio samples.
```

<a id="sym-1551899"></a>

## Audio::FUniformPartitionConvolution::FInput::GetTransformedBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 150 · prototype

```
const FAlignedFloatBuffer & Audio::FUniformPartitionConvolution::FInput::GetTransformedBlock() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551858)

Комментарий исходника

```
Reference to latest transformed block.
```

<a id="sym-1551900"></a>

## Audio::FUniformPartitionConvolution::FInput::Reset

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 153 · prototype

```
void Audio::FUniformPartitionConvolution::FInput::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551859)

Комментарий исходника

```
Clears the transformed block
```

<a id="sym-1551901"></a>

## Audio::FUniformPartitionConvolution::FOutput::FOutput

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 175 · prototype

```
Audio::FUniformPartitionConvolution::FOutput::FOutput(int32 InNumBlocks,FSharedFFTRef InFFTAlgorithm)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551860)

Комментарий исходника

```
Construct an output

@param InNumBlocks - Number of running history blocks
@param InFFTAlgorithm - FFT algorithm for performing inverse FFT.
```

<a id="sym-1551902"></a>

## Audio::FUniformPartitionConvolution::FOutput::~FOutput

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 177 · prototype

```
Audio::FUniformPartitionConvolution::FOutput::~FOutput()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551861)

<a id="sym-1551903"></a>

## Audio::FUniformPartitionConvolution::FOutput::GetTransformedBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 180 · prototype

```
FAlignedFloatBuffer & Audio::FUniformPartitionConvolution::FOutput::GetTransformedBlock(int32 InBlockIndex)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551862)

Комментарий исходника

```
Returns the history block at the given index.
```

<a id="sym-1551904"></a>

## Audio::FUniformPartitionConvolution::FOutput::PopBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 183 · prototype

```
void Audio::FUniformPartitionConvolution::FOutput::PopBlock()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551863)

Комментарий исходника

```
Pop the latest block without performing inverse FFT
```

<a id="sym-1551905"></a>

## Audio::FUniformPartitionConvolution::FOutput::PopBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 187 · prototype

```
void Audio::FUniformPartitionConvolution::FOutput::PopBlock(float * OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551864)

Комментарий исходника

```
Pop the latest block and perform inverse fft.
Out samples should hold InFFTAlgorithm->Size() / 2 floats.
```

<a id="sym-1551906"></a>

## Audio::FUniformPartitionConvolution::FOutput::Reset

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 190 · prototype

```
void Audio::FUniformPartitionConvolution::FOutput::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551865)

Комментарий исходника

```
Reset history of output blocks.
```

<a id="sym-1551907"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::FImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 214 · prototype

```
Audio::FUniformPartitionConvolution::FImpulseResponse::FImpulseResponse(int32 InNumBlocks,FSharedFFTRef InFFTAlgorithm)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551866)

Комментарий исходника

```
Constructor

@params InNumBlocks - Maximum number of FFT blocks
@param InFFTAlgorithm - FFT algorithm to convert samples to fourier.
```

<a id="sym-1551908"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::~FImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 216 · prototype

```
Audio::FUniformPartitionConvolution::FImpulseResponse::~FImpulseResponse()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551867)

<a id="sym-1551909"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::SetImpulseResponse

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 219 · prototype

```
void Audio::FUniformPartitionConvolution::FImpulseResponse::SetImpulseResponse(const float * InSamples,int32 InNum)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551868)

Комментарий исходника

```
Sets the impulse response.
```

<a id="sym-1551910"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::GetTransformedBlock

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 222 · prototype

```
const FAlignedFloatBuffer & Audio::FUniformPartitionConvolution::FImpulseResponse::GetTransformedBlock(int32 InBlockIndex) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551869)

Комментарий исходника

```
Returns a block of the transformed impulse response.
```

<a id="sym-1551911"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumActiveBlocks

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 227 · prototype

```
int32 Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumActiveBlocks() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551870)

Комментарий исходника

```
Returns the number of active blocks. This may be less than the maximum
number of blocks if the impulse response is shorter than the maximum
number of impulse response samples.
```

<a id="sym-1551912"></a>

## Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 230 · prototype

```
int32 Audio::FUniformPartitionConvolution::FImpulseResponse::GetNumImpulseResponseSamples() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551871)

Комментарий исходника

```
Returns the number of samples in the impulse response.
```

<a id="sym-1551913"></a>

## Audio::FUniformPartitionConvolutionFactory::~FUniformPartitionConvolutionFactory

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 264 · prototype

```
Audio::FUniformPartitionConvolutionFactory::~FUniformPartitionConvolutionFactory()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551872)

<a id="sym-1551914"></a>

## Audio::FUniformPartitionConvolutionFactory::GetFactoryName

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 267 · prototype

```
const FName Audio::FUniformPartitionConvolutionFactory::GetFactoryName() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551873)

Комментарий исходника

```
Name of this particular factory.
```

<a id="sym-1551915"></a>

## Audio::FUniformPartitionConvolutionFactory::IsHardwareAccelerated

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 270 · prototype

```
bool Audio::FUniformPartitionConvolutionFactory::IsHardwareAccelerated() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551874)

Комментарий исходника

```
If true, this implementation uses hardware acceleration.
```

<a id="sym-1551916"></a>

## Audio::FUniformPartitionConvolutionFactory::AreConvolutionSettingsSupported

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 273 · prototype

```
bool Audio::FUniformPartitionConvolutionFactory::AreConvolutionSettingsSupported(const FConvolutionSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551875)

Комментарий исходника

```
Returns true if the input settings are supported by this factory.
```

<a id="sym-1551917"></a>

## Audio::FUniformPartitionConvolutionFactory::NewConvolutionAlgorithm

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 276 · prototype

```
TUniquePtr<IConvolutionAlgorithm> Audio::FUniformPartitionConvolutionFactory::NewConvolutionAlgorithm(const FConvolutionSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551876)

Комментарий исходника

```
Creates a new Convolution algorithm.
```

<a id="sym-1551918"></a>

## Audio::FUniformPartitionConvolutionFactory::FFTSettingsFromConvolutionSettings

Source/Runtime/SignalProcessing/Private/UniformPartitionConvolution.h, строка 281 · prototype

```
FFFTSettings Audio::FUniformPartitionConvolutionFactory::FFTSettingsFromConvolutionSettings(const FConvolutionSettings & InConvolutionSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551877)

Комментарий исходника

```
Convert the convolution settings into FFTAlgorithm settings.
```

<a id="sym-1551919"></a>

## Audio::FVariablePoleFilter::Init

Source/Runtime/SignalProcessing/Private/VariablePoleFilter.cpp, строка 7 · function

```
void Audio::FVariablePoleFilter::Init(EFilterOrder InOrder,const float InSampleRate,const int32 InNumChannels,const float InFrequency,const EBiquadFilter::Type InType,const float InBandwidth,const float InGain)
```

AST · строки 7–29

```
15 Записывает в NumFilters значение (int32)InOrder
16 Записывает в NumChannels значение InNumChannels
17 Записывает в Type значение InType
19 Если (Filters.Num() > 0)
21   Вызывает Filters.Reset(NumFilters)
24 Вызывает Filters.AddDefaulted(NumFilters)
25 Цикл — for (int32 FilterId = 0; FilterId < NumFilters; FilterId++)
27   Вызывает Filters[FilterId].Init(InSampleRate, InNumChannels, InType, InFrequency, InBandwidth, InGain)
```

<a id="sym-1551920"></a>

## Audio::FVariablePoleFilter::SetParams

Source/Runtime/SignalProcessing/Private/VariablePoleFilter.cpp, строка 31 · function

```
void Audio::FVariablePoleFilter::SetParams(const EBiquadFilter::Type InFilterType,const float InCutoffFrequency,const float InBandwidth,const float InGain)
```

AST · строки 31–37

```
33 Цикл — for (int32 FilterId = 0; FilterId < NumFilters; FilterId++)
35   Вызывает Filters[FilterId].SetParams(InFilterType, InCutoffFrequency, InBandwidth, InGain)
```

<a id="sym-1551921"></a>

## Audio::FVariablePoleFilter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/VariablePoleFilter.cpp, строка 39 · function

```
void Audio::FVariablePoleFilter::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 39–52

```
41 Если (!ensure(NumFilters >= 1))
43   Завершает вызов без значения
46 Вызывает Filters[0].ProcessAudioFrame(InFrame, OutFrame)
48 Цикл — for (int32 FilterId = 1; FilterId < NumFilters; FilterId++)
50   Вызывает Filters[FilterId].ProcessAudioFrame(OutFrame, OutFrame)
```

<a id="sym-1551922"></a>

## Audio::FVariablePoleFilter::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/VariablePoleFilter.cpp, строка 54 · function

```
void Audio::FVariablePoleFilter::ProcessAudioBuffer(const float * InFrame,float * OutFrame,const int32 NumFrames)
```

AST · строки 54–76

```
56 Если (!ensure(NumFilters >= 1))
58   Завершает вызов без значения
61 Объявляет — const float* InPtr = InFrame;
62 Объявляет — float* OutPtr = OutFrame;
64 Цикл — for (int32 FrameId = 0; FrameId < NumFrames; FrameId++)
66   Вызывает Filters[0].ProcessAudioFrame(InPtr, OutPtr)
68   Цикл — for (int32 FilterId = 1; FilterId < NumFilters; FilterId++)
70     Вызывает Filters[FilterId].ProcessAudioFrame(OutPtr, OutPtr)
73   Обновляет InPtr операцией += с NumChannels
74   Обновляет OutPtr операцией += с NumChannels
```

<a id="sym-1551923"></a>

## Audio::FVariablePoleFilter::Reset

Source/Runtime/SignalProcessing/Private/VariablePoleFilter.cpp, строка 78 · function

```
void Audio::FVariablePoleFilter::Reset()
```

AST · строки 78–84

```
80 Цикл — for (int32 FilterId = 1; FilterId < NumFilters; FilterId++)
82   Вызывает Filters[FilterId].Reset()
```

<a id="sym-1551924"></a>

## Audio::IDiscretePanner::SphericalToUnitCartesian

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 43 · function

```
FVector3f Audio::IDiscretePanner::SphericalToUnitCartesian(const float InAzimuthDegs,const float InElevationDegs)
```

AST · строки 43–54

```
50 Объявляет — const float AzimuthRads = FMath::DegreesToRadians(InAzimuthDegs - 90.f);
51 Объявляет — const float ElevationRads = FMath::DegreesToRadians(90.f - InElevationDegs);
52 Объявляет — const FVector3f Dir = FVector2f(ElevationRads,AzimuthRads).SphericalToUnitCartesian();
53 Возвращает Dir
```

<a id="sym-1551925"></a>

## Audio::FVBap2D::FVBap2D

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 56 · function

```
Audio::FVBap2D::FVBap2D(const TArray<FSpeaker> & InSpeakers)
```

Передаёт управление BuildSpans с аргументами InSpeakers. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает BuildSpans(InSpeakers)
```

<a id="sym-1551926"></a>

## Audio::FVBap2D::FindBestSpan

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 61 · function

```
int32 Audio::FVBap2D::FindBestSpan(const float InAzimuthDegrees) const
```

AST · строки 61–72

```
65 Объявляет — auto CompareByAzimuth = [](const FSpan& Value) -> float { return Value.A.AzimuthDegrees; };
66 Объявляет — int32 Index = Algo::UpperBoundBy(Spans, InAzimuthDegrees, CompareByAzimuth);
70 Записывает в Index значение (Index - 1 + Spans.Num()) % Spans.Num()
71 Возвращает Index
```

<a id="sym-1551927"></a>

## Audio::FVBap2D::FindBestSpan::__anon883c7fa60102

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 65 · function

```
float Audio::FVBap2D::FindBestSpan::__anon883c7fa60102(const FSpan& Value)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — []
65 Возвращает Value.A.AzimuthDegrees
```

<a id="sym-1551928"></a>

## Audio::FVBap2D::ComputeGains

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 74 · function

```
bool Audio::FVBap2D::ComputeGains(const FInputParams & InParams,FOutputParams & OutResults) const
```

AST · строки 74–163

```
76 Вызывает OutResults.Reset()
79 Если (Spans.Num() == 0)
81   Возвращает false
85 Если (Spans.Num() == 1 && Spans[0].A.ChannelID == Spans[0].B.ChannelID)
88   Вызывает OutResults.Results.Emplace(Spans[0].A.ChannelID, Spans[0].A.ChannelIndex, 1.f)
89   Возвращает true
93 Объявляет — const int32 BestSpan = FindBestSpan(InParams.AzimuthDegrees);
94 Если (BestSpan == INDEX_NONE)
96   Возвращает false
99 Вызывает check(Spans.IsValidIndex(BestSpan))
100 Объявляет — const FSpan& Span = Spans[BestSpan];
103 Объявляет — float AzimuthClamped = InParams.AzimuthDegrees;
104 Записывает в AzimuthClamped значение FMath::Clamp(AzimuthClamped, -180.f, 180.f)
117 Если (InParams.bAllowAzimuthMirroring && MinAzimuth > -90.f && MaxAzimuth <= 90.f )
119   Если (AzimuthClamped > 90.f)
121     Записывает в AzimuthClamped значение 180.f - AzimuthClamped
123   Иначе
123     Если (AzimuthClamped < -90.f)
125       Записывает в AzimuthClamped значение -180 - AzimuthClamped
135 Объявляет — const FVector3f SourceDir = SphericalToUnitCartesian(AzimuthClamped, 0.f);
137 Объявляет — FVector2f P(SourceDir.X, SourceDir.Y);
138 Записывает в P значение P.GetSafeNormal()
139 Объявляет — const TMatrix2x2 L( Span.DirA.X, Span.DirA.Y, Span.DirB.X, Span.DirB.Y);
142 Объявляет — const float LDet = L.Determinant();
143 Если (!ensure(!FMath::IsNearlyZero(LDet)))
145   Возвращает false
147 Объявляет — const TMatrix2x2 Li = L.Inverse();
149 Объявляет — FVector2f G = Li.TransformVector(P);
150 Записывает в G значение FVector2f::Clamp(G, FVector2f::ZeroVector,FVector2f::UnitVector)
151 Записывает в G значение G.GetSafeNormal()
153 Вызывает OutResults.Results.Emplace( Span.A.ChannelID, Span.A.ChannelIndex, G.X)
154 Вызывает OutResults.Results.Emplace( Span.B.ChannelID, Span.B.ChannelIndex, G.Y)
157 Вызывает OutResults.Results.Sort([](const FPanResult& A, const FPanResult& B) { return A.ChannelID.FastLess(B.ChannelID); })
162 Возвращает true
```

<a id="sym-1551929"></a>

## Audio::FVBap2D::ComputeGains::__anon883c7fa60202

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 158 · function

```
Audio::FVBap2D::ComputeGains::__anon883c7fa60202(const FPanResult& A, const FPanResult& B)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — []
159 Возвращает A.ChannelID.FastLess(B.ChannelID)
```

<a id="sym-1551930"></a>

## Audio::FVBap2D::BuildSpans

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 165 · function

```
void Audio::FVBap2D::BuildSpans(const TArray<FSpeaker> & InSpeakers)
```

AST · строки 165–250

```
168 Вызывает check(InSpeakers.Num() >= 1)
170 Операция — struct FSortedSpeaker { FSpeaker Speaker; FVector2f Dir; }
177 Объявляет — TArray<FSortedSpeaker> SortedSpeakers;
178 Цикл — for (int32 i = 0; i < InSpeakers.Num(); ++i)
180   Объявляет — const FSpeaker& Speaker = InSpeakers[i];
183   Если (!FMath::IsNearlyZero(Speaker.ElevationDegrees))
185     Переходит к следующей итерации — continue;
189   Вызывает check(Speaker.AzimuthDegrees <= 180.f)
190   Вызывает check(Speaker.AzimuthDegrees >= -180.f)
191   Объявляет — const float AzimuthRads = FMath::DegreesToRadians(Speaker.AzimuthDegrees - 90);
192   Объявляет — const FVector2f Spherical{ FMath::DegreesToRadians(90), AzimuthRads };
193   Объявляет — const FVector3f Dir3D = Spherical.SphericalToUnitCartesian();
194   Объявляет — FVector2f Dir2D(Dir3D);
194   Вызывает Dir2D.Normalize()
195   Вызывает check(FMath::IsNearlyEqual(Dir2D.Length(), 1, KINDA_SMALL_NUMBER))
196   Вызывает check(!SortedSpeakers.ContainsByPredicate([&](const FSortedSpeaker& Value) { return Value.Speaker.ChannelID == Speaker.ChannelID; }))
197   Вызывает check(!SortedSpeakers.ContainsByPredicate([&](const FSortedSpeaker& Value) { return FMath::IsNearlyEqual(Value.Speaker.AzimuthDegrees,Speaker.AzimuthDegrees); }))
198   Вызывает SortedSpeakers.Emplace(Speaker, Dir2D)
199   Записывает в MinAzimuth значение FMath::Min(MinAzimuth, Speaker.AzimuthDegrees)
200   Записывает в MaxAzimuth значение FMath::Max(MaxAzimuth, Speaker.AzimuthDegrees)
204 Вызывает SortedSpeakers.Sort([](const FSortedSpeaker& A, const FSortedSpeaker& B) -> bool { return A.Speaker.AzimuthDegrees < B.Speaker.AzimuthDegrees; })
206 Объявляет — auto CalculateWidth = [](const float A, const float B) -> float { if (A < B) { return B - A; } return 360 - (A - B); };
216 Вызывает Spans.Empty()
217 Цикл — for (int32 i = 0; i < SortedSpeakers.Num(); i++)
219   Объявляет — const int32 NextIndex = (i + 1) % SortedSpeakers.Num();
220   Объявляет — const FSortedSpeaker& Speaker = SortedSpeakers[i];
221   Объявляет — const FSortedSpeaker& NextSpeaker = SortedSpeakers[NextIndex];
224   Объявляет — const float SpanWidth = CalculateWidth(Speaker.Speaker.AzimuthDegrees, NextSpeaker.Speaker.AzimuthDegrees);
228   Если (FMath::Abs(SpanWidth) < 180.f || SortedSpeakers.Num() == 1)
230     Вызывает Spans.Add( { .A = Speaker.Speaker, .B = NextSpeaker.Speaker, .DirA = Speaker.Dir, .DirB = NextSpeaker.Dir })
238   Иначе
```

<a id="sym-1551931"></a>

## Audio::FVBap2D::BuildSpans::__anon883c7fa60302

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 196 · function

```
Audio::FVBap2D::BuildSpans::__anon883c7fa60302(const FSortedSpeaker& Value)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [&]
196 Возвращает Value.Speaker.ChannelID == Speaker.ChannelID
```

<a id="sym-1551932"></a>

## Audio::FVBap2D::BuildSpans::__anon883c7fa60402

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 197 · function

```
Audio::FVBap2D::BuildSpans::__anon883c7fa60402(const FSortedSpeaker& Value)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [&]
197 Возвращает FMath::IsNearlyEqual(Value.Speaker.AzimuthDegrees,Speaker.AzimuthDegrees)
```

<a id="sym-1551933"></a>

## Audio::FVBap2D::BuildSpans::__anon883c7fa60502

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 204 · function

```
bool Audio::FVBap2D::BuildSpans::__anon883c7fa60502(const FSortedSpeaker& A, const FSortedSpeaker& B)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает A.Speaker.AzimuthDegrees < B.Speaker.AzimuthDegrees
```

<a id="sym-1551934"></a>

## Audio::FVBap2D::BuildSpans::__anon883c7fa60602

Source/Runtime/SignalProcessing/Private/Vbap.cpp, строка 207 · function

```
float Audio::FVBap2D::BuildSpans::__anon883c7fa60602(const float A, const float B)
```

Лямбда AST · строки 207–213

```
206 Захват лямбды — []
208 Если (A < B)
210   Возвращает B - A
212 Возвращает 360 - (A - B)
```

<a id="sym-1551935"></a>

## Audio::FVectorComplexFFT::FVectorComplexFFT

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 26 · function

```
Audio::FVectorComplexFFT::FVectorComplexFFT(int32 InLog2FFTSize)
```

AST · строки 26–43

```
27 Инициализирует — : Log2FFTSize(InLog2FFTSize) , FFTSize(0) , NumFloats(0)
31 Вызывает check(Log2FFTSize >= MinLog2FFTSize)
32 Вызывает check(Log2FFTSize <= MaxLog2FFTSize)
34 Записывает в FFTSize значение 1 << Log2FFTSize
35 Записывает в NumFloats значение 2 * FFTSize
37 Вызывает InverseWorkBuffer.AddUninitialized(NumFloats)
40 Вызывает GenerateRadix4Weights()
41 Вызывает GenerateFinalIndices()
42 Вызывает GenerateFinalWeights()
```

<a id="sym-1551936"></a>

## Audio::FVectorComplexFFT::~FVectorComplexFFT

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 45 · function

```
Audio::FVectorComplexFFT::~FVectorComplexFFT()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1551937"></a>

## Audio::FVectorComplexFFT::ForwardComplexToComplex

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 53 · function

```
void Audio::FVectorComplexFFT::ForwardComplexToComplex(const float * RESTRICT InComplex,float * RESTRICT OutComplex)
```

AST · строки 53–104

```
58 Объявляет — int32 CompletedStages = 0;
60 Если (Log2FFTSize & 1)
64   Вызывает Radix8ButterflyConstantWeight(InComplex, OutComplex, Log2FFTSize)
65   Записывает в CompletedStages значение 3
67 Иначе
71   Вызывает Radix4ButterflyConstantWeight(InComplex, OutComplex, Log2FFTSize)
72   Записывает в CompletedStages значение 2
77 Цикл — for (int32 StageIndex = CompletedStages; StageIndex < Log2FFTSize - 4 ; StageIndex += 2 )
79   Вызывает Radix4ButterflyConstantWeight(OutComplex, OutComplex, Log2FFTSize - StageIndex)
85 Цикл — for (int32 ButterflyIndex = 1 ; CompletedStages < (Log2FFTSize - 4) ; CompletedStages += 2)
87   Цикл — for ( ; ButterflyIndex < (1 << CompletedStages); ++ButterflyIndex )
89     Цикл — for (int32 StageIndex = CompletedStages; StageIndex < Log2FFTSize - 4 ; StageIndex += 2 )
91       Вызывает Radix4Butterfly(OutComplex, ButterflyIndex, Log2FFTSize - StageIndex, Radix4Weights[ButterflyIndex])
96 Если (CompletedStages < (Log2FFTSize - 2))
99   Вызывает Radix4Butterfly2ndToFinal(OutComplex, Log2FFTSize - 4)
103 Вызывает Radix4ButterflyFinal(OutComplex, Log2FFTSize - 2)
```

<a id="sym-1551938"></a>

## Audio::FVectorComplexFFT::InverseComplexToComplex

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 106 · function

```
void Audio::FVectorComplexFFT::InverseComplexToComplex(const float * RESTRICT InComplex,float * RESTRICT OutComplex)
```

AST · строки 106–119

```
110 Объявляет — float* WorkData = InverseWorkBuffer.GetData();
112 Вызывает ScaledComplexConjugate(InComplex, 1.f, WorkData, NumFloats)
114 Вызывает ForwardComplexToComplex(WorkData, OutComplex)
116 Объявляет — const float Scale = 1.f / static_cast<float>(FFTSize);
118 Вызывает ScaledComplexConjugate(OutComplex, Scale, OutComplex, NumFloats)
```

<a id="sym-1551939"></a>

## Audio::FVectorComplexFFT::ScaledComplexConjugate

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 213 · function

```
void Audio::FVectorComplexFFT::ScaledComplexConjugate(const float * InValues,float Scale,float * OutValues,int32 Num)
```

Передаёт управление ArrayScaledComplexConjugate с аргументами InValues, Num, OutValues, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает ArrayScaledComplexConjugate(InValues, Num, OutValues, Scale)
```

<a id="sym-1551940"></a>

## Audio::FVectorComplexFFT::Radix4ButterflyConstantWeight

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 219 · function

```
void Audio::FVectorComplexFFT::Radix4ButterflyConstantWeight(const float * InValues,float * OutValues,int32 InStageIndex)
```

AST · строки 219–270

```
227 Вызывает check(InStageIndex >= 3)
230 Объявляет — const int NumButterflies = 1 << (InStageIndex - 2);
232 Объявляет — const VectorRegister4Float SignFlipImag = MakeVectorRegisterFloat(1.f, -1.f, 1.f, -1.f);
234 Объявляет — const int32 Offset0 = 0;
235 Объявляет — const int32 Offset1 = 2 * NumButterflies;
236 Объявляет — const int32 Offset2 = 4 * NumButterflies;
237 Объявляет — const int32 Offset3 = 6 * NumButterflies;
239 Цикл — for (int32 i = 0; i < NumButterflies; i += 2)
241   Объявляет — const int32 Pos = 2 * i;
242   Объявляет — const int32 Pos0 = Offset0 + Pos;
243   Объявляет — const int32 Pos1 = Offset1 + Pos;
244   Объявляет — const int32 Pos2 = Offset2 + Pos;
245   Объявляет — const int32 Pos3 = Offset3 + Pos;
247   Объявляет — VectorRegister4Float A0 = VectorLoad(&InValues[Pos0]);
248   Объявляет — VectorRegister4Float A1 = VectorLoad(&InValues[Pos1]);
249   Объявляет — VectorRegister4Float A2 = VectorLoad(&InValues[Pos2]);
250   Объявляет — VectorRegister4Float A3 = VectorLoad(&InValues[Pos3]);
252   Объявляет — VectorRegister4Float C0 = VectorAdd(A0, A2);
253   Объявляет — VectorRegister4Float C2 = VectorSubtract(A0, A2);
254   Объявляет — VectorRegister4Float C1 = VectorAdd(A1, A3);
255   Объявляет — VectorRegister4Float C3 = VectorSubtract(A1, A3);
257   Объявляет — VectorRegister4Float C3Conj = VectorMultiply(C3, SignFlipImag);
258   Объявляет — VectorRegister4Float C3ConjSwizzle = VectorSwizzle(C3Conj, 1, 0, 3, 2);
260   Объявляет — VectorRegister4Float D0 = VectorAdd(C1, C0);
261   Объявляет — VectorRegister4Float D1 = VectorSubtract(C0, C1);
262   Объявляет — VectorRegister4Float D2 = VectorAdd(C2, C3ConjSwizzle);
263   Объявляет — VectorRegister4Float D3 = VectorSubtract(C2, C3ConjSwizzle);
265   Вызывает VectorStore(D0, &OutValues[Pos0])
266   Вызывает VectorStore(D1, &OutValues[Pos1])
267   Вызывает VectorStore(D2, &OutValues[Pos2])
268   Вызывает VectorStore(D3, &OutValues[Pos3])
```

<a id="sym-1551941"></a>

## Audio::FVectorComplexFFT::Radix8ButterflyConstantWeight

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 273 · function

```
void Audio::FVectorComplexFFT::Radix8ButterflyConstantWeight(const float * InValues,float * OutValues,int32 InStageIndex)
```

AST · строки 273–377

```
276 Объявляет — const float Sqrt2D2 = .7071067811865475244f;
284 Вызывает check(InStageIndex >= 4)
287 Объявляет — const int32 NumButterflies = 1 << (InStageIndex - 3);
289 Объявляет — const VectorRegister4Float SignFlipImag = MakeVectorRegisterFloat(1.f, -1.f, 1.f, -1.f);
290 Объявляет — const VectorRegister4Float VectorSqrt2D2 = MakeVectorRegisterFloat(Sqrt2D2, Sqrt2D2, Sqrt2D2, Sqrt2D2);
291 Объявляет — const VectorRegister4Float VectorNegSqrt2D2 = MakeVectorRegisterFloat(-Sqrt2D2, -Sqrt2D2, -Sqrt2D2, -Sqrt2D2);
293 Объявляет — const int32 Offset0 = 0;
294 Объявляет — const int32 Offset1 = 2 * NumButterflies;
295 Объявляет — const int32 Offset2 = 4 * NumButterflies;
296 Объявляет — const int32 Offset3 = 6 * NumButterflies;
297 Объявляет — const int32 Offset4 = 8 * NumButterflies;
298 Объявляет — const int32 Offset5 = 10 * NumButterflies;
299 Объявляет — const int32 Offset6 = 12 * NumButterflies;
300 Объявляет — const int32 Offset7 = 14 * NumButterflies;
302 Цикл — for (int32 i = 0; i < NumButterflies; i += 2)
304   Объявляет — const int32 Pos = 2 * i;
305   Объявляет — const int32 Pos0 = Pos;
306   Объявляет — const int32 Pos1 = Offset1 + Pos;
307   Объявляет — const int32 Pos2 = Offset2 + Pos;
308   Объявляет — const int32 Pos3 = Offset3 + Pos;
309   Объявляет — const int32 Pos4 = Offset4 + Pos;
310   Объявляет — const int32 Pos5 = Offset5 + Pos;
311   Объявляет — const int32 Pos6 = Offset6 + Pos;
312   Объявляет — const int32 Pos7 = Offset7 + Pos;
314   Объявляет — VectorRegister4Float A0 = VectorLoad(&InValues[Pos0]);
315   Объявляет — VectorRegister4Float A1 = VectorLoad(&InValues[Pos1]);
316   Объявляет — VectorRegister4Float A2 = VectorLoad(&InValues[Pos2]);
317   Объявляет — VectorRegister4Float A3 = VectorLoad(&InValues[Pos3]);
318   Объявляет — VectorRegister4Float A4 = VectorLoad(&InValues[Pos4]);
319   Объявляет — VectorRegister4Float A5 = VectorLoad(&InValues[Pos5]);
320   Объявляет — VectorRegister4Float A6 = VectorLoad(&InValues[Pos6]);
321   Объявляет — VectorRegister4Float A7 = VectorLoad(&InValues[Pos7]);
323   Объявляет — VectorRegister4Float B0 = VectorAdd(A0, A4);
324   Объявляет — VectorRegister4Float B1 = VectorAdd(A1, A5);
325   Объявляет — VectorRegister4Float B2 = VectorAdd(A2, A6);
326   Объявляет — VectorRegister4Float B3 = VectorAdd(A3, A7);
327   Объявляет — VectorRegister4Float B4 = VectorSubtract(A0, A4);
328   Объявляет — VectorRegister4Float B5 = VectorSubtract(A1, A5);
329   Объявляет — VectorRegister4Float B6 = VectorSubtract(A2, A6);
330   Объявляет — VectorRegister4Float B7 = VectorSubtract(A3, A7);
332   Объявляет — VectorRegister4Float B6Conj = VectorMultiply(SignFlipImag, B6);
333   Объявляет — VectorRegister4Float B6ConjSwizzle = VectorSwizzle(B6Conj, 1, 0, 3, 2);
335   Объявляет — VectorRegister4Float B7Conj = VectorMultiply(SignFlipImag, B7);
336   Объявляет — VectorRegister4Float B7ConjSwizzle = VectorSwizzle(B7Conj, 1, 0, 3, 2);
338   Объявляет — VectorRegister4Float C0 = VectorAdd(B0, B2);
339   Объявляет — VectorRegister4Float C1 = VectorAdd(B1, B3);
340   Объявляет — VectorRegister4Float C2 = VectorSubtract(B0, B2);
341   Объявляет — VectorRegister4Float C3 = VectorSubtract(B1, B3);
342   Объявляет — VectorRegister4Float C4 = VectorAdd(B4, B6ConjSwizzle);
343   Объявляет — VectorRegister4Float C5 = VectorAdd(B5, B7ConjSwizzle);
344   Объявляет — VectorRegister4Float C6 = VectorSubtract(B4, B6ConjSwizzle);
345   Объявляет — VectorRegister4Float C7 = VectorSubtract(B5, B7ConjSwizzle);
347   Объявляет — VectorRegister4Float C3Conj = VectorMultiply(SignFlipImag, C3);
348   Объявляет — VectorRegister4Float C3ConjSwizzle = VectorSwizzle(C3Conj, 1, 0, 3, 2);
350   Объявляет — VectorRegister4Float C5Conj = VectorMultiply(SignFlipImag, C5);
351   Объявляет — VectorRegister4Float C5ConjSwizzle = VectorSwizzle(C5Conj, 1, 0, 3, 2);
352   Объявляет — VectorRegister4Float T5 = VectorAdd(C5, C5ConjSwizzle);
354   Объявляет — VectorRegister4Float C7Swizzle = VectorSwizzle(C7, 1, 0, 3, 2);
356   Объявляет — VectorRegister4Float T7 = VectorMultiplyAdd(SignFlipImag, C7, C7Swizzle);
357   Объявляет — VectorRegister4Float T7Conj = VectorMultiply(T7, SignFlipImag);
359   Объявляет — VectorRegister4Float D0 = VectorAdd(C0, C1);
360   Объявляет — VectorRegister4Float D1 = VectorSubtract(C0, C1);
361   Объявляет — VectorRegister4Float D2 = VectorAdd(C2, C3ConjSwizzle);
362   Объявляет — VectorRegister4Float D3 = VectorSubtract(C2, C3ConjSwizzle);
363   Объявляет — VectorRegister4Float D4 = VectorMultiplyAdd(T5, VectorSqrt2D2, C4);
364   Объявляет — VectorRegister4Float D5 = VectorMultiplyAdd(T5, VectorNegSqrt2D2, C4);
365   Объявляет — VectorRegister4Float D6 = VectorMultiplyAdd(VectorNegSqrt2D2, T7Conj, C6);
366   Объявляет — VectorRegister4Float D7 = VectorMultiplyAdd(VectorSqrt2D2, T7Conj, C6);
368   Вызывает VectorStore(D0, &OutValues[Pos0])
369   Вызывает VectorStore(D1, &OutValues[Pos1])
370   Вызывает VectorStore(D2, &OutValues[Pos2])
371   Вызывает VectorStore(D3, &OutValues[Pos3])
372   Вызывает VectorStore(D4, &OutValues[Pos4])
373   Вызывает VectorStore(D5, &OutValues[Pos5])
374   Вызывает VectorStore(D6, &OutValues[Pos6])
375   Вызывает VectorStore(D7, &OutValues[Pos7])
```

<a id="sym-1551942"></a>

## Audio::FVectorComplexFFT::Radix4Butterfly

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 380 · function

```
void Audio::FVectorComplexFFT::Radix4Butterfly(float * InOutValues,int32 ButterflyIndex,int32 InStageIndex,const FRadix4Weight & Weights)
```

AST · строки 380–439

```
383 Объявляет — const int32 Stride = 1 << InStageIndex;
385 Объявляет — const int32 NumButterflies = 1 << (InStageIndex - 2);
388 Объявляет — const VectorRegister4Float Weight1Real = VectorLoad(Weights.W1R);
389 Объявляет — const VectorRegister4Float Weight1Imag = VectorLoad(Weights.W1I);
390 Объявляет — const VectorRegister4Float Weight2Real = VectorLoad(Weights.W2R);
391 Объявляет — const VectorRegister4Float Weight2Imag = VectorLoad(Weights.W2I);
392 Объявляет — const VectorRegister4Float Weight3Real = VectorLoad(Weights.W3R);
393 Объявляет — const VectorRegister4Float Weight3Imag = VectorLoad(Weights.W3I);
395 Объявляет — const VectorRegister4Float Weight3RealNeg = VectorLoad(Weights.W3RNeg);
396 Объявляет — const VectorRegister4Float Weight2RealNeg = VectorLoad(Weights.W2RNeg);
397 Объявляет — const VectorRegister4Float Weight1RealNeg = VectorLoad(Weights.W1RNeg);
398 Объявляет — const VectorRegister4Float Weight1RealD2 = VectorLoad(Weights.W1RD2);
399 Объявляет — const VectorRegister4Float Weight1RealD3 = VectorLoad(Weights.W1RD3);
402 Цикл — for (int32 i = 0; i < NumButterflies; i += 2)
404   Объявляет — const int32 Pos0 = 2 * (Stride * ButterflyIndex + i);
405   Объявляет — const int32 Pos1 = 2 * (Stride * ButterflyIndex + 1 * NumButterflies + i);
406   Объявляет — const int32 Pos2 = 2 * (Stride * ButterflyIndex + 2 * NumButterflies + i);
407   Объявляет — const int32 Pos3 = 2 * (Stride * ButterflyIndex + 3 * NumButterflies + i);
409   Объявляет — VectorRegister4Float A0 = VectorLoad(&InOutValues[Pos0]);
410   Объявляет — VectorRegister4Float A1 = VectorLoad(&InOutValues[Pos1]);
411   Объявляет — VectorRegister4Float A2 = VectorLoad(&InOutValues[Pos2]);
412   Объявляет — VectorRegister4Float A3 = VectorLoad(&InOutValues[Pos3]);
414   Объявляет — VectorRegister4Float A1Swizzle = VectorSwizzle(A1, 1, 0, 3, 2);
415   Объявляет — VectorRegister4Float A2Swizzle = VectorSwizzle(A2, 1, 0, 3, 2);
416   Объявляет — VectorRegister4Float A3Swizzle = VectorSwizzle(A3, 1, 0, 3, 2);
418   Объявляет — VectorRegister4Float B1 = VectorMultiplyAdd(A1Swizzle, Weight1Imag, A1);
419   Объявляет — VectorRegister4Float B2 = VectorMultiplyAdd(A2Swizzle, Weight2Imag, A2);
420   Объявляет — VectorRegister4Float B3 = VectorMultiplyAdd(A3Swizzle, Weight3Imag, A3);
422   Объявляет — VectorRegister4Float C0 = VectorMultiplyAdd(B2, Weight2Real, A0);
423   Объявляет — VectorRegister4Float C2 = VectorMultiplyAdd(B2, Weight2RealNeg, A0);
424   Объявляет — VectorRegister4Float C1 = VectorMultiplyAdd(B3, Weight3Real, B1);
425   Объявляет — VectorRegister4Float C3 = VectorMultiplyAdd(B3, Weight3RealNeg, B1);
427   Объявляет — VectorRegister4Float C3Swizzle = VectorSwizzle(C3, 1, 0, 3, 2);
429   Объявляет — VectorRegister4Float D0 = VectorMultiplyAdd(C1, Weight1Real, C0);
430   Объявляет — VectorRegister4Float D1 = VectorMultiplyAdd(C1, Weight1RealNeg, C0);
431   Объявляет — VectorRegister4Float D2 = VectorMultiplyAdd(C3Swizzle, Weight1RealD2, C2);
432   Объявляет — VectorRegister4Float D3 = VectorMultiplyAdd(C3Swizzle, Weight1RealD3, C2);
434   Вызывает VectorStore(D0, &InOutValues[Pos0])
435   Вызывает VectorStore(D1, &InOutValues[Pos1])
436   Вызывает VectorStore(D2, &InOutValues[Pos2])
437   Вызывает VectorStore(D3, &InOutValues[Pos3])
```

<a id="sym-1551943"></a>

## Audio::FVectorComplexFFT::Radix4Butterfly2ndToFinal

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 443 · function

```
void Audio::FVectorComplexFFT::Radix4Butterfly2ndToFinal(float * InOutValues,int32 StageIndex)
```

AST · строки 443–505

```
445 Объявляет — int32 NumPasses = 1 << StageIndex;
448 Объявляет — const int32 Stride = 16;
450 Цикл — for (int32 i = 0; i < NumPasses; ++i)
453   Объявляет — const FRadix4Weight& Weights = Radix4Weights[i];
455   Объявляет — const VectorRegister4Float Weight1Real = VectorLoad(Weights.W1R);
456   Объявляет — const VectorRegister4Float Weight1Imag = VectorLoad(Weights.W1I);
457   Объявляет — const VectorRegister4Float Weight2Real = VectorLoad(Weights.W2R);
458   Объявляет — const VectorRegister4Float Weight2Imag = VectorLoad(Weights.W2I);
459   Объявляет — const VectorRegister4Float Weight3Real = VectorLoad(Weights.W3R);
460   Объявляет — const VectorRegister4Float Weight3Imag = VectorLoad(Weights.W3I);
462   Объявляет — const VectorRegister4Float Weight3RealNeg = VectorLoad(Weights.W3RNeg);
463   Объявляет — const VectorRegister4Float Weight2RealNeg = VectorLoad(Weights.W2RNeg);
464   Объявляет — const VectorRegister4Float Weight1RealNeg = VectorLoad(Weights.W1RNeg);
465   Объявляет — const VectorRegister4Float Weight1RealD2 = VectorLoad(Weights.W1RD2);
466   Объявляет — const VectorRegister4Float Weight1RealD3 = VectorLoad(Weights.W1RD3);
468   Цикл — for (int32 j = 0; j < 4 ; j += 2)
470     Объявляет — const int32 Pos0 = 2 * (Stride * i + j);
471     Объявляет — const int32 Pos1 = 2 * (Stride * i + 4 + j);
472     Объявляет — const int32 Pos2 = 2 * (Stride * i + 8 + j);
473     Объявляет — const int32 Pos3 = 2 * (Stride * i + 12 + j);
475     Объявляет — VectorRegister4Float A0 = VectorLoad(&InOutValues[Pos0]);
476     Объявляет — VectorRegister4Float A1 = VectorLoad(&InOutValues[Pos1]);
477     Объявляет — VectorRegister4Float A2 = VectorLoad(&InOutValues[Pos2]);
478     Объявляет — VectorRegister4Float A3 = VectorLoad(&InOutValues[Pos3]);
480     Объявляет — VectorRegister4Float A1Swizzle = VectorSwizzle(A1, 1, 0, 3, 2);
481     Объявляет — VectorRegister4Float A2Swizzle = VectorSwizzle(A2, 1, 0, 3, 2);
482     Объявляет — VectorRegister4Float A3Swizzle = VectorSwizzle(A3, 1, 0, 3, 2);
484     Объявляет — VectorRegister4Float B1 = VectorMultiplyAdd(A1Swizzle, Weight1Imag, A1);
485     Объявляет — VectorRegister4Float B2 = VectorMultiplyAdd(A2Swizzle, Weight2Imag, A2);
486     Объявляет — VectorRegister4Float B3 = VectorMultiplyAdd(A3Swizzle, Weight3Imag, A3);
488     Объявляет — VectorRegister4Float C0 = VectorMultiplyAdd(B2, Weight2Real, A0);
489     Объявляет — VectorRegister4Float C1 = VectorMultiplyAdd(B3, Weight3Real, B1);
490     Объявляет — VectorRegister4Float C2 = VectorMultiplyAdd(B2, Weight2RealNeg, A0);
491     Объявляет — VectorRegister4Float C3 = VectorMultiplyAdd(B3, Weight3RealNeg, B1);
492     Объявляет — VectorRegister4Float C3Swizzle = VectorSwizzle(C3, 1, 0, 3, 2);
494     Объявляет — VectorRegister4Float D0 = VectorMultiplyAdd(C1, Weight1Real, C0);
495     Объявляет — VectorRegister4Float D1 = VectorMultiplyAdd(C1, Weight1RealNeg, C0);
496     Объявляет — VectorRegister4Float D2 = VectorMultiplyAdd(C3Swizzle, Weight1RealD2, C2);
497     Объявляет — VectorRegister4Float D3 = VectorMultiplyAdd(C3Swizzle, Weight1RealD3, C2);
499     Вызывает VectorStore(D0, &InOutValues[Pos0])
500     Вызывает VectorStore(D1, &InOutValues[Pos1])
501     Вызывает VectorStore(D2, &InOutValues[Pos2])
502     Вызывает VectorStore(D3, &InOutValues[Pos3])
```

<a id="sym-1551944"></a>

## Audio::FVectorComplexFFT::ReadFinalButterflyInputs

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 509 · function

```
void Audio::FVectorComplexFFT::ReadFinalButterflyInputs(const float * InValues,int32 InNumButterflies,int32 InReadIndex,FFinalInputs & OutValues)
```

AST · строки 509–537

```
511 Объявляет — const int32 Pos0 = 2 * (0 * InNumButterflies + 4 * InReadIndex);
512 Объявляет — const int32 Pos1 = Pos0 + 4;
513 Объявляет — const int32 Pos2 = 2 * (2 * InNumButterflies + 4 * InReadIndex);
514 Объявляет — const int32 Pos3 = Pos2 + 4;
515 Объявляет — const int32 Pos4 = 2 * (1 * InNumButterflies + 4 * InReadIndex);
516 Объявляет — const int32 Pos5 = Pos4 + 4;
517 Объявляет — const int32 Pos6 = 2 * (3 * InNumButterflies + 4 * InReadIndex);
518 Объявляет — const int32 Pos7 = Pos6 + 4;
520 Объявляет — VectorRegister4Float T0 = VectorLoad(&InValues[Pos0]);
521 Объявляет — VectorRegister4Float T1 = VectorLoad(&InValues[Pos1]);
522 Объявляет — VectorRegister4Float T2 = VectorLoad(&InValues[Pos2]);
523 Объявляет — VectorRegister4Float T3 = VectorLoad(&InValues[Pos3]);
524 Объявляет — VectorRegister4Float T4 = VectorLoad(&InValues[Pos4]);
525 Объявляет — VectorRegister4Float T5 = VectorLoad(&InValues[Pos5]);
526 Объявляет — VectorRegister4Float T6 = VectorLoad(&InValues[Pos6]);
527 Объявляет — VectorRegister4Float T7 = VectorLoad(&InValues[Pos7]);
529 Записывает в OutValues.A0 значение VectorShuffle(T0, T2, 0, 1, 0, 1)
530 Записывает в OutValues.A1 значение VectorShuffle(T4, T6, 0, 1, 0, 1)
531 Записывает в OutValues.A2 значение VectorShuffle(T0, T2, 2, 3, 2, 3)
532 Записывает в OutValues.A3 значение VectorShuffle(T4, T6, 2, 3, 2, 3)
533 Записывает в OutValues.A4 значение VectorShuffle(T1, T3, 0, 1, 0, 1)
534 Записывает в OutValues.A5 значение VectorShuffle(T5, T7, 0, 1, 0, 1)
535 Записывает в OutValues.A6 значение VectorShuffle(T1, T3, 2, 3, 2, 3)
536 Записывает в OutValues.A7 значение VectorShuffle(T5, T7, 2, 3, 2, 3)
```

<a id="sym-1551945"></a>

## Audio::FVectorComplexFFT::WriteFinalButterflyOutputs

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 540 · function

```
void Audio::FVectorComplexFFT::WriteFinalButterflyOutputs(const FFinalOutputs & InResult,int32 InNumButterflies,int32 InWriteIndex,float * OutValues)
```

AST · строки 540–559

```
542 Объявляет — const int32 Pos0 = 2 * (0 * InNumButterflies + 4 * InWriteIndex);
543 Объявляет — const int32 Pos1 = Pos0 + 4;
544 Объявляет — const int32 Pos2 = 2 * (2 * InNumButterflies + 4 * InWriteIndex);
545 Объявляет — const int32 Pos3 = Pos2 + 4;
546 Объявляет — const int32 Pos4 = 2 * (1 * InNumButterflies + 4 * InWriteIndex);
547 Объявляет — const int32 Pos5 = Pos4 + 4;
548 Объявляет — const int32 Pos6 = 2 * (3 * InNumButterflies + 4 * InWriteIndex);
549 Объявляет — const int32 Pos7 = Pos6 + 4;
551 Вызывает VectorStore(InResult.D0, &OutValues[Pos0])
552 Вызывает VectorStore(InResult.D1, &OutValues[Pos1])
553 Вызывает VectorStore(InResult.D2, &OutValues[Pos2])
554 Вызывает VectorStore(InResult.D3, &OutValues[Pos3])
555 Вызывает VectorStore(InResult.D4, &OutValues[Pos4])
556 Вызывает VectorStore(InResult.D5, &OutValues[Pos5])
557 Вызывает VectorStore(InResult.D6, &OutValues[Pos6])
558 Вызывает VectorStore(InResult.D7, &OutValues[Pos7])
```

<a id="sym-1551946"></a>

## Audio::FVectorComplexFFT::Radix4ButterflyFinalIteration

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 563 · function

```
void Audio::FVectorComplexFFT::Radix4ButterflyFinalIteration(const FFinalInputs & Inputs,const FFinalWeights & InWeights,FFinalOutputs & Outputs)
```

AST · строки 563–625

```
566 Объявляет — const VectorRegister4Float W2I = VectorLoad(InWeights.W2I);
567 Объявляет — const VectorRegister4Float W2R = VectorLoad(InWeights.W2R);
568 Объявляет — const VectorRegister4Float W3I = VectorLoad(InWeights.W3I);
569 Объявляет — const VectorRegister4Float W3R = VectorLoad(InWeights.W3R);
570 Объявляет — const VectorRegister4Float W4I = VectorLoad(InWeights.W4I);
571 Объявляет — const VectorRegister4Float W4R = VectorLoad(InWeights.W4R);
572 Объявляет — const VectorRegister4Float W5I = VectorLoad(InWeights.W5I);
573 Объявляет — const VectorRegister4Float W5R = VectorLoad(InWeights.W5R);
574 Объявляет — const VectorRegister4Float W6I = VectorLoad(InWeights.W6I);
575 Объявляет — const VectorRegister4Float W6R = VectorLoad(InWeights.W6R);
576 Объявляет — const VectorRegister4Float W7I = VectorLoad(InWeights.W7I);
577 Объявляет — const VectorRegister4Float W7R = VectorLoad(InWeights.W7R);
579 Объявляет — const VectorRegister4Float W2RNeg = VectorLoad(InWeights.W2RNeg);
580 Объявляет — const VectorRegister4Float W3RNeg = VectorLoad(InWeights.W3RNeg);
581 Объявляет — const VectorRegister4Float W4RNeg = VectorLoad(InWeights.W4RNeg);
582 Объявляет — const VectorRegister4Float W5RNeg = VectorLoad(InWeights.W5RNeg);
583 Объявляет — const VectorRegister4Float W6RNeg = VectorLoad(InWeights.W6RNeg);
584 Объявляет — const VectorRegister4Float W7RNeg = VectorLoad(InWeights.W7RNeg);
586 Объявляет — const VectorRegister4Float W2RD4 = VectorLoad(InWeights.W2RD4);
587 Объявляет — const VectorRegister4Float W2RD6 = VectorLoad(InWeights.W2RD6);
588 Объявляет — const VectorRegister4Float W3RD5 = VectorLoad(InWeights.W3RD5);
589 Объявляет — const VectorRegister4Float W3RD7 = VectorLoad(InWeights.W3RD7);
591 Объявляет — VectorRegister4Float A2Swizzle = VectorSwizzle(Inputs.A2, 1, 0, 3, 2);
592 Объявляет — VectorRegister4Float A3Swizzle = VectorSwizzle(Inputs.A3, 1, 0, 3, 2);
593 Объявляет — VectorRegister4Float A4Swizzle = VectorSwizzle(Inputs.A4, 1, 0, 3, 2);
594 Объявляет — VectorRegister4Float A5Swizzle = VectorSwizzle(Inputs.A5, 1, 0, 3, 2);
595 Объявляет — VectorRegister4Float A6Swizzle = VectorSwizzle(Inputs.A6, 1, 0, 3, 2);
596 Объявляет — VectorRegister4Float A7Swizzle = VectorSwizzle(Inputs.A7, 1, 0, 3, 2);
598 Объявляет — VectorRegister4Float B2 = VectorMultiplyAdd(A2Swizzle, W2I, Inputs.A2);
599 Объявляет — VectorRegister4Float B3 = VectorMultiplyAdd(A3Swizzle, W3I, Inputs.A3);
600 Объявляет — VectorRegister4Float B4 = VectorMultiplyAdd(A4Swizzle, W4I, Inputs.A4);
601 Объявляет — VectorRegister4Float B5 = VectorMultiplyAdd(A5Swizzle, W5I, Inputs.A5);
602 Объявляет — VectorRegister4Float B6 = VectorMultiplyAdd(A6Swizzle, W6I, Inputs.A6);
603 Объявляет — VectorRegister4Float B7 = VectorMultiplyAdd(A7Swizzle, W7I, Inputs.A7);
605 Объявляет — VectorRegister4Float C0 = VectorMultiplyAdd(B4, W4R, Inputs.A0);
606 Объявляет — VectorRegister4Float C1 = VectorMultiplyAdd(B5, W5R, Inputs.A1);
607 Объявляет — VectorRegister4Float C2 = VectorMultiplyAdd(B6, W6R, B2);
608 Объявляет — VectorRegister4Float C3 = VectorMultiplyAdd(B7, W7R, B3);
609 Объявляет — VectorRegister4Float C4 = VectorMultiplyAdd(B4, W4RNeg, Inputs.A0);
610 Объявляет — VectorRegister4Float C5 = VectorMultiplyAdd(B5, W5RNeg, Inputs.A1);
611 Объявляет — VectorRegister4Float C6 = VectorMultiplyAdd(B6, W6RNeg, B2);
612 Объявляет — VectorRegister4Float C7 = VectorMultiplyAdd(B7, W7RNeg, B3);
614 Объявляет — VectorRegister4Float C6Swizzle = VectorSwizzle(C6, 1, 0, 3, 2);
615 Объявляет — VectorRegister4Float C7Swizzle = VectorSwizzle(C7, 1, 0, 3, 2);
617 Записывает в Outputs.D0 значение VectorMultiplyAdd(C2, W2R, C0)
618 Записывает в Outputs.D1 значение VectorMultiplyAdd(C3, W3R, C1)
619 Записывает в Outputs.D2 значение VectorMultiplyAdd(C2, W2RNeg, C0)
620 Записывает в Outputs.D3 значение VectorMultiplyAdd(C3, W3RNeg, C1)
621 Записывает в Outputs.D4 значение VectorMultiplyAdd(C6Swizzle, W2RD4, C4)
622 Записывает в Outputs.D5 значение VectorMultiplyAdd(C7Swizzle, W3RD5, C5)
623 Записывает в Outputs.D6 значение VectorMultiplyAdd(C6Swizzle, W2RD6, C4)
624 Записывает в Outputs.D7 значение VectorMultiplyAdd(C7Swizzle, W3RD7, C5)
```

<a id="sym-1551947"></a>

## Audio::FVectorComplexFFT::Radix4ButterflyFinal

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 632 · function

```
void Audio::FVectorComplexFFT::Radix4ButterflyFinal(float * InOutValues,int InStageIndex)
```

AST · строки 632–653

```
634 Объявляет — int32 NumButterflies = 1 << InStageIndex;
635 Объявляет — int32 NumIterations = NumButterflies >> 2;
637 Объявляет — FFinalInputs Inputs;
638 Объявляет — FFinalOutputs Outputs;
640 Объявляет — int32 Iteration = 0;
642 Вызывает ReadFinalButterflyInputs(InOutValues, NumButterflies, FinalIndices[Iteration].ReadIndex, Inputs)
643 Вызывает Radix4ButterflyFinalIteration(Inputs, FinalWeights[Iteration], Outputs)
645 Цикл — for (Iteration = 1; Iteration < NumIterations; ++Iteration)
647   Вызывает ReadFinalButterflyInputs(InOutValues, NumButterflies, FinalIndices[Iteration].ReadIndex, Inputs)
648   Вызывает WriteFinalButterflyOutputs(Outputs, NumButterflies, FinalIndices[Iteration - 1].WriteIndex, InOutValues)
649   Вызывает Radix4ButterflyFinalIteration(Inputs, FinalWeights[Iteration], Outputs)
652 Вызывает WriteFinalButterflyOutputs(Outputs, NumButterflies, FinalIndices[Iteration - 1].WriteIndex, InOutValues)
```

<a id="sym-1551948"></a>

## Audio::FVectorComplexFFT::IntLog2

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 655 · function

```
int32 Audio::FVectorComplexFFT::IntLog2(int32 InValue)
```

AST · строки 655–660

```
657 Вызывает check(InValue > 0)
658 Вызывает check(FMath::CountBits(InValue) == 1)
659 Возвращает FMath::CountTrailingZeros(InValue)
```

<a id="sym-1551949"></a>

## Audio::FVectorComplexFFT::GenerateFinalIndices

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 662 · function

```
void Audio::FVectorComplexFFT::GenerateFinalIndices()
```

AST · строки 662–706

```
665 Объявляет — const int32 FinalPassSize = 16;
666 Объявляет — const int32 NumFinalIndices = FFTSize / FinalPassSize;
670 Вызывает check(FFTSize >= FinalPassSize)
672 Вызывает FinalIndices.Reset()
673 Вызывает FinalIndices.AddUninitialized(NumFinalIndices)
677 Объявляет — const int32 Shift = 32 - (IntLog2(FFTSize) - 4);
679 Объявляет — int32 Index = 0;
681 Цикл — for (int32 ReadIndex = 0; (ReadIndex < NumFinalIndices) && (Index < NumFinalIndices); ++ReadIndex)
684   Объявляет — const int32 WriteIndex = ReverseBits(ReadIndex) >> Shift;
688   Если (ReadIndex == WriteIndex)
691     Записывает в FinalIndices[Index] значение { ReadIndex, WriteIndex }
692     Операция — Index++
694   Иначе
694     Если (ReadIndex < WriteIndex)
699       Записывает в FinalIndices[Index] значение { ReadIndex, WriteIndex }
700       Операция — Index++
702       Записывает в FinalIndices[Index] значение { WriteIndex, ReadIndex }
703       Операция — Index++
```

<a id="sym-1551950"></a>

## Audio::FVectorComplexFFT::GenerateFinalWeights

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 708 · function

```
void Audio::FVectorComplexFFT::GenerateFinalWeights()
```

AST · строки 708–843

```
711 Объявляет — const int32 FinalPassSize = 16;
712 Объявляет — const int32 NumFinalWeights = FFTSize / FinalPassSize;
716 Вызывает check(FFTSize >= FinalPassSize)
718 Вызывает FinalWeights.Reset()
719 Вызывает FinalWeights.AddUninitialized(NumFinalWeights)
721 Объявляет — const double Scale = 1. / static_cast<double>(FFTSize);
723 Цикл — for (int32 Pass = 0; Pass < NumFinalWeights; ++Pass)
725   Объявляет — const int ReadIndex = FinalIndices[Pass].ReadIndex;
726   Объявляет — const double RotatedBitFraction = RotateBitsAroundPoint(4 * ReadIndex);
728   Объявляет — const double Phase = 2. * PI * (RotatedBitFraction + 0 * Scale);
729   Объявляет — const double Phase1 = 2. * PI * (RotatedBitFraction + 1 * Scale);
730   Объявляет — const double Phase2 = 2. * PI * (RotatedBitFraction + 2 * Scale);
731   Объявляет — const double Phase3 = 2. * PI * (RotatedBitFraction + 3 * Scale);
733   Записывает в FinalWeights[Pass].W2I[0] значение -FMath::Tan(Phase)
734   Записывает в FinalWeights[Pass].W2I[1] значение FMath::Tan(Phase)
735   Записывает в FinalWeights[Pass].W2I[2] значение -FMath::Tan(Phase1)
736   Записывает в FinalWeights[Pass].W2I[3] значение FMath::Tan(Phase1)
738   Записывает в FinalWeights[Pass].W3I[0] значение -FMath::Tan(Phase2)
739   Записывает в FinalWeights[Pass].W3I[1] значение FMath::Tan(Phase2)
740   Записывает в FinalWeights[Pass].W3I[2] значение -FMath::Tan(Phase3)
741   Записывает в FinalWeights[Pass].W3I[3] значение FMath::Tan(Phase3)
743   Записывает в FinalWeights[Pass].W2R[0] значение FMath::Cos(Phase)
744   Записывает в FinalWeights[Pass].W2R[1] значение FMath::Cos(Phase)
745   Записывает в FinalWeights[Pass].W2R[2] значение FMath::Cos(Phase1)
746   Записывает в FinalWeights[Pass].W2R[3] значение FMath::Cos(Phase1)
748   Записывает в FinalWeights[Pass].W2RD4[0] значение -FMath::Cos(Phase)
749   Записывает в FinalWeights[Pass].W2RD4[1] значение FMath::Cos(Phase)
750   Записывает в FinalWeights[Pass].W2RD4[2] значение -FMath::Cos(Phase1)
751   Записывает в FinalWeights[Pass].W2RD4[3] значение FMath::Cos(Phase1)
753   Записывает в FinalWeights[Pass].W2RD6[0] значение FMath::Cos(Phase)
754   Записывает в FinalWeights[Pass].W2RD6[1] значение -FMath::Cos(Phase)
755   Записывает в FinalWeights[Pass].W2RD6[2] значение FMath::Cos(Phase1)
756   Записывает в FinalWeights[Pass].W2RD6[3] значение -FMath::Cos(Phase1)
758   Записывает в FinalWeights[Pass].W2RNeg[0] значение -FMath::Cos(Phase)
759   Записывает в FinalWeights[Pass].W2RNeg[1] значение -FMath::Cos(Phase)
760   Записывает в FinalWeights[Pass].W2RNeg[2] значение -FMath::Cos(Phase1)
761   Записывает в FinalWeights[Pass].W2RNeg[3] значение -FMath::Cos(Phase1)
763   Записывает в FinalWeights[Pass].W3R[0] значение FMath::Cos(Phase2)
764   Записывает в FinalWeights[Pass].W3R[1] значение FMath::Cos(Phase2)
765   Записывает в FinalWeights[Pass].W3R[2] значение FMath::Cos(Phase3)
766   Записывает в FinalWeights[Pass].W3R[3] значение FMath::Cos(Phase3)
768   Записывает в FinalWeights[Pass].W3RD5[0] значение -FMath::Cos(Phase2)
769   Записывает в FinalWeights[Pass].W3RD5[1] значение FMath::Cos(Phase2)
770   Записывает в FinalWeights[Pass].W3RD5[2] значение -FMath::Cos(Phase3)
771   Записывает в FinalWeights[Pass].W3RD5[3] значение FMath::Cos(Phase3)
773   Записывает в FinalWeights[Pass].W3RD7[0] значение FMath::Cos(Phase2)
774   Записывает в FinalWeights[Pass].W3RD7[1] значение -FMath::Cos(Phase2)
775   Записывает в FinalWeights[Pass].W3RD7[2] значение FMath::Cos(Phase3)
776   Записывает в FinalWeights[Pass].W3RD7[3] значение -FMath::Cos(Phase3)
778   Записывает в FinalWeights[Pass].W3RNeg[0] значение -FMath::Cos(Phase2)
779   Записывает в FinalWeights[Pass].W3RNeg[1] значение -FMath::Cos(Phase2)
780   Записывает в FinalWeights[Pass].W3RNeg[2] значение -FMath::Cos(Phase3)
781   Записывает в FinalWeights[Pass].W3RNeg[3] значение -FMath::Cos(Phase3)
783   Записывает в FinalWeights[Pass].W4I[0] значение -FMath::Tan(Phase + Phase)
784   Записывает в FinalWeights[Pass].W4I[1] значение FMath::Tan(Phase + Phase)
785   Записывает в FinalWeights[Pass].W4I[2] значение -FMath::Tan(Phase1 + Phase1)
786   Записывает в FinalWeights[Pass].W4I[3] значение FMath::Tan(Phase1 + Phase1)
788   Записывает в FinalWeights[Pass].W5I[0] значение -FMath::Tan(Phase2 + Phase2)
789   Записывает в FinalWeights[Pass].W5I[1] значение FMath::Tan(Phase2 + Phase2)
790   Записывает в FinalWeights[Pass].W5I[2] значение -FMath::Tan(Phase3 + Phase3)
791   Записывает в FinalWeights[Pass].W5I[3] значение FMath::Tan(Phase3 + Phase3)
793   Записывает в FinalWeights[Pass].W4R[0] значение FMath::Cos(Phase + Phase)
794   Записывает в FinalWeights[Pass].W4R[1] значение FMath::Cos(Phase + Phase)
795   Записывает в FinalWeights[Pass].W4R[2] значение FMath::Cos(Phase1 + Phase1)
796   Записывает в FinalWeights[Pass].W4R[3] значение FMath::Cos(Phase1 + Phase1)
798   Записывает в FinalWeights[Pass].W4RNeg[0] значение -FMath::Cos(Phase + Phase)
799   Записывает в FinalWeights[Pass].W4RNeg[1] значение -FMath::Cos(Phase + Phase)
800   Записывает в FinalWeights[Pass].W4RNeg[2] значение -FMath::Cos(Phase1 + Phase1)
801   Записывает в FinalWeights[Pass].W4RNeg[3] значение -FMath::Cos(Phase1 + Phase1)
803   Записывает в FinalWeights[Pass].W5R[0] значение FMath::Cos(Phase2 + Phase2)
804   Записывает в FinalWeights[Pass].W5R[1] значение FMath::Cos(Phase2 + Phase2)
805   Записывает в FinalWeights[Pass].W5R[2] значение FMath::Cos(Phase3 + Phase3)
806   Записывает в FinalWeights[Pass].W5R[3] значение FMath::Cos(Phase3 + Phase3)
808   Записывает в FinalWeights[Pass].W5RNeg[0] значение -FMath::Cos(Phase2 + Phase2)
809   Записывает в FinalWeights[Pass].W5RNeg[1] значение -FMath::Cos(Phase2 + Phase2)
810   Записывает в FinalWeights[Pass].W5RNeg[2] значение -FMath::Cos(Phase3 + Phase3)
811   Записывает в FinalWeights[Pass].W5RNeg[3] значение -FMath::Cos(Phase3 + Phase3)
813   Записывает в FinalWeights[Pass].W6I[0] значение -FMath::Tan(3. * Phase)
814   Записывает в FinalWeights[Pass].W6I[1] значение FMath::Tan(3. * Phase)
815   Записывает в FinalWeights[Pass].W6I[2] значение -FMath::Tan(3. * Phase1)
816   Записывает в FinalWeights[Pass].W6I[3] значение FMath::Tan(3. * Phase1)
818   Записывает в FinalWeights[Pass].W7I[0] значение -FMath::Tan(3. * Phase2)
819   Записывает в FinalWeights[Pass].W7I[1] значение FMath::Tan(3. * Phase2)
820   Записывает в FinalWeights[Pass].W7I[2] значение -FMath::Tan(3. * Phase3)
821   Записывает в FinalWeights[Pass].W7I[3] значение FMath::Tan(3. * Phase3)
823   Записывает в FinalWeights[Pass].W6R[0] значение 2 * FMath::Cos(Phase + Phase) - 1
824   Записывает в FinalWeights[Pass].W6R[1] значение 2 * FMath::Cos(Phase + Phase) - 1
825   Записывает в FinalWeights[Pass].W6R[2] значение 2 * FMath::Cos(Phase1 + Phase1) - 1
826   Записывает в FinalWeights[Pass].W6R[3] значение 2 * FMath::Cos(Phase1 + Phase1) - 1
828   Записывает в FinalWeights[Pass].W6RNeg[0] значение -(2 * FMath::Cos(Phase + Phase) - 1)
829   Записывает в FinalWeights[Pass].W6RNeg[1] значение -(2 * FMath::Cos(Phase + Phase) - 1)
830   Записывает в FinalWeights[Pass].W6RNeg[2] значение -(2 * FMath::Cos(Phase1 + Phase1) - 1)
831   Записывает в FinalWeights[Pass].W6RNeg[3] значение -(2 * FMath::Cos(Phase1 + Phase1) - 1)
833   Записывает в FinalWeights[Pass].W7R[0] значение 2 * FMath::Cos(Phase2 + Phase2) - 1
834   Записывает в FinalWeights[Pass].W7R[1] значение 2 * FMath::Cos(Phase2 + Phase2) - 1
835   Записывает в FinalWeights[Pass].W7R[2] значение 2 * FMath::Cos(Phase3 + Phase3) - 1
836   Записывает в FinalWeights[Pass].W7R[3] значение 2 * FMath::Cos(Phase3 + Phase3) - 1
838   Записывает в FinalWeights[Pass].W7RNeg[0] значение -(2 * FMath::Cos(Phase2 + Phase2) - 1)
839   Записывает в FinalWeights[Pass].W7RNeg[1] значение -(2 * FMath::Cos(Phase2 + Phase2) - 1)
840   Записывает в FinalWeights[Pass].W7RNeg[2] значение -(2 * FMath::Cos(Phase3 + Phase3) - 1)
841   Записывает в FinalWeights[Pass].W7RNeg[3] значение -(2 * FMath::Cos(Phase3 + Phase3) - 1)
```

<a id="sym-1551951"></a>

## Audio::FVectorComplexFFT::GenerateRadix4Weights

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 845 · function

```
void Audio::FVectorComplexFFT::GenerateRadix4Weights()
```

AST · строки 845–923

```
847 Объявляет — const int32 Radix4PassSize = 16;
848 Вызывает check(FFTSize >= Radix4PassSize)
851 Объявляет — int32 MaxNumButterfliesInStage = FFTSize / Radix4PassSize;
853 Вызывает Radix4Weights.Reset()
854 Вызывает Radix4Weights.AddUninitialized(MaxNumButterfliesInStage)
856 Цикл — for (int32 ButterflyIndex = 0; ButterflyIndex < MaxNumButterfliesInStage; ++ButterflyIndex)
858   Объявляет — const double Phase = 2. * PI * RotateBitsAroundPoint(4 * ButterflyIndex);
860   Объявляет — const float W1R = static_cast<float>(FMath::Cos(Phase));
861   Объявляет — const float W1I = static_cast<float>(FMath::Tan(Phase));
862   Объявляет — const float W2R = static_cast<float>(FMath::Cos(Phase + Phase));
863   Объявляет — const float W2I = static_cast<float>(FMath::Tan(Phase + Phase));
864   Объявляет — const float W3R = static_cast<float>(2. * W2R - 1.);
865   Объявляет — const float W3I = static_cast<float>(FMath::Tan(3. * Phase));
868   Записывает в Radix4Weights[ButterflyIndex].W1R[0] значение W1R
869   Записывает в Radix4Weights[ButterflyIndex].W1I[0] значение -W1I
870   Записывает в Radix4Weights[ButterflyIndex].W2R[0] значение W2R
871   Записывает в Radix4Weights[ButterflyIndex].W2I[0] значение -W2I
872   Записывает в Radix4Weights[ButterflyIndex].W3R[0] значение W3R
873   Записывает в Radix4Weights[ButterflyIndex].W3I[0] значение -W3I
875   Записывает в Radix4Weights[ButterflyIndex].W1RNeg[0] значение -W1R
876   Записывает в Radix4Weights[ButterflyIndex].W1RD2[0] значение -W1R
877   Записывает в Radix4Weights[ButterflyIndex].W1RD3[0] значение W1R
878   Записывает в Radix4Weights[ButterflyIndex].W2RNeg[0] значение -W2R
879   Записывает в Radix4Weights[ButterflyIndex].W3RNeg[0] значение -W3R
882   Записывает в Radix4Weights[ButterflyIndex].W1R[1] значение W1R
883   Записывает в Radix4Weights[ButterflyIndex].W1I[1] значение W1I
884   Записывает в Radix4Weights[ButterflyIndex].W2R[1] значение W2R
885   Записывает в Radix4Weights[ButterflyIndex].W2I[1] значение W2I
886   Записывает в Radix4Weights[ButterflyIndex].W3R[1] значение W3R
887   Записывает в Radix4Weights[ButterflyIndex].W3I[1] значение W3I
889   Записывает в Radix4Weights[ButterflyIndex].W1RNeg[1] значение -W1R
890   Записывает в Radix4Weights[ButterflyIndex].W1RD2[1] значение W1R
891   Записывает в Radix4Weights[ButterflyIndex].W1RD3[1] значение -W1R
892   Записывает в Radix4Weights[ButterflyIndex].W2RNeg[1] значение -W2R
893   Записывает в Radix4Weights[ButterflyIndex].W3RNeg[1] значение -W3R
896   Записывает в Radix4Weights[ButterflyIndex].W1R[2] значение W1R
897   Записывает в Radix4Weights[ButterflyIndex].W1I[2] значение -W1I
898   Записывает в Radix4Weights[ButterflyIndex].W2R[2] значение W2R
899   Записывает в Radix4Weights[ButterflyIndex].W2I[2] значение -W2I
900   Записывает в Radix4Weights[ButterflyIndex].W3R[2] значение W3R
901   Записывает в Radix4Weights[ButterflyIndex].W3I[2] значение -W3I
903   Записывает в Radix4Weights[ButterflyIndex].W1RNeg[2] значение -W1R
904   Записывает в Radix4Weights[ButterflyIndex].W1RD2[2] значение -W1R
905   Записывает в Radix4Weights[ButterflyIndex].W1RD3[2] значение W1R
906   Записывает в Radix4Weights[ButterflyIndex].W2RNeg[2] значение -W2R
907   Записывает в Radix4Weights[ButterflyIndex].W3RNeg[2] значение -W3R
910   Записывает в Radix4Weights[ButterflyIndex].W1R[3] значение W1R
911   Записывает в Radix4Weights[ButterflyIndex].W1I[3] значение W1I
912   Записывает в Radix4Weights[ButterflyIndex].W2R[3] значение W2R
913   Записывает в Radix4Weights[ButterflyIndex].W2I[3] значение W2I
914   Записывает в Radix4Weights[ButterflyIndex].W3R[3] значение W3R
915   Записывает в Radix4Weights[ButterflyIndex].W3I[3] значение W3I
917   Записывает в Radix4Weights[ButterflyIndex].W1RNeg[3] значение -W1R
918   Записывает в Radix4Weights[ButterflyIndex].W1RD2[3] значение W1R
919   Записывает в Radix4Weights[ButterflyIndex].W1RD3[3] значение -W1R
920   Записывает в Radix4Weights[ButterflyIndex].W2RNeg[3] значение -W2R
921   Записывает в Radix4Weights[ButterflyIndex].W3RNeg[3] значение -W3R
```

<a id="sym-1551952"></a>

## Audio::FVectorComplexFFT::RotateBitsAroundPoint

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 928 · function

```
double Audio::FVectorComplexFFT::RotateBitsAroundPoint(uint32 InValue)
```

AST · строки 928–934

```
930 Объявляет — uint32 ReversedValue = ReverseBits(InValue);
931 Объявляет — double OutValue = ReversedValue / 4294967296.;
932 Записывает в OutValue значение 1. / 4294967296. * ReversedValue
933 Возвращает OutValue
```

<a id="sym-1551953"></a>

## Audio::FVectorComplexFFT::ReverseBits

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 936 · function

```
uint32 Audio::FVectorComplexFFT::ReverseBits(uint32 InValue)
```

AST · строки 936–964

```
938 Объявляет — static const uint8 ByteReversal[256] = { 0, 128, 64, 192, 32, 160, 96, 224, 16, 144, 80, 208, 48, 176, 112, 240, 8, 136, 72, 200, 40, 168, 104, 232, 24, 152, 88, 216, 56, 184, 120, 248, 4, 132, 68, 196, 36, 164, 100, 228, 20, 148, 84, 212, 52, 180, 116, 244, 12, 140, 76, 204, 44, 172, 108, 236, 28, 156, 92, 220, 60, 188, 124, 252, 2, 130, 66, 194, 34, 162, 98, 226, 18, 146, 82, 210, 50, 178, 114, 242, 10, 138, 74, 202, 42, 170, 106, 234, 26, 154, 90, 218, 58, 186, 122, 250, 6, 134, 70, 198, 38, 166, 102, 230, 22, 150, 86, 214, 54, 182, 118, 246, 14, 142, 78, 206, 46, 174, 110, 238, 30, 158, 94, 222, 62, 190, 126, 254, 1, 129, 65, 193, 33, 161, 97, 225, 17, 145, 81, 209, 49, 177, 113, 241, 9, 137, 73, 201, 41, 169, 105, 233, 25, 153, 89, 217, 57, 185, 121, 249, 5, 133, 69, 197, 37, 165, 101, 229, 21, 149, 85, 213, 53, 181, 117, 245, 13, 141, 77, 205, 45, 173, 109, 237, 29, 157, 93, 221, 61, 189, 125, 253, 3, 131, 67, 195, 35, 163, 99, 227, 19, 147, 83, 211, 51, 179, 115, 243, 11, 139, 75, 203, 43, 171, 107, 235, 27, 155, 91, 219, 59, 187, 123, 251, 7, 135, 71, 199, 39, 167, 103, 231, 23, 151, 87, 215, 55, 183, 119, 247, 15, 143, 79, 207, 47, 175, 111, 239, 31, 159, 95, 223, 63, 191, 127, 255 };
957 Объявляет — uint8 Byte0 = ByteReversal[InValue >> 0*8 & 0xff];
958 Объявляет — uint8 Byte1 = ByteReversal[InValue >> 1*8 & 0xff];
959 Объявляет — uint8 Byte2 = ByteReversal[InValue >> 2*8 & 0xff];
960 Объявляет — uint8 Byte3 = ByteReversal[InValue >> 3*8 & 0xff];
962 Объявляет — uint32 OutValue = Byte0 << 3*8 | Byte1 << 2*8 | Byte2 << 1*8 | Byte3 << 0*8;
963 Возвращает OutValue
```

<a id="sym-1551954"></a>

## Audio::FVectorRealToComplexFFT::InitRealSequenceConversionBuffers

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 983 · function

```
void Audio::FVectorRealToComplexFFT::InitRealSequenceConversionBuffers()
```

AST · строки 983–1038

```
988 Вызывает ForwardConvBuffers.AlphaReal.AddUninitialized(FFTSize)
989 Вызывает ForwardConvBuffers.AlphaImag.AddUninitialized(FFTSize)
990 Вызывает ForwardConvBuffers.BetaReal.AddUninitialized(FFTSize)
991 Вызывает ForwardConvBuffers.BetaImag.AddUninitialized(FFTSize)
993 Вызывает InverseConvBuffers.AlphaReal.AddUninitialized(FFTSize)
994 Вызывает InverseConvBuffers.AlphaImag.AddUninitialized(FFTSize)
995 Вызывает InverseConvBuffers.BetaReal.AddUninitialized(FFTSize)
996 Вызывает InverseConvBuffers.BetaImag.AddUninitialized(FFTSize)
998 Объявляет — float* AlphaRealForwardBufferData = ForwardConvBuffers.AlphaReal.GetData();
999 Объявляет — float* AlphaImagForwardBufferData = ForwardConvBuffers.AlphaImag.GetData();
1000 Объявляет — float* BetaRealForwardBufferData = ForwardConvBuffers.BetaReal.GetData();
1001 Объявляет — float* BetaImagForwardBufferData = ForwardConvBuffers.BetaImag.GetData();
1003 Объявляет — float* AlphaRealInverseBufferData = InverseConvBuffers.AlphaReal.GetData();
1004 Объявляет — float* AlphaImagInverseBufferData = InverseConvBuffers.AlphaImag.GetData();
1005 Объявляет — float* BetaRealInverseBufferData = InverseConvBuffers.BetaReal.GetData();
1006 Объявляет — float* BetaImagInverseBufferData = InverseConvBuffers.BetaImag.GetData();
1008 Объявляет — float PhaseIncrement = PI / static_cast<float>(FFTSize);
1010 Цикл — for (int32 i = 0; i < FFTSize; i += 2)
1012   Объявляет — const float Phase = PhaseIncrement * i;
1013   Объявляет — const float BetaReal = 0.5 * (1. - FMath::Sin(Phase));
1014   Объявляет — const float BetaImag = -0.5 * FMath::Cos(Phase);
1015   Объявляет — const float AlphaReal = 0.5 * (1. + FMath::Sin(Phase));
1016   Объявляет — const float AlphaImag = 0.5 * FMath::Cos(Phase);
1018   Записывает в AlphaRealForwardBufferData[i] значение AlphaReal
1019   Записывает в AlphaRealForwardBufferData[i + 1] значение -AlphaReal
1020   Записывает в AlphaImagForwardBufferData[i] значение AlphaImag
1021   Записывает в AlphaImagForwardBufferData[i + 1] значение AlphaImag
1023   Записывает в BetaRealForwardBufferData[i] значение BetaReal
1024   Записывает в BetaRealForwardBufferData[i + 1] значение BetaReal
1025   Записывает в BetaImagForwardBufferData[i] значение -BetaImag
1026   Записывает в BetaImagForwardBufferData[i + 1] значение BetaImag
1028   Записывает в AlphaRealInverseBufferData[i] значение AlphaReal
1029   Записывает в AlphaRealInverseBufferData[i + 1] значение -AlphaReal
1030   Записывает в AlphaImagInverseBufferData[i] значение AlphaImag
1031   Записывает в AlphaImagInverseBufferData[i + 1] значение AlphaImag
1033   Записывает в BetaRealInverseBufferData[i] значение BetaReal
1034   Записывает в BetaRealInverseBufferData[i + 1] значение BetaReal
1035   Записывает в BetaImagInverseBufferData[i] значение -BetaImag
1036   Записывает в BetaImagInverseBufferData[i + 1] значение BetaImag
```

<a id="sym-1551955"></a>

## Audio::FVectorRealToComplexFFT::ConvertSequence

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1041 · function

```
void Audio::FVectorRealToComplexFFT::ConvertSequence(const FConversionBuffers & InBuffers,const float * RESTRICT InValues,int32 InStartIndex,float * RESTRICT OutValues)
```

AST · строки 1041–1090

```
1043 Объявляет — const float* AlphaRealData = InBuffers.AlphaReal.GetData();
1044 Объявляет — const float* AlphaImagData = InBuffers.AlphaImag.GetData();
1045 Объявляет — const float* BetaRealData = InBuffers.BetaReal.GetData();
1046 Объявляет — const float* BetaImagData = InBuffers.BetaImag.GetData();
1048 Если (FFTSize > InStartIndex)
1050   Объявляет — VectorRegister4Float VInRev1 = VectorLoad(&InValues[FFTSize - InStartIndex]);
1052   Цикл — for (int32 i = InStartIndex; i < FFTSize; i += 4)
1054     Объявляет — VectorRegister4Float VIn = VectorLoad(&InValues[i]);
1055     Объявляет — VectorRegister4Float VInRISwap = VectorSwizzle(VIn, 1, 0, 3, 2);
1057     Объявляет — VectorRegister4Float VInRev2 = VectorLoad(&InValues[FFTSize - i - 4]);
1058     Объявляет — VectorRegister4Float VInRev = VectorShuffle(VInRev1, VInRev2, 0, 1, 2, 3);
1059     Записывает в VInRev1 значение VInRev2
1061     Объявляет — VectorRegister4Float VInRevRISwap = VectorSwizzle(VInRev, 1, 0, 3, 2);
1063     Объявляет — VectorRegister4Float VAlphaReal = VectorLoad(&AlphaRealData[i]);
1064     Объявляет — VectorRegister4Float VAlphaImag = VectorLoad(&AlphaImagData[i]);
1065     Объявляет — VectorRegister4Float VBetaReal = VectorLoad(&BetaRealData[i]);
1066     Объявляет — VectorRegister4Float VBetaImag = VectorLoad(&BetaImagData[i]);
1073     Объявляет — VectorRegister4Float Out2 = VectorMultiply(VInRISwap, VAlphaImag);
1075     Объявляет — VectorRegister4Float Out4 = VectorMultiply(VInRevRISwap, VBetaImag);
1078     Объявляет — VectorRegister4Float Out12 = VectorMultiplyAdd(VIn, VAlphaReal, Out2);
1080     Объявляет — VectorRegister4Float Out34 = VectorMultiplyAdd(VInRev, VBetaReal, Out4);
1086     Объявляет — VectorRegister4Float Out = VectorAdd(Out12, Out34);
1087     Вызывает VectorStore(Out, &OutValues[i])
```

<a id="sym-1551956"></a>

## Audio::FVectorRealToComplexFFT::FVectorRealToComplexFFT

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1092 · function

```
Audio::FVectorRealToComplexFFT::FVectorRealToComplexFFT(int32 InLog2FFTSize)
```

AST · строки 1092–1100

```
1093 Инициализирует — : FFTSize(1 << InLog2FFTSize) , Log2FFTSize(InLog2FFTSize) , ComplexFFT(new FVectorComplexFFT(InLog2FFTSize - 1))
1097 Вызывает WorkBuffer.AddUninitialized(FFTSize)
1099 Вызывает InitRealSequenceConversionBuffers()
```

<a id="sym-1551957"></a>

## Audio::FVectorRealToComplexFFT::~FVectorRealToComplexFFT

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1102 · function

```
Audio::FVectorRealToComplexFFT::~FVectorRealToComplexFFT()
```

AST · строки 1102–1104

```
1103 Пустое тело функции.
```

<a id="sym-1551958"></a>

## Audio::FVectorRealToComplexFFT::Size

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1106 · function

```
int32 Audio::FVectorRealToComplexFFT::Size() const
```

AST · строки 1106–1109

```
1108 Возвращает FFTSize
```

<a id="sym-1551959"></a>

## Audio::FVectorRealToComplexFFT::ForwardScaling

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1112 · function

```
EFFTScaling Audio::FVectorRealToComplexFFT::ForwardScaling() const
```

AST · строки 1112–1115

```
1114 Возвращает EFFTScaling::MultipliedBySqrtFFTSize
```

<a id="sym-1551960"></a>

## Audio::FVectorRealToComplexFFT::InverseScaling

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1118 · function

```
EFFTScaling Audio::FVectorRealToComplexFFT::InverseScaling() const
```

AST · строки 1118–1121

```
1120 Возвращает EFFTScaling::DividedBySqrtFFTSize
```

<a id="sym-1551961"></a>

## Audio::FVectorRealToComplexFFT::ForwardRealToComplex

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1123 · function

```
void Audio::FVectorRealToComplexFFT::ForwardRealToComplex(const float * RESTRICT InReal,float * RESTRICT OutComplex)
```

AST · строки 1123–1162

```
1126 Объявляет — float* WorkData = WorkBuffer.GetData();
1128 Вызывает ComplexFFT->ForwardComplexToComplex(InReal, WorkData)
1130 Объявляет — const float* AlphaRealForwardData = ForwardConvBuffers.AlphaReal.GetData();
1131 Объявляет — const float* AlphaImagForwardData = ForwardConvBuffers.AlphaImag.GetData();
1132 Объявляет — const float* BetaRealForwardData = ForwardConvBuffers.BetaReal.GetData();
1133 Объявляет — const float* BetaImagForwardData = ForwardConvBuffers.BetaImag.GetData();
1136 Записывает в OutComplex[0] значение (WorkData[0] * AlphaRealForwardData[0]) + (WorkData[1] * AlphaImagForwardData[0]) + (WorkData[0] * BetaRealForwardData[0]) + (WorkData[1] * BetaImagForwardData[0])
1141 Записывает в OutComplex[1] значение (WorkData[1] * AlphaRealForwardData[1]) + (WorkData[0] * AlphaImagForwardData[1]) + (WorkData[0] * BetaImagForwardData[1]) + (WorkData[1] * BetaRealForwardData[1])
1146 Записывает в OutComplex[2] значение (WorkData[2] * AlphaRealForwardData[2]) + (WorkData[3] * AlphaImagForwardData[2]) + (WorkData[FFTSize - 2] * BetaRealForwardData[2]) + (WorkData[FFTSize - 1] * BetaImagForwardData[2])
1151 Записывает в OutComplex[3] значение (WorkData[3] * AlphaRealForwardData[3]) + (WorkData[2] * AlphaImagForwardData[3]) + (WorkData[FFTSize - 2] * BetaImagForwardData[3]) + (WorkData[FFTSize - 1] * BetaRealForwardData[3])
1157 Вызывает ConvertSequence(ForwardConvBuffers, WorkData, 4, OutComplex)
1160 Записывает в OutComplex[FFTSize] значение WorkData[0] - WorkData[1]
1161 Записывает в OutComplex[FFTSize + 1] значение 0.f
```

<a id="sym-1551962"></a>

## Audio::FVectorRealToComplexFFT::InverseComplexToReal

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1164 · function

```
void Audio::FVectorRealToComplexFFT::InverseComplexToReal(const float * RESTRICT InComplex,float * RESTRICT OutReal)
```

AST · строки 1164–1201

```
1168 Объявляет — float* WorkData = WorkBuffer.GetData();
1170 Объявляет — const float* AlphaRealInverseData = InverseConvBuffers.AlphaReal.GetData();
1171 Объявляет — const float* AlphaImagInverseData = InverseConvBuffers.AlphaImag.GetData();
1172 Объявляет — const float* BetaRealInverseData = InverseConvBuffers.BetaReal.GetData();
1173 Объявляет — const float* BetaImagInverseData = InverseConvBuffers.BetaImag.GetData();
1176 Записывает в WorkData[0] значение (InComplex[0] * AlphaRealInverseData[0]) + (InComplex[1] * AlphaImagInverseData[0]) + (InComplex[FFTSize] * BetaRealInverseData[0]) + (InComplex[FFTSize + 1] * BetaImagInverseData[0])
1181 Записывает в WorkData[1] значение (InComplex[1] * AlphaRealInverseData[1]) + (InComplex[0] * AlphaImagInverseData[1]) + (InComplex[FFTSize] * BetaImagInverseData[1]) + (InComplex[FFTSize + 1] * BetaRealInverseData[0])
1186 Записывает в WorkData[2] значение (InComplex[2] * AlphaRealInverseData[2]) + (InComplex[3] * AlphaImagInverseData[2]) + (InComplex[FFTSize - 2] * BetaRealInverseData[2]) + (InComplex[FFTSize - 1] * BetaImagInverseData[2])
1191 Записывает в WorkData[3] значение (InComplex[3] * AlphaRealInverseData[3]) + (InComplex[2] * AlphaImagInverseData[3]) + (InComplex[FFTSize - 2] * BetaImagInverseData[3]) + (InComplex[FFTSize - 1] * BetaRealInverseData[3])
1197 Вызывает ConvertSequence(ForwardConvBuffers, InComplex, 4, WorkData)
1200 Вызывает ComplexFFT->InverseComplexToComplex(WorkData, OutReal)
```

<a id="sym-1551963"></a>

## Audio::FVectorRealToComplexFFT::BatchForwardRealToComplex

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1203 · function

```
void Audio::FVectorRealToComplexFFT::BatchForwardRealToComplex(int32 InCount,const float * const RESTRICT InReal[],float * RESTRICT OutComplex[])
```

AST · строки 1203–1209

```
1205 Цикл — for (int32 i = 0; i < InCount; i++)
1207   Вызывает ForwardRealToComplex(InReal[i], OutComplex[i])
```

<a id="sym-1551964"></a>

## Audio::FVectorRealToComplexFFT::BatchInverseComplexToReal

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1211 · function

```
void Audio::FVectorRealToComplexFFT::BatchInverseComplexToReal(int32 InCount,const float * const RESTRICT InComplex[],float * RESTRICT OutReal[])
```

AST · строки 1211–1217

```
1213 Цикл — for (int32 i = 0; i < InCount; i++)
1215   Вызывает InverseComplexToReal(InComplex[i], OutReal[i])
```

<a id="sym-1551965"></a>

## Audio::FVectorFFTFactory::~FVectorFFTFactory

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1222 · function

```
Audio::FVectorFFTFactory::~FVectorFFTFactory()
```

AST · строки 1222–1224

```
1223 Пустое тело функции.
```

<a id="sym-1551966"></a>

## Audio::FVectorFFTFactory::GetFactoryName

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1227 · function

```
FName Audio::FVectorFFTFactory::GetFactoryName() const
```

AST · строки 1227–1231

```
1229 Объявляет — static const FName FactoryName = FName("FVectorFFTFactory");
1230 Возвращает FactoryName
```

<a id="sym-1551967"></a>

## Audio::FVectorFFTFactory::IsHardwareAccelerated

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1234 · function

```
bool Audio::FVectorFFTFactory::IsHardwareAccelerated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1234–1237

```
1236 Возвращает false
```

<a id="sym-1551968"></a>

## Audio::FVectorFFTFactory::Expects128BitAlignedArrays

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1240 · function

```
bool Audio::FVectorFFTFactory::Expects128BitAlignedArrays() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1240–1243

```
1242 Возвращает false
```

<a id="sym-1551969"></a>

## Audio::FVectorFFTFactory::AreFFTSettingsSupported

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1246 · function

```
bool Audio::FVectorFFTFactory::AreFFTSettingsSupported(const FFFTSettings & InSettings) const
```

AST · строки 1246–1254

```
1249 Объявляет — bool bIsMinSizeSupported = InSettings.Log2Size >= FVectorRealToComplexFFT::MinLog2FFTSize;
1250 Объявляет — bool bIsMaxSizeSupported = InSettings.Log2Size <= FVectorRealToComplexFFT::MaxLog2FFTSize;
1251 Объявляет — bool bIsAlignmentSupported = InSettings.bArrays128BitAligned;
1253 Возвращает bIsMinSizeSupported && bIsAlignmentSupported && bIsMaxSizeSupported
```

<a id="sym-1551970"></a>

## Audio::FVectorFFTFactory::NewFFTAlgorithm

Source/Runtime/SignalProcessing/Private/VectorFFT.cpp, строка 1257 · function

```
TUniquePtr<IFFTAlgorithm> Audio::FVectorFFTFactory::NewFFTAlgorithm(const FFFTSettings & InSettings)
```

AST · строки 1257–1264

```
1259 Если (AreFFTSettingsSupported(InSettings))
1261   Возвращает MakeUnique<FVectorRealToComplexFFT>(InSettings.Log2Size)
1263 Возвращает TUniquePtr<IFFTAlgorithm>()
```

<a id="sym-1551971"></a>

## Audio::FVectorRealToComplexFFT::FVectorRealToComplexFFT

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 26 · prototype

```
Audio::FVectorRealToComplexFFT::FVectorRealToComplexFFT(int32 InLog2Size)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551956)

Комментарий исходника

```
Construct a FVectorRealToComplex FFT

@param InLog2Size - Determines the size of the FFT.  FFTSize = 2^InLog2Size.
```

<a id="sym-1551972"></a>

## Audio::FVectorRealToComplexFFT::~FVectorRealToComplexFFT

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 28 · prototype

```
Audio::FVectorRealToComplexFFT::~FVectorRealToComplexFFT()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551957)

<a id="sym-1551973"></a>

## Audio::FVectorRealToComplexFFT::Size

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 31 · prototype

```
int32 Audio::FVectorRealToComplexFFT::Size() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551958)

Комментарий исходника

```
Number of elements in FFT
```

<a id="sym-1551974"></a>

## Audio::FVectorRealToComplexFFT::ForwardScaling

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 34 · prototype

```
EFFTScaling Audio::FVectorRealToComplexFFT::ForwardScaling() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551959)

Комментарий исходника

```
Scaling applied when performing forward FFT.
```

<a id="sym-1551975"></a>

## Audio::FVectorRealToComplexFFT::InverseScaling

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 37 · prototype

```
EFFTScaling Audio::FVectorRealToComplexFFT::InverseScaling() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551960)

Комментарий исходника

```
Scaling applied when performing inverse FFT.
```

<a id="sym-1551976"></a>

## Audio::FVectorRealToComplexFFT::ForwardRealToComplex

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 47 · prototype

```
void Audio::FVectorRealToComplexFFT::ForwardRealToComplex(const float * RESTRICT InReal,float * RESTRICT OutComplex)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551961)

Комментарий исходника

```
ForwardRealToComplex

Perform the forward FFT on real data and produce complex data.

@param InReal - Array of floats to input into fourier transform. Must have FFTSize() elements.
@param OutComplex - Array of floats to store output of fourier transform. Must have (FFTSize() + 2) float elements which represent ((FFTSize() / 2) + 1) complex numbers in interleaved format.
```

<a id="sym-1551977"></a>

## Audio::FVectorRealToComplexFFT::InverseComplexToReal

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 56 · prototype

```
void Audio::FVectorRealToComplexFFT::InverseComplexToReal(const float * RESTRICT InComplex,float * RESTRICT OutReal)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551962)

Комментарий исходника

```
InverseComplexToReal

Perform the inverse FFT on complex data and produce real data.

@param InComplex - Array of floats to input into inverse fourier transform. Must have (FFTSize() + 2) float elements which represent ((FFTSize() / 2) + 1) complex numbers in interleaved format.
@param OutReal - Array of floats to store output of inverse fourier transform. Must have FFTSize() elements.
```

<a id="sym-1551978"></a>

## Audio::FVectorRealToComplexFFT::BatchForwardRealToComplex

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 66 · prototype

```
void Audio::FVectorRealToComplexFFT::BatchForwardRealToComplex(int32 InCount,const float * const RESTRICT InReal[],float * RESTRICT OutComplex[])
```

[Разбор связанной реализации](symbols-1552.md#sym-1551963)

Комментарий исходника

```
BatchForwardRealToComplex

Perform the forward FFT on real data and produce complex data.

@param InCount - The number of transforms to compute.
@param InReal - Array of array of floats to input into fourier transform. Must have InCount elements, each containing FFTSize() elements.
@param OutComplex - Array of array of floats to store output of fourier transform. Must have InCount elements, each with (FFTSize() + 2) float elements which represent ((FFTSize() / 2) + 1) complex numbers in interleaved format.
```

<a id="sym-1551979"></a>

## Audio::FVectorRealToComplexFFT::BatchInverseComplexToReal

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 76 · prototype

```
void Audio::FVectorRealToComplexFFT::BatchInverseComplexToReal(int32 InCount,const float * const RESTRICT InComplex[],float * RESTRICT OutReal[])
```

[Разбор связанной реализации](symbols-1552.md#sym-1551964)

Комментарий исходника

```
BatchInverseComplexToReal

Perform the inverse FFT on complex data and produce real data.

@param InCount - The number of transforms to compute.
@param InComplex - Array of array of floats to input into inverse fourier transform. Must have InCount elements, each with (FFTSize() + 2) float elements which represent ((FFTSize() / 2) + 1) complex numbers in interleaved format.
@param OutReal - Array of array of floats to store output of inverse fourier transform. Must have InCount elements, each with FFTSize() float elements.
```

<a id="sym-1551980"></a>

## Audio::FVectorRealToComplexFFT::InitRealSequenceConversionBuffers

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 91 · prototype

```
void Audio::FVectorRealToComplexFFT::InitRealSequenceConversionBuffers()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551954)

Комментарий исходника

```
Initializes conversion buffers
```

<a id="sym-1551981"></a>

## Audio::FVectorRealToComplexFFT::ConvertSequence

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 94 · prototype

```
void Audio::FVectorRealToComplexFFT::ConvertSequence(const FConversionBuffers & InBuffers,const float * RESTRICT InValues,int32 InStartIndex,float * RESTRICT OutValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551955)

Комментарий исходника

```
Converts a buffer
```

<a id="sym-1551982"></a>

## Audio::FVectorFFTFactory::~FVectorFFTFactory

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 112 · prototype

```
Audio::FVectorFFTFactory::~FVectorFFTFactory()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551965)

<a id="sym-1551983"></a>

## Audio::FVectorFFTFactory::GetFactoryName

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 115 · prototype

```
FName Audio::FVectorFFTFactory::GetFactoryName() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551966)

Комментарий исходника

```
Name of this particular factory.
```

<a id="sym-1551984"></a>

## Audio::FVectorFFTFactory::IsHardwareAccelerated

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 118 · prototype

```
bool Audio::FVectorFFTFactory::IsHardwareAccelerated() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551967)

Комментарий исходника

```
If true, this implementation uses hardware acceleration.
```

<a id="sym-1551985"></a>

## Audio::FVectorFFTFactory::Expects128BitAlignedArrays

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 121 · prototype

```
bool Audio::FVectorFFTFactory::Expects128BitAlignedArrays() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551968)

Комментарий исходника

```
If true, this implementation requires input and output arrays to be 128 bit aligned.
```

<a id="sym-1551986"></a>

## Audio::FVectorFFTFactory::AreFFTSettingsSupported

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 124 · prototype

```
bool Audio::FVectorFFTFactory::AreFFTSettingsSupported(const FFFTSettings & InSettings) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551969)

Комментарий исходника

```
Returns true if the input settings are supported by this factory.
```

<a id="sym-1551987"></a>

## Audio::FVectorFFTFactory::NewFFTAlgorithm

Source/Runtime/SignalProcessing/Private/VectorFFT.h, строка 127 · prototype

```
TUniquePtr<IFFTAlgorithm> Audio::FVectorFFTFactory::NewFFTAlgorithm(const FFFTSettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551970)

Комментарий исходника

```
Creates a new FFT algorithm.
```

<a id="sym-1551988"></a>

## Audio::FVectorLinearResampler::ResampleMono

Source/Runtime/SignalProcessing/Private/VectorLinearResampler.cpp, строка 30 · function

```
uint32 Audio::FVectorLinearResampler::ResampleMono(uint32 OutputFramesNeeded,uint32 FixedPointSampleRate,float const * SourceFrames,float * OutputFrames)
```

Границы Ctags · строки 30–123

```
34 Объявляет — const uint32 FarthestPositionFixed = CurrentFrameFraction + (OutputFramesNeeded - 1) * FixedPointSampleRate;
35 Объявляет — const uint32 NextRunStartPositionFixed = FarthestPositionFixed + FixedPointSampleRate;
37 Объявляет — float const* LeftSamples = SourceFrames;
38 Объявляет — uint32 OutputFrame = 0;
39 Объявляет — uint32 CurrentFrameFixed = CurrentFrameFraction;
41 Ветка препроцессора — #if (PLATFORM_ENABLE_VECTORINTRINSICS || PLATFORM_ENABLE_VECTORINTRINSICS_NEON) // SIMD path.
44   Объявляет — float CurrentFrameFractionFloat = (float)(CurrentFrameFraction & 0xffff);
46   Объявляет — VectorRegister4Float ScaleVec = VectorSetFloat1(1.0f / 65536.0f);
47   Объявляет — VectorRegister4Float TwoVec = VectorSetFloat1(2.0f);
48   Объявляет — VectorRegister4Float OneVec = VectorSetFloat1(1.0f);
49   Объявляет — VectorRegister4Float ThreeVec = VectorSetFloat1(3.0f);
51   Объявляет — VectorRegister4Float CurFracStepVec = VectorSet( (float)((0 * FixedPointSampleRate) & 0xffff), (float)((1 * FixedPointSampleRate) & 0xffff), (float)((2 * FixedPointSampleRate) & 0xffff), (float)((3 * FixedPointSampleRate) & 0xffff));
57   Объявляет — VectorRegister4Float CurFracVec = VectorSetFloat1(CurrentFrameFractionFloat);
58   Записывает в CurFracVec значение VectorAdd(CurFracVec, CurFracStepVec)
59   Записывает в CurFracVec значение VectorMultiply(CurFracVec, ScaleVec)
60   Записывает в CurFracVec значение VectorAdd(CurFracVec, TwoVec)
62   Объявляет — VectorRegister4Float MaskVec = MakeVectorRegisterFloat(0xffbfffff, 0xffbfffff, 0xffbfffff, 0xffbfffff);
64   Объявляет — VectorRegister4Float StepVec = VectorSetFloat1((float)((FixedPointSampleRate * 4) & 0xffff));
65   Записывает в StepVec значение VectorMultiply(StepVec, ScaleVec)
67   Объявляет — uint32 OutputFramesNeededSIMD = OutputFramesNeeded & ~3;
69   Цикл — for (; OutputFrame < OutputFramesNeededSIMD; OutputFrame += 4)
71     Объявляет — uint32 SourceOffsets[4] = { CurrentFrameFixed >> 16, (CurrentFrameFixed + FixedPointSampleRate) >> 16, (CurrentFrameFixed + FixedPointSampleRate + FixedPointSampleRate) >> 16, (CurrentFrameFixed + FixedPointSampleRate + FixedPointSampleRate + FixedPointSampleRate) >> 16 };
79     Объявляет — VectorRegister4Float LeftSamples01 = VectorLoadTwoPairsFloat(LeftSamples + SourceOffsets[0], LeftSamples + SourceOffsets[1]);
81     Объявляет — VectorRegister4Float LeftSamples23 = VectorLoadTwoPairsFloat(LeftSamples + SourceOffsets[2], LeftSamples + SourceOffsets[3]);
85     Объявляет — VectorRegister4Float LeftSamplesFrom, LeftSamplesTo;
86     Вызывает VectorDeinterleave(LeftSamplesFrom, LeftSamplesTo, LeftSamples01, LeftSamples23)
89     Записывает в CurFracVec значение VectorBitwiseAnd(CurFracVec, MaskVec)
90     Объявляет — VectorRegister4Float LerpFactor = VectorSubtract(CurFracVec, TwoVec);
91     Объявляет — VectorRegister4Float OneMinusLerpFactor = VectorSubtract(ThreeVec, CurFracVec);
93     Записывает в CurFracVec значение VectorAdd(CurFracVec, StepVec)
94     Объявляет — VectorRegister4Float OutputVec = VectorAdd(VectorMultiply(LeftSamplesFrom, OneMinusLerpFactor), VectorMultiply(LeftSamplesTo, LerpFactor));
96     Вызывает VectorStore(OutputVec, OutputFrames)
98     Обновляет CurrentFrameFixed операцией += с 4 * FixedPointSampleRate
99     Обновляет OutputFrames операцией += с 4
105 Цикл — for (; OutputFrame < OutputFramesNeeded; OutputFrame++)
107   Объявляет — uint32 SourceOffset = CurrentFrameFixed >> 16;
108   Объявляет — uint32 CurFrac = CurrentFrameFixed & 0xffff;
110   Объявляет — float LerpFactor = (float)(CurFrac) * (1.0f / 65536.0f);
112   Обновляет CurrentFrameFixed операцией += с FixedPointSampleRate
114   Объявляет — float Sample1 = LeftSamples[SourceOffset];
115   Объявляет — float Sample2 = LeftSamples[SourceOffset + 1];
116   Записывает в OutputFrames[0] значение Sample1 * (1 - LerpFactor) + (LerpFactor)* Sample2
118   Операция — OutputFrames++
120 Записывает в CurrentFrameFraction значение NextRunStartPositionFixed - (FarthestPositionFixed & ~0xffff)
122 Возвращает FarthestPositionFixed >> 16
```

<a id="sym-1551989"></a>

## Audio::FVectorLinearResampler::ResampleStereo

Source/Runtime/SignalProcessing/Private/VectorLinearResampler.cpp, строка 125 · function

```
uint32 Audio::FVectorLinearResampler::ResampleStereo(uint32 OutputFramesNeeded,uint32 FixedPointSampleRate,float const * SourceFrames,uint32 SourceFramesStrideFloats,float * OutputFrames,uint32 OutputFramesStrideFloats)
```

Границы Ctags · строки 125–229

```
129 Объявляет — const uint32 FarthestPositionFixed = CurrentFrameFraction + (OutputFramesNeeded - 1) * FixedPointSampleRate;
130 Объявляет — const uint32 NextRunStartPositionFixed = FarthestPositionFixed + FixedPointSampleRate;
132 Объявляет — float const* LeftSamples = SourceFrames;
133 Объявляет — float const* RightSamples = SourceFrames + SourceFramesStrideFloats;
134 Объявляет — uint32 OutputFrame = 0;
135 Объявляет — uint32 CurrentFrameFixed = CurrentFrameFraction;
137 Ветка препроцессора — #if (PLATFORM_ENABLE_VECTORINTRINSICS || PLATFORM_ENABLE_VECTORINTRINSICS_NEON) // SIMD path.
139   Объявляет — float CurrentFrameFractionFloat = (float)(CurrentFrameFraction & 0xffff);
141   Объявляет — VectorRegister4Float ScaleVec = VectorSetFloat1(1.0f / 65536.0f);
142   Объявляет — VectorRegister4Float TwoVec = VectorSetFloat1(2.0f);
143   Объявляет — VectorRegister4Float OneVec = VectorSetFloat1(1.0f);
144   Объявляет — VectorRegister4Float ThreeVec = VectorSetFloat1(3.0f);
146   Объявляет — VectorRegister4Float CurFracStepVec = VectorSet( (float)((0 * FixedPointSampleRate) & 0xffff), (float)((1 * FixedPointSampleRate) & 0xffff), (float)((2 * FixedPointSampleRate) & 0xffff), (float)((3 * FixedPointSampleRate) & 0xffff));
152   Объявляет — VectorRegister4Float CurFracVec = VectorSetFloat1(CurrentFrameFractionFloat);
153   Записывает в CurFracVec значение VectorAdd(CurFracVec, CurFracStepVec)
154   Записывает в CurFracVec значение VectorMultiply(CurFracVec, ScaleVec)
155   Записывает в CurFracVec значение VectorAdd(CurFracVec, TwoVec)
157   Объявляет — VectorRegister4Float MaskVec = MakeVectorRegisterFloat(0xffbfffff, 0xffbfffff, 0xffbfffff, 0xffbfffff);
159   Объявляет — VectorRegister4Float StepVec = VectorSetFloat1((float)((FixedPointSampleRate * 4) & 0xffff));
160   Записывает в StepVec значение VectorMultiply(StepVec, ScaleVec)
162   Объявляет — uint32 OutputFramesNeededSIMD = OutputFramesNeeded & ~3;
164   Цикл — for (; OutputFrame < OutputFramesNeededSIMD; OutputFrame += 4)
166     Объявляет — const uint32 SourceOffsets[4] = { CurrentFrameFixed >> 16, (CurrentFrameFixed + FixedPointSampleRate) >> 16, (CurrentFrameFixed + FixedPointSampleRate + FixedPointSampleRate) >> 16, (CurrentFrameFixed + FixedPointSampleRate + FixedPointSampleRate + FixedPointSampleRate) >> 16 };
174     Объявляет — VectorRegister4Float LeftSamples01 = VectorLoadTwoPairsFloat(LeftSamples + SourceOffsets[0], LeftSamples + SourceOffsets[1]);
175     Объявляет — VectorRegister4Float RightSamples01 = VectorLoadTwoPairsFloat(RightSamples + SourceOffsets[0], RightSamples + SourceOffsets[1]);
178     Объявляет — VectorRegister4Float LeftSamples23 = VectorLoadTwoPairsFloat(LeftSamples + SourceOffsets[2], LeftSamples + SourceOffsets[3]);
179     Объявляет — VectorRegister4Float RightSamples23 = VectorLoadTwoPairsFloat(RightSamples + SourceOffsets[2], RightSamples + SourceOffsets[3]);
183     Объявляет — VectorRegister4Float LeftSamplesFrom, LeftSamplesTo;
184     Вызывает VectorDeinterleave(LeftSamplesFrom, LeftSamplesTo, LeftSamples01, LeftSamples23)
185     Объявляет — VectorRegister4Float RightSamplesFrom, RightSamplesTo;
186     Вызывает VectorDeinterleave(RightSamplesFrom, RightSamplesTo, RightSamples01, RightSamples23)
189     Записывает в CurFracVec значение VectorBitwiseAnd(CurFracVec, MaskVec)
190     Объявляет — VectorRegister4Float LerpFactor = VectorSubtract(CurFracVec, TwoVec);
191     Объявляет — VectorRegister4Float OneMinusLerpFactor = VectorSubtract(ThreeVec, CurFracVec);
193     Записывает в CurFracVec значение VectorAdd(CurFracVec, StepVec)
195     Объявляет — VectorRegister4Float LeftOutputVec = VectorAdd(VectorMultiply(LeftSamplesFrom, OneMinusLerpFactor), VectorMultiply(LeftSamplesTo, LerpFactor));
196     Объявляет — VectorRegister4Float RightOutputVec = VectorAdd(VectorMultiply(RightSamplesFrom, OneMinusLerpFactor), VectorMultiply(RightSamplesTo, LerpFactor));
198     Вызывает VectorStore(LeftOutputVec, OutputFrames)
199     Вызывает VectorStore(RightOutputVec, OutputFrames + OutputFramesStrideFloats)
201     Обновляет CurrentFrameFixed операцией += с 4 * FixedPointSampleRate
202     Обновляет OutputFrames операцией += с 4
207 Цикл — for (; OutputFrame < OutputFramesNeeded; OutputFrame++)
209   Объявляет — uint32 SourceOffset = CurrentFrameFixed >> 16;
210   Объявляет — uint32 CurFrac = CurrentFrameFixed & 0xffff;
212   Объявляет — float LerpFactor = (float)(CurFrac) * (1.0f / 65536.0f);
214   Обновляет CurrentFrameFixed операцией += с FixedPointSampleRate
216   Объявляет — float Sample1 = LeftSamples[SourceOffset];
217   Объявляет — float Sample2 = LeftSamples[SourceOffset + 1];
218   Записывает в OutputFrames[0] значение Sample1 * (1 - LerpFactor) + (LerpFactor)* Sample2
220   Записывает в Sample1 значение RightSamples[SourceOffset]
221   Записывает в Sample2 значение RightSamples[SourceOffset + 1]
222   Записывает в OutputFrames[OutputFramesStrideFloats] значение Sample1 * (1 - LerpFactor) + (LerpFactor)* Sample2
224   Операция — OutputFrames++
226 Записывает в CurrentFrameFraction значение NextRunStartPositionFixed - (FarthestPositionFixed & ~0xffff)
228 Возвращает FarthestPositionFixed >> 16
```

<a id="sym-1551990"></a>

## Audio::FViterbi::Decode

Source/Runtime/SignalProcessing/Private/Viterbi.cpp, строка 7 · function

```
TArray<int32> Audio::FViterbi::Decode(const IViterbiObservations & InObservations,const IViterbiInitialProbability & InInitialProbability,const IViterbiTransitionProbability & InTransitionProbability)
```

AST · строки 7–109

```
10 Объявляет — int32 NumStates = InObservations.GetNumStates();
11 Объявляет — int32 NumTimeSteps = InObservations.GetNumTimeSteps();
13 Если ((NumStates < 1) || (NumTimeSteps < 1))
16   Объявляет — TArray<int32> Empty;
17   Возвращает Empty
21 Объявляет — TArray<TArray<int32>> Backtrack;
22 Объявляет — TArray<int32> MaxIndices;
23 Объявляет — TArray<float> StorageOdd;
24 Объявляет — TArray<float> StorageEven;
25 Объявляет — TArray<float> StorageTemp;
27 Вызывает MaxIndices.SetNumZeroed(NumStates)
28 Вызывает StorageOdd.SetNumZeroed(NumStates)
29 Вызывает StorageEven.SetNumZeroed(NumStates)
30 Вызывает StorageTemp.SetNumZeroed(NumStates)
34 Цикл — for (int32 i = 0; i < NumStates; i++)
36   Записывает в StorageEven[i] значение InInitialProbability.GetInitialLogProbability(i) + InObservations.GetEmissionLogProbability(0, i)
39 Объявляет — float* Temp = StorageTemp.GetData();
42 Цикл — for (int32 TimeStep = 1; TimeStep < NumTimeSteps; TimeStep++)
47   Объявляет — bool bIsOdd = TimeStep & 0x00000001;
48   Объявляет — float* Previous = bIsOdd ? StorageEven.GetData() : StorageOdd.GetData();
49   Объявляет — float* Current = bIsOdd ? StorageOdd.GetData() : StorageEven.GetData();
50   Объявляет — int32* Indices = MaxIndices.GetData();
52   Цикл — for (int32 CurrentState = 0; CurrentState < NumStates; CurrentState++)
55     Объявляет — float EmitLogProb = InObservations.GetEmissionLogProbability(TimeStep, CurrentState);
58     Объявляет — float MaxValue = Previous[0] + InTransitionProbability.GetTransitionLogProbability(TimeStep, 0, CurrentState) + EmitLogProb;
59     Объявляет — int32 MaxIndex = 0;
61     Цикл — for (int32 PreviousState = 1; PreviousState < NumStates; PreviousState++)
63       Объявляет — float Value = Previous[PreviousState] + InTransitionProbability.GetTransitionLogProbability(TimeStep, PreviousState, CurrentState) + EmitLogProb;
64       Если (Value > MaxValue)
66         Записывает в MaxValue значение Value
67         Записывает в MaxIndex значение PreviousState
72     Записывает в Current[CurrentState] значение MaxValue
73     Записывает в Indices[CurrentState] значение MaxIndex
77   Вызывает Backtrack.Add(MaxIndices)
81 Объявляет — float* Final = NumTimeSteps & 0x00000001 ? StorageEven.GetData() : StorageOdd.GetData();
83 Объявляет — float MaxValue = Final[0];
84 Объявляет — int32 MaxIndex = 0;
86 Цикл — for (int32 i = 1; i < NumStates; i++)
88   Если (Final[i] > MaxValue)
90     Записывает в MaxValue значение Final[i]
91     Записывает в MaxIndex значение i
96 Объявляет — TArray<int32> StateSequence;
97 Вызывает StateSequence.Add(MaxIndex)
99 Цикл — for (int32 TimeStep = NumTimeSteps - 2; TimeStep >= 0; TimeStep--)
101   Объявляет — int32 PreviousState = Backtrack[TimeStep][StateSequence.Last()];
102   Вызывает StateSequence.Add(PreviousState)
106 Вызывает Algo::Reverse(StateSequence)
108 Возвращает StateSequence
```

<a id="sym-1551991"></a>

## Audio::FMovingAverager::FMovingAverager

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 11 · function

```
Audio::FMovingAverager::FMovingAverager(uint32 NumSamples)
```

AST · строки 11–17

```
12 Инициализирует — : BufferCursor(0) , AccumulatedSum(0.0f)
15 Вызывает AudioBuffer.Reset()
16 Вызывает AudioBuffer.AddZeroed(FMath::Max<uint32>(NumSamples, 1))
```

<a id="sym-1551992"></a>

## Audio::FMovingAverager::ProcessInput

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 19 · function

```
float Audio::FMovingAverager::ProcessInput(const float & Input,float & Output)
```

AST · строки 19–34

```
21 Объявляет — FScopeLock ScopeLock(&ProcessCriticalSection);
23 Объявляет — float* BufferPtr = AudioBuffer.GetData();
24 Записывает в Output значение BufferPtr[BufferCursor]
25 Записывает в BufferPtr[BufferCursor] значение Input
26 Записывает в BufferCursor значение (BufferCursor + 1) % AudioBuffer.Num()
31 Обновляет AccumulatedSum операцией += с (FMath::Abs(Input) - FMath::Abs(Output))
33 Возвращает AccumulatedSum
```

<a id="sym-1551993"></a>

## Audio::FMovingAverager::SetNumSamples

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 36 · function

```
void Audio::FMovingAverager::SetNumSamples(uint32 NumSamples)
```

AST · строки 36–43

```
38 Объявляет — FScopeLock ScopeLock(&ProcessCriticalSection);
40 Вызывает AudioBuffer.Reset()
41 Вызывает AudioBuffer.AddZeroed(NumSamples)
42 Записывает в AccumulatedSum значение 0.0f
```

<a id="sym-1551994"></a>

## Audio::FMovingVectorAverager::FMovingVectorAverager

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 45 · function

```
Audio::FMovingVectorAverager::FMovingVectorAverager(uint32 NumSamples)
```

AST · строки 45–53

```
46 Инициализирует — : BufferCursor(0) , AccumulatedSum(VectorZero())
49 Вызывает checkf(NumSamples % 4 == 0, TEXT("NumSamples must be divisible by 4!"))
50 Объявляет — const uint32 NumVectors = NumSamples / 4;
51 Вызывает AudioBuffer.Reset()
52 Вызывает AudioBuffer.AddZeroed(NumVectors)
```

<a id="sym-1551995"></a>

## Audio::FMovingVectorAverager::ProcessAudio

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 55 · function

```
float Audio::FMovingVectorAverager::ProcessAudio(const VectorRegister4Float & Input,VectorRegister4Float & Output)
```

AST · строки 55–74

```
57 Объявляет — VectorRegister4Float* BufferPtr = AudioBuffer.GetData();
58 Записывает в Output значение BufferPtr[BufferCursor]
59 Записывает в BufferPtr[BufferCursor] значение Input
60 Записывает в BufferCursor значение (BufferCursor + 1) % AudioBuffer.Num()
65 Объявляет — const VectorRegister4Float AbsInput = VectorAbs(Input);
66 Объявляет — const VectorRegister4Float AbsOutput = VectorAbs(Output);
67 Объявляет — const VectorRegister4Float TotalAccumulation = VectorSubtract(AbsInput, AbsOutput);
68 Записывает в AccumulatedSum значение VectorAdd(AccumulatedSum, TotalAccumulation)
70 Объявляет — alignas(16) float PartionedSums[4];
71 Вызывает VectorStore(AccumulatedSum, PartionedSums)
73 Возвращает (PartionedSums[0] + PartionedSums[1] + PartionedSums[2] + PartionedSums[3]) / (AudioBuffer.Num() * 4)
```

<a id="sym-1551996"></a>

## Audio::FSilenceDetection::FSilenceDetection

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 76 · function

```
Audio::FSilenceDetection::FSilenceDetection(float InOnsetThreshold,float InReleaseThreshold,int32 AttackDurationInSamples,int32 ReleaseDurationInSamples)
```

AST · строки 76–85

```
77 Инициализирует — : Averager(AttackDurationInSamples) , ReleaseTau(FMath::Exp(-1.0f / (ReleaseDurationInSamples / 4))) , OnsetThreshold(InOnsetThreshold) , ReleaseThreshold(InReleaseThreshold) , CurrentAmplitude(0.0f) , bOnsetWasInLastBuffer(false)
84 Вызывает ensureMsgf(InOnsetThreshold > InReleaseThreshold, TEXT("The onset threshold should always be louder than the release threshold."))
```

<a id="sym-1551997"></a>

## Audio::FSilenceDetection::ProcessBuffer

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 87 · function

```
int32 Audio::FSilenceDetection::ProcessBuffer(const float * InAudio,float * OutAudio,int32 NumSamples)
```

AST · строки 87–147

```
89 Если (bOnsetWasInLastBuffer || CurrentAmplitude > ReleaseThreshold)
91   Записывает в bOnsetWasInLastBuffer значение false
96   Цикл — for (int32 InSampleIndex = 0; InSampleIndex < NumSamples; InSampleIndex += 4)
98     Объявляет — const VectorRegister4Float InputVector = VectorLoad(&InAudio[InSampleIndex]);
99     Объявляет — VectorRegister4Float OutputVector;
100     Объявляет — float InstantaneousAmplitude = Averager.ProcessAudio(InputVector, OutputVector);
101     Записывает в CurrentAmplitude значение ReleaseTau * (CurrentAmplitude - InstantaneousAmplitude) + InstantaneousAmplitude
102     Вызывает VectorStore(OutputVector, &OutAudio[InSampleIndex])
106   Если (CurrentAmplitude < ReleaseThreshold)
108     Объявляет — static const int32 DefaultNumSamplesToFadeOutOver = 32;
109     Объявляет — const int32 NumSamplesToFadeOutOver = FMath::Min(NumSamples, DefaultNumSamplesToFadeOutOver);
111     Объявляет — const int32 Offset = NumSamples - NumSamplesToFadeOutOver;
112     Объявляет — TArrayView<float> OutAudioView(&OutAudio[Offset], NumSamplesToFadeOutOver);
113     Вызывает Audio::ArrayFade(OutAudioView, 1.0f, 0.0f)
116   Возвращает NumSamples
118 Иначе
122   Объявляет — int32 OutSampleIndex = 0;
123   Объявляет — bool bHitThreshold = false;
124   Объявляет — float InstantaneousAmplitude = 0.0f;
125   Цикл — for (int32 InSampleIndex = 0; InSampleIndex < NumSamples; InSampleIndex += 4)
127     Объявляет — const VectorRegister4Float InputVector = VectorLoad(&InAudio[InSampleIndex]);
128     Объявляет — VectorRegister4Float OutputVector;
129     Записывает в InstantaneousAmplitude значение Averager.ProcessAudio(InputVector, OutputVector)
131     Если (bHitThreshold)
133       Вызывает VectorStore(OutputVector, &OutAudio[OutSampleIndex])
134       Обновляет OutSampleIndex операцией += с 4
136     Иначе
138       Записывает в bHitThreshold значение InstantaneousAmplitude > OnsetThreshold
142   Записывает в CurrentAmplitude значение InstantaneousAmplitude
143   Записывает в bOnsetWasInLastBuffer значение bHitThreshold
144   Вызывает check(CurrentAmplitude < 100.0f)
145   Возвращает OutSampleIndex
```

<a id="sym-1551998"></a>

## Audio::FSilenceDetection::SetThreshold

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 149 · function

```
void Audio::FSilenceDetection::SetThreshold(float InThreshold)
```

Выполняет присваивание OnsetThreshold из InThreshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в OnsetThreshold значение InThreshold
```

<a id="sym-1551999"></a>

## Audio::FSilenceDetection::GetCurrentAmplitude

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 154 · function

```
float Audio::FSilenceDetection::GetCurrentAmplitude()
```

AST · строки 154–157

```
156 Возвращает CurrentAmplitude
```

<a id="sym-1552000"></a>

## Audio::FSlowAdaptiveGainControl::FSlowAdaptiveGainControl

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 159 · function

```
Audio::FSlowAdaptiveGainControl::FSlowAdaptiveGainControl(float InGainTarget,int32 InAdaptiveRate,float InGainMin,float InGainMax)
```

AST · строки 159–166

```
160 Инициализирует — : PeakDetector(InAdaptiveRate) , GainTarget(InGainTarget) , PreviousGain(1.0f) , GainMin(InGainMin) , GainMax(InGainMax)
165 Пустое тело функции.
```

