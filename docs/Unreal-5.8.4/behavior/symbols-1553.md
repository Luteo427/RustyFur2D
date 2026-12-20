# Записи 1552001–1553000

[По модулям](README.md) · [Предыдущий том](symbols-1552.md) · [Следующий том](symbols-1554.md)

<a id="sym-1552001"></a>

## Audio::FSlowAdaptiveGainControl::ProcessAudio

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 168 · function

```
float Audio::FSlowAdaptiveGainControl::ProcessAudio(float * InAudio,int32 NumSamples,float InAmplitude)
```

AST · строки 168–178

```
170 Объявляет — float PeakDetectorOutput = 0.0f;
171 Объявляет — const float EstimatedPeak = PeakDetector.ProcessInput(InAmplitude, PeakDetectorOutput);
172 Объявляет — const float TargetGain = GetTargetGain(EstimatedPeak);
173 Объявляет — TArrayView<float> InAudioView(InAudio, NumSamples);
174 Вызывает Audio::ArrayFade(InAudioView, PreviousGain, TargetGain)
175 Записывает в PreviousGain значение TargetGain
177 Возвращает TargetGain
```

<a id="sym-1552002"></a>

## Audio::FSlowAdaptiveGainControl::SetAdaptiveRate

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 180 · function

```
void Audio::FSlowAdaptiveGainControl::SetAdaptiveRate(int32 InAdaptiveRate)
```

Передаёт управление PeakDetector.SetNumSamples с аргументами InAdaptiveRate. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает PeakDetector.SetNumSamples(InAdaptiveRate)
```

<a id="sym-1552003"></a>

## Audio::FSlowAdaptiveGainControl::GetTargetGain

Source/Runtime/SignalProcessing/Private/VoiceProcessing.cpp, строка 185 · function

```
float Audio::FSlowAdaptiveGainControl::GetTargetGain(float InAmplitude)
```

AST · строки 185–189

```
187 Объявляет — const float UnclampedGain = GainTarget / InAmplitude;
188 Возвращает FMath::Clamp(UnclampedGain, GainMin, GainMax)
```

<a id="sym-1552004"></a>

## Audio::FVolumeFader::FVolumeFader

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 9 · function

```
Audio::FVolumeFader::FVolumeFader()
```

AST · строки 9–17

```
10 Инициализирует — : Alpha(1.0f) , Target(1.0f) , ActiveDuration(-1.0f) , FadeDuration(-1.0f) , Elapsed(0.0f) , FadeCurve(EFaderCurve::Linear)
16 Пустое тело функции.
```

<a id="sym-1552005"></a>

## Audio::FVolumeFader::AlphaToVolume

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 19 · function

```
float Audio::FVolumeFader::AlphaToVolume(float InAlpha,EFaderCurve InCurve,float InStartingValue,float InTarget)
```

AST · строки 19–57

```
21 Выбор ветви — switch (InCurve)
23   Ветка EFaderCurve::Linear
25     Возвращает InAlpha
28   Ветка EFaderCurve::SCurve
30     Объявляет — const float NormalizedAlpha = FMath::GetMappedRangeValueClamped(FVector2f(InStartingValue, InTarget), FVector2f(0.0f, 1.0f), InAlpha);
31     Объявляет — float Volume = 0.5f * Audio::FastSin(PI * NormalizedAlpha - HALF_PI) + 0.5f;
32     Записывает в Volume значение FMath::GetMappedRangeValueClamped(FVector2f(0.0f, 1.0f), FVector2f(InStartingValue, InTarget), Volume)
33     Возвращает FMath::Max(0.0f, Volume)
36   Ветка EFaderCurve::Sin
38     Объявляет — const float NormalizedAlpha = FMath::GetMappedRangeValueClamped(FVector2f(InStartingValue, InTarget), FVector2f(0.0f, 1.0f), InAlpha);
39     Объявляет — float Volume = Audio::FastSin(HALF_PI * NormalizedAlpha);
40     Записывает в Volume значение FMath::GetMappedRangeValueClamped(FVector2f(0.0f, 1.0f), FVector2f(InStartingValue, InTarget), Volume)
41     Возвращает FMath::Max(0.0f, Volume)
44   Ветка EFaderCurve::Logarithmic
46     Возвращает Audio::ConvertToLinear(InAlpha)
49   Ветка default
51     Операция — static_assert(static_cast<int32>(EFaderCurve::Count) == 4, "Possible missing switch case coverage for EAudioFade");
53     Выходит из ближайшего цикла или switch — break;
56 Возвращает 1.0f
```

<a id="sym-1552006"></a>

## Audio::FVolumeFader::Activate

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 59 · function

```
void Audio::FVolumeFader::Activate()
```

AST · строки 59–65

```
61 Если (ActiveDuration == 0.0f)
63   Записывает в ActiveDuration значение -1.0f
```

<a id="sym-1552007"></a>

## Audio::FVolumeFader::Deactivate

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 67 · function

```
void Audio::FVolumeFader::Deactivate()
```

AST · строки 67–71

```
69 Вызывает StopFade()
70 Записывает в ActiveDuration значение 0.0f
```

<a id="sym-1552008"></a>

## Audio::FVolumeFader::GetActiveDuration

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 73 · function

```
float Audio::FVolumeFader::GetActiveDuration() const
```

AST · строки 73–76

```
75 Возвращает ActiveDuration
```

<a id="sym-1552009"></a>

## Audio::FVolumeFader::GetVolume

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 78 · function

```
float Audio::FVolumeFader::GetVolume() const
```

Возвращает результат AlphaToVolume с аргументами Alpha, FadeCurve, StartingValue, Target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает AlphaToVolume(Alpha, FadeCurve, StartingValue, Target)
```

<a id="sym-1552010"></a>

## Audio::FVolumeFader::GetVolumeAfterTime

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 83 · function

```
float Audio::FVolumeFader::GetVolumeAfterTime(float InDeltaTime) const
```

AST · строки 83–118

```
85 Записывает в InDeltaTime значение FMath::Max(0.0f, InDeltaTime)
88 Объявляет — float FutureAlpha = Alpha;
89 Объявляет — const float Duration = Elapsed + InDeltaTime;
92 Если (ActiveDuration >= 0.0f && Duration > ActiveDuration)
94   Возвращает 1.0f
97 Если (Duration < FadeDuration)
100   Объявляет — float MinValue = 0.0f;
101   Объявляет — float MaxValue = 0.0f;
102   Если (Alpha < Target)
104     Записывает в MinValue значение Alpha
105     Записывает в MaxValue значение Target
107   Иначе
109     Записывает в MinValue значение Target
110     Записывает в MaxValue значение Alpha
113   Записывает в FutureAlpha значение Alpha + ((Target - Alpha) * InDeltaTime / (FadeDuration - Elapsed))
114   Записывает в FutureAlpha значение FMath::Clamp(FutureAlpha, MinValue, MaxValue)
117 Возвращает AlphaToVolume(FutureAlpha, FadeCurve, StartingValue, Target)
```

<a id="sym-1552011"></a>

## Audio::FVolumeFader::GetFadeDuration

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 120 · function

```
float Audio::FVolumeFader::GetFadeDuration() const
```

AST · строки 120–123

```
122 Возвращает FadeDuration
```

<a id="sym-1552012"></a>

## Audio::FVolumeFader::GetCurve

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 125 · function

```
EFaderCurve Audio::FVolumeFader::GetCurve() const
```

AST · строки 125–128

```
127 Возвращает FadeCurve
```

<a id="sym-1552013"></a>

## Audio::FVolumeFader::GetTargetVolume

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 130 · function

```
float Audio::FVolumeFader::GetTargetVolume() const
```

AST · строки 130–154

```
132 Выбор ветви — switch (FadeCurve)
134   Ветка EFaderCurve::Linear
135   Ветка EFaderCurve::SCurve
136   Ветка EFaderCurve::Sin
138     Возвращает Target
141   Ветка EFaderCurve::Logarithmic
143     Возвращает Audio::ConvertToLinear(Target)
146   Ветка default
148     Операция — static_assert(static_cast<int32>(EFaderCurve::Count) == 4, "Possible missing switch case coverage for EAudioFade");
150     Выходит из ближайшего цикла или switch — break;
153 Возвращает 1.0f
```

<a id="sym-1552014"></a>

## Audio::FVolumeFader::IsActive

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 156 · function

```
bool Audio::FVolumeFader::IsActive() const
```

AST · строки 156–159

```
158 Возвращает Elapsed < ActiveDuration || ActiveDuration < 0.0f
```

<a id="sym-1552015"></a>

## Audio::FVolumeFader::IsFading

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 161 · function

```
bool Audio::FVolumeFader::IsFading() const
```

Результат определяет оператор < для левого операнда Elapsed и правого операнда FadeDuration.

AST · строки 161–164

```
163 Возвращает Elapsed < FadeDuration
```

<a id="sym-1552016"></a>

## Audio::FVolumeFader::IsFadingIn

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 166 · function

```
bool Audio::FVolumeFader::IsFadingIn() const
```

AST · строки 166–169

```
168 Возвращает IsFading() && Target > Alpha
```

<a id="sym-1552017"></a>

## Audio::FVolumeFader::IsFadingOut

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 171 · function

```
bool Audio::FVolumeFader::IsFadingOut() const
```

AST · строки 171–174

```
173 Возвращает IsFading() && Target < Alpha
```

<a id="sym-1552018"></a>

## Audio::FVolumeFader::SetActiveDuration

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 176 · function

```
void Audio::FVolumeFader::SetActiveDuration(float InDuration)
```

AST · строки 176–187

```
178 Если (InDuration < 0.0f)
180   Вызывает Activate()
182 Иначе
184   Записывает в ActiveDuration значение InDuration
185   Записывает в Elapsed значение 0.0f
```

<a id="sym-1552019"></a>

## Audio::FVolumeFader::SetVolume

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 189 · function

```
void Audio::FVolumeFader::SetVolume(float InVolume)
```

AST · строки 189–196

```
191 Записывает в Alpha значение InVolume
192 Записывает в Elapsed значение 0.0f
193 Записывает в FadeCurve значение EFaderCurve::Linear
194 Записывает в FadeDuration значение -1.0f
195 Записывает в Target значение InVolume
```

<a id="sym-1552020"></a>

## Audio::FVolumeFader::StartFade

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 198 · function

```
void Audio::FVolumeFader::StartFade(float InVolume,float InDuration,EFaderCurve InCurve)
```

AST · строки 198–228

```
200 Если (InDuration <= 0.0f)
202   Вызывает SetVolume(InVolume)
203   Завершает вызов без значения
206 Если (InCurve != EFaderCurve::Logarithmic)
208   Если (FadeCurve == EFaderCurve::Logarithmic)
210     Записывает в Alpha значение Audio::ConvertToLinear(Alpha)
212   Записывает в Target значение InVolume
214 Иначе
216   Объявляет — const float DecibelFloor = KINDA_SMALL_NUMBER;
217   Если (FadeCurve != EFaderCurve::Logarithmic)
219     Записывает в Alpha значение Audio::ConvertToDecibels(Alpha, DecibelFloor)
221   Записывает в Target значение Audio::ConvertToDecibels(InVolume, DecibelFloor)
224 Записывает в Elapsed значение 0.0f
225 Записывает в FadeCurve значение InCurve
226 Записывает в FadeDuration значение InDuration
227 Записывает в StartingValue значение Alpha
```

<a id="sym-1552021"></a>

## Audio::FVolumeFader::StopFade

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 230 · function

```
void Audio::FVolumeFader::StopFade()
```

AST · строки 230–240

```
232 Если (FadeCurve == EFaderCurve::Logarithmic)
234   Записывает в Alpha значение Audio::ConvertToLinear(Alpha)
236 Записывает в Target значение Alpha
237 Записывает в FadeCurve значение EFaderCurve::Linear
238 Записывает в Elapsed значение ActiveDuration
239 Записывает в FadeDuration значение -1.0f
```

<a id="sym-1552022"></a>

## Audio::FVolumeFader::Update

Source/Runtime/SignalProcessing/Private/VolumeFader.cpp, строка 242 · function

```
void Audio::FVolumeFader::Update(float InDeltaTime)
```

AST · строки 242–287

```
246 Объявляет — const bool bIsFading = IsFading();
247 Объявляет — const bool bIsActive = IsActive();
249 Обновляет Elapsed операцией += с InDeltaTime
251 Если (!bIsFading || !bIsActive)
253   Завершает вызов без значения
258 Объявляет — float MinValue = 0.0f;
259 Объявляет — float MaxValue = 0.0f;
261 Если (FadeDuration < Elapsed)
263   Записывает в Alpha значение Target
264   Вызывает StopFade()
265   Завершает вызов без значения
267 Иначе
267   Если (Alpha < Target)
269     Записывает в MinValue значение Alpha
270     Записывает в MaxValue значение Target
272   Иначе
274     Записывает в MinValue значение Target
275     Записывает в MaxValue значение Alpha
278 Обновляет Alpha операцией += с (Target - Alpha) * InDeltaTime / (FadeDuration - Elapsed)
279 Записывает в Alpha значение FMath::Clamp(Alpha, MinValue, MaxValue)
283 Если (InDeltaTime > SMALL_NUMBER && FMath::IsNearlyEqual(Alpha, Target))
285   Вызывает StopFade()
```

<a id="sym-1552023"></a>

## FWavEncoder::FWavEncoder

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 5 · function

```
FWavEncoder::FWavEncoder(const FSoundQualityInfo & InInfo,int32 AudioCallbackSize)
```

AST · строки 5–10

```
6 Инициализирует — : IAudioEncoder(AudioCallbackSize * 4, AudioCallbackSize * 4 * sizeof(float) * 2) , CallbackSize(AudioCallbackSize)
9 Вызывает Init(InInfo)
```

<a id="sym-1552024"></a>

## FWavEncoder::GetCompressedPacketSize

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 12 · function

```
int32 FWavEncoder::GetCompressedPacketSize() const
```

AST · строки 12–15

```
14 Возвращает 0
```

<a id="sym-1552025"></a>

## FWavEncoder::SamplesRequiredPerEncode

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 17 · function

```
int64 FWavEncoder::SamplesRequiredPerEncode() const
```

AST · строки 17–20

```
19 Возвращает CallbackSize
```

<a id="sym-1552026"></a>

## AppendToTail

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 22 · function

```
void AppendToTail(TArray<uint8> & InByteArray,const uint32 Value)
```

AST · строки 22–25

```
24 Вызывает InByteArray.Append((uint8*) &Value, sizeof(uint32))
```

<a id="sym-1552027"></a>

## AppendToTail

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 27 · function

```
void AppendToTail(TArray<uint8> & InByteArray,const uint16 Value)
```

AST · строки 27–30

```
29 Вызывает InByteArray.Append((uint8*) &Value, sizeof(uint16))
```

<a id="sym-1552028"></a>

## AppendToTail

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 32 · function

```
void AppendToTail(TArray<uint8> & InByteArray,const uint8 Value)
```

AST · строки 32–35

```
34 Вызывает InByteArray.Append(&Value, sizeof(uint8))
```

<a id="sym-1552029"></a>

## FWavEncoder::StartFile

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 37 · function

```
bool FWavEncoder::StartFile(const FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutFileStart)
```

AST · строки 37–115

```
40 Вызывает OutFileStart.Reset()
47 Объявляет — uint8 ChunkID[4] = { 'R', 'I', 'F', 'F' };
48 Вызывает OutFileStart.Append(ChunkID, 4)
52 Вызывает AppendToTail(OutFileStart, static_cast<uint32>(InQualityInfo.SampleDataSize + 36))
57 Объявляет — uint8 Format[4] = { 'W', 'A', 'V', 'E' };
58 Вызывает OutFileStart.Append(Format, 4)
63 Объявляет — uint8 Subchunk1ID[4] = { 'f', 'm', 't', ' ' };
64 Вызывает OutFileStart.Append(Subchunk1ID, 4)
69 Вызывает AppendToTail(OutFileStart, static_cast<uint32>(16))
74 Вызывает AppendToTail(OutFileStart, static_cast<uint16>(1))
79 Вызывает AppendToTail(OutFileStart, static_cast<uint16>(InQualityInfo.NumChannels))
84 Вызывает AppendToTail(OutFileStart, static_cast<uint32>(InQualityInfo.SampleRate))
89 Объявляет — uint32 ByteRate = InQualityInfo.SampleRate * InQualityInfo.NumChannels * 2;
90 Вызывает AppendToTail(OutFileStart, static_cast<uint32>(ByteRate))
95 Объявляет — uint16 BlockAlign = 2;
96 Вызывает AppendToTail(OutFileStart, static_cast<uint16>(BlockAlign))
101 Вызывает AppendToTail(OutFileStart, static_cast<uint16>(16))
106 Объявляет — uint8 Subchunk2ID[4] = { 'd','a','t','a' };
107 Вызывает OutFileStart.Append(Subchunk2ID, 4)
112 Вызывает AppendToTail(OutFileStart, static_cast<uint32>(InQualityInfo.SampleDataSize))
114 Возвращает true
```

<a id="sym-1552030"></a>

## FWavEncoder::EncodeChunk

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 117 · function

```
bool FWavEncoder::EncodeChunk(const TArray<float> & InAudio,TArray<uint8> & OutBytes)
```

AST · строки 117–128

```
119 Вызывает OutBytes.AddUninitialized(InAudio.Num() * sizeof(int16))
121 Объявляет — int16* DataPtr = (int16*) OutBytes.GetData();
122 Цикл — for (int32 Index = 0; Index < InAudio.Num(); Index++)
124   Записывает в DataPtr[Index] значение (int16)(InAudio[Index] * 32767.0f)
127 Возвращает true
```

<a id="sym-1552031"></a>

## FWavEncoder::EndFile

Source/Runtime/SignalProcessing/Private/WavEncoder.cpp, строка 130 · function

```
bool FWavEncoder::EndFile(TArray<uint8> & OutBytes)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–134

```
133 Возвращает true
```

<a id="sym-1552032"></a>

## WavFormatUtils::LexToStringWavChannelMask

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 131 · function

```
const TCHAR * WavFormatUtils::LexToStringWavChannelMask(const uint32 InSingleSpeakerMask)
```

AST · строки 131–156

```
133 Вызывает check(FMath::CountBits(InSingleSpeakerMask) == 1)
134 Выбор ветви — switch (InSingleSpeakerMask)
136   Вызывает CASE_TO_STRING( UE_SPEAKER_FRONT_LEFT )
137   Вызывает CASE_TO_STRING( UE_SPEAKER_FRONT_RIGHT )
138   Вызывает CASE_TO_STRING( UE_SPEAKER_FRONT_CENTER )
139   Вызывает CASE_TO_STRING( UE_SPEAKER_LOW_FREQUENCY )
140   Вызывает CASE_TO_STRING( UE_SPEAKER_BACK_LEFT )
141   Вызывает CASE_TO_STRING( UE_SPEAKER_BACK_RIGHT )
142   Вызывает CASE_TO_STRING( UE_SPEAKER_FRONT_LEFT_OF_CENTER )
143   Вызывает CASE_TO_STRING( UE_SPEAKER_FRONT_RIGHT_OF_CENTER )
144   Вызывает CASE_TO_STRING( UE_SPEAKER_BACK_CENTER )
145   Вызывает CASE_TO_STRING( UE_SPEAKER_SIDE_LEFT )
146   Вызывает CASE_TO_STRING( UE_SPEAKER_SIDE_RIGHT )
147   Вызывает CASE_TO_STRING( UE_SPEAKER_TOP_CENTER )
148   Вызывает CASE_TO_STRING( UE_SPEAKER_TOP_FRONT_LEFT )
149   Вызывает CASE_TO_STRING( UE_SPEAKER_TOP_FRONT_CENTER )
150   Вызывает CASE_TO_STRING( UE_SPEAKER_TOP_FRONT_RIGHT )
151   Вызывает CASE_TO_STRING( UE_SPEAKER_TOP_BACK_LEFT )
152   Вызывает CASE_TO_STRING( UE_SPEAKER_TOP_BACK_CENTER )
153   Вызывает CASE_TO_STRING( UE_SPEAKER_TOP_BACK_RIGHT )
154   Ветка default
154     Возвращает TEXT("Unknown WavBitMask")
```

<a id="sym-1552033"></a>

## WavFormatUtils::LexToStringCommonFormat

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 159 · function

```
const TCHAR * WavFormatUtils::LexToStringCommonFormat(const uint32 InChannelMask)
```

AST · строки 159–169

```
161 Перебор — for (const CommonFormats::FCommonFormat& i : CommonFormats::Formats)
163   Если (i.Bitfield == InChannelMask)
165     Возвращает i.FriendlyName
168 Возвращает TEXT("Unknown WavFormat")
```

<a id="sym-1552034"></a>

## WavFormatUtils::LexToStringCommonFormat

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 171 · function

```
const TCHAR * WavFormatUtils::LexToStringCommonFormat(const TArray<FName> & InChannelIds)
```

AST · строки 171–178

```
173 Если (TArray<EAudioMixerChannel::Type> Channels; ChannelIdToMixerChannels(InChannelIds, Channels))
175   Возвращает LexToStringCommonFormat(Channels)
177 Возвращает TEXT("Unknown WavFormat")
```

<a id="sym-1552035"></a>

## WavFormatUtils::LexToStringCommonFormat

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 179 · function

```
const TCHAR * WavFormatUtils::LexToStringCommonFormat(const TArray<EAudioMixerChannel::Type> & InChannels)
```

AST · строки 179–182

```
181 Возвращает LexToStringCommonFormat(MixerChannelsToChannelMask(InChannels))
```

<a id="sym-1552036"></a>

## WavFormatUtils::NumChannelsToMixerChannels

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 184 · function

```
TOptional<TArray<EAudioMixerChannel::Type>> WavFormatUtils::NumChannelsToMixerChannels(const int32 InNumChannels)
```

AST · строки 184–191

```
186 Если (TOptional<uint32> Result = NumChannelsToCommonChannelMask(InNumChannels); Result.IsSet())
188   Возвращает ChannelMaskToMixerChannels(*Result)
190 Возвращает {}
```

<a id="sym-1552037"></a>

## WavFormatUtils::NumChannelsToMixerChannelsRef

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 193 · function

```
const TArray<EAudioMixerChannel::Type> & WavFormatUtils::NumChannelsToMixerChannelsRef(const int32 InNumChannels)
```

Границы Ctags · строки 193–213

```
196 Вызывает check(InNumChannels > 0)
197 Вызывает check(InNumChannels <= 8)
198 Выбор ветви — switch (InNumChannels)
200   Ветка default
200     Выходит из ближайшего цикла или switch — break;
201   Ветка 1
201     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
201     Возвращает Channels
202   Ветка 2
202     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
202     Возвращает Channels
203   Ветка 3
203     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
203     Возвращает Channels
204   Ветка 4
204     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
204     Возвращает Channels
205   Ветка 5
205     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
205     Возвращает Channels
206   Ветка 6
206     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
206     Возвращает Channels
207   Ветка 7
207     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
207     Возвращает Channels
208   Ветка 8
208     Объявляет — static TArray<EAudioMixerChannel::Type> Channels = *NumChannelsToMixerChannels(InNumChannels);
208     Возвращает Channels
210 Вызывает checkNoEntry()
211 Объявляет — static TArray<EAudioMixerChannel::Type> Blank;
212 Возвращает Blank
```

<a id="sym-1552038"></a>

## WavFormatUtils::ChannelMaskToMixerChannel

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 215 · function

```
EAudioMixerChannel::Type WavFormatUtils::ChannelMaskToMixerChannel(const uint32 InChannelMask)
```

AST · строки 215–224

```
217 Вызывает check(FMath::CountBits(InChannelMask) == 1)
218 Объявляет — const uint32 BitIndex = 31 - FMath::CountLeadingZeros(InChannelMask);
219 Если (BitIndex >= EAudioMixerChannel::ChannelTypeCount)
221   Возвращает EAudioMixerChannel::Unknown
223 Возвращает static_cast<EAudioMixerChannel::Type>(BitIndex)
```

<a id="sym-1552039"></a>

## WavFormatUtils::ChannelMaskToMixerChannels

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 226 · function

```
TArray<EAudioMixerChannel::Type> WavFormatUtils::ChannelMaskToMixerChannels(const uint32 InChannelMask)
```

AST · строки 226–238

```
228 Объявляет — TArray<EAudioMixerChannel::Type> Channels;
229 Вызывает Channels.Reserve(FMath::CountLeadingZeros(InChannelMask))
230 Цикл — for (int32 i=0; i < EAudioMixerChannel::ChannelTypeCount; ++i)
232   Если (InChannelMask & (1 << i))
234     Вызывает Channels.Emplace(static_cast<EAudioMixerChannel::Type>(i))
237 Возвращает Channels
```

<a id="sym-1552040"></a>

## WavFormatUtils::MixerChannelsToChannelMask

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 240 · function

```
uint32 WavFormatUtils::MixerChannelsToChannelMask(const TArray<EAudioMixerChannel::Type> & InChannels)
```

AST · строки 240–248

```
242 Объявляет — uint32 ChannelMask = 0;
243 Перебор — for (const EAudioMixerChannel::Type i : InChannels)
245   Обновляет ChannelMask операцией |= с 1 << i
247 Возвращает ChannelMask
```

<a id="sym-1552041"></a>

## WavFormatUtils::NumChannelsToCommonChannelMask

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 250 · function

```
TOptional<uint32> WavFormatUtils::NumChannelsToCommonChannelMask(const int32 InNumChannels)
```

AST · строки 250–267

```
252 Объявляет — using namespace CommonFormats;
253 Выбор ветви — switch (InNumChannels)
255   Ветка 1
255     Возвращает Mono
256   Ветка 2
256     Возвращает Stereo
257   Ветка 3
257     Возвращает Stereo_2_1
258   Ветка 4
258     Возвращает Quad_Back
259   Ветка 5
259     Возвращает Surround_5_0
260   Ветка 6
260     Возвращает Surround_5_1
261   Ветка 7
261     Возвращает Surround_7_0
262   Ветка 8
262     Возвращает Surround_7_1
263   Ветка 12
263     Возвращает Surround_7_1_4
264   Ветка default
264     Выходит из ближайшего цикла или switch — break;
266 Возвращает {}
```

<a id="sym-1552042"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 269 · function

```
FString WavFormatUtils::MakePrettyString(const uint32 InChannelMask)
```

AST · строки 269–272

```
271 Возвращает MakePrettyString(ChannelMaskToMixerChannels(InChannelMask))
```

<a id="sym-1552043"></a>

## WavFormatUtils::CamelCaseToAcronym

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 274 · function

```
FString WavFormatUtils::CamelCaseToAcronym(const FString & InCamelCase)
```

AST · строки 274–281

```
276 Объявляет — TArray<TCHAR> Chars;
277 Вызывает Algo::TransformIf(InCamelCase, Chars, [](const TCHAR Char) -> bool { return FChar::IsUpper(Char); }, [](const TCHAR Char) -> TCHAR { return Char; })
280 Возвращает FString(Chars)
```

<a id="sym-1552044"></a>

## WavFormatUtils::CamelCaseToAcronym::__anon827857450102

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 278 · function

```
bool WavFormatUtils::CamelCaseToAcronym::__anon827857450102(const TCHAR Char)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — []
278 Возвращает FChar::IsUpper(Char)
```

<a id="sym-1552045"></a>

## WavFormatUtils::CamelCaseToAcronym::__anon827857450202

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 279 · function

```
TCHAR WavFormatUtils::CamelCaseToAcronym::__anon827857450202(const TCHAR Char)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — []
279 Возвращает Char
```

<a id="sym-1552046"></a>

## WavFormatUtils::LexToShortString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 283 · function

```
const TCHAR * WavFormatUtils::LexToShortString(const EAudioMixerChannel::Type InChannel)
```

AST с фрагментами · строки 283–304

```
286 Если (InChannel == EAudioMixerChannel::LowFrequency)
288   Возвращает TEXT("LFE")
290 Объявляет — using namespace EAudioMixerChannel;
291 Операция — #define CASE_TO_STATIC_SHORT(X) case X:\ {\ static const FString ShortName = CamelCaseToAcronym(ToString(InChannel));\ return *ShortName;\ }
296 Выбор ветви — switch (InChannel)
298   Вызывает FOREACH_EAUDIOMIXERCHANNEL(CASE_TO_STATIC_SHORT)
299   Ветка default
300     Выходит из ближайшего цикла или switch — break;
302 Возвращает TEXT("Unknown")
303 Операция — #undef CASE_TO_STATIC_SHORT
```

<a id="sym-1552047"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 306 · function

```
FString WavFormatUtils::MakePrettyShortString(const uint32 InChannelMask)
```

AST · строки 306–309

```
308 Возвращает MakePrettyShortString(ChannelMaskToMixerChannels(InChannelMask))
```

<a id="sym-1552048"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 311 · function

```
FString WavFormatUtils::MakePrettyShortString(const TArray<EAudioMixerChannel::Type> & InChannels)
```

AST · строки 311–317

```
313 Возвращает FString::JoinBy(InChannels, TEXT(", "), [](const EAudioMixerChannel::Type i) -> FString { return LexToShortString(i); })
```

<a id="sym-1552049"></a>

## WavFormatUtils::MakePrettyShortString::__anon827857450302

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 314 · function

```
FString WavFormatUtils::MakePrettyShortString::__anon827857450302(const EAudioMixerChannel::Type i)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — []
315 Возвращает LexToShortString(i)
```

<a id="sym-1552050"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 319 · function

```
FString WavFormatUtils::MakePrettyShortString(const TArray<FName> & InChannelIds)
```

AST · строки 319–328

```
322 Если (TArray<EAudioMixerChannel::Type> Channels; ChannelIdToMixerChannels(InChannelIds, Channels))
324   Возвращает MakePrettyShortString(Channels)
327 Возвращает MakePrettyString(InChannelIds)
```

<a id="sym-1552051"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 330 · function

```
FString WavFormatUtils::MakePrettyString(const TArray<EAudioMixerChannel::Type> & InArray)
```

AST · строки 330–336

```
332 Возвращает FString::JoinBy(InArray, TEXT(", "), [](const EAudioMixerChannel::Type i) -> FString { return EAudioMixerChannel::ToString(i); })
```

<a id="sym-1552052"></a>

## WavFormatUtils::MakePrettyString::__anon827857450402

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 333 · function

```
FString WavFormatUtils::MakePrettyString::__anon827857450402(const EAudioMixerChannel::Type i)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — []
334 Возвращает EAudioMixerChannel::ToString(i)
```

<a id="sym-1552053"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 338 · function

```
FString WavFormatUtils::MakePrettyString(const TArray<FName> & InChannelIDs)
```

AST · строки 338–344

```
340 Возвращает FString::JoinBy(InChannelIDs, TEXT(", "), [](const FName i) -> FString { return LexToString(i); })
```

<a id="sym-1552054"></a>

## WavFormatUtils::MakePrettyString::__anon827857450502

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 341 · function

```
FString WavFormatUtils::MakePrettyString::__anon827857450502(const FName i)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — []
342 Возвращает LexToString(i)
```

<a id="sym-1552055"></a>

## WavFormatUtils::ChannelIdToMixerChannels

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 346 · function

```
bool WavFormatUtils::ChannelIdToMixerChannels(const TArray<FName> & InChannelIds,TArray<EAudioMixerChannel::Type> & OutChannels)
```

AST · строки 346–360

```
348 Объявляет — bool bResult = true;
349 Вызывает OutChannels.Reset(InChannelIds.Num())
350 Вызывает Algo::Transform(InChannelIds, OutChannels, [&bResult](const FName InName) -> EAudioMixerChannel::Type { if (TOptional<EAudioMixerChannel::Type> Enum = EAudioMixerChannel::FromName(InName); Enum.IsSet()) { return *Enum; } bResult = false; return EAudioMixerChannel::Unknown; })
359 Возвращает bResult
```

<a id="sym-1552056"></a>

## WavFormatUtils::ChannelIdToMixerChannels::__anon827857450602

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 351 · function

```
EAudioMixerChannel::Type WavFormatUtils::ChannelIdToMixerChannels::__anon827857450602(const FName InName)
```

Лямбда AST · строки 351–358

```
350 Захват лямбды — [&bResult]
352 Если (TOptional<EAudioMixerChannel::Type> Enum = EAudioMixerChannel::FromName(InName); Enum.IsSet())
354   Возвращает *Enum
356 Записывает в bResult значение false
357 Возвращает EAudioMixerChannel::Unknown
```

<a id="sym-1552057"></a>

## WavFormatUtils::MixerChannelToChannelIds

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 362 · function

```
void WavFormatUtils::MixerChannelToChannelIds(const TArray<EAudioMixerChannel::Type> & InMixerChannels,TArray<FName> & OutChannelIds)
```

AST · строки 362–369

```
364 Вызывает OutChannelIds.Reset(InMixerChannels.Num())
365 Вызывает Algo::Transform(InMixerChannels, OutChannelIds, [](const EAudioMixerChannel::Type InChannel) -> FName { return EAudioMixerChannel::ToName(InChannel); })
```

<a id="sym-1552058"></a>

## WavFormatUtils::MixerChannelToChannelIds::__anon827857450702

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 366 · function

```
FName WavFormatUtils::MixerChannelToChannelIds::__anon827857450702(const EAudioMixerChannel::Type InChannel)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — []
367 Возвращает EAudioMixerChannel::ToName(InChannel)
```

<a id="sym-1552059"></a>

## WavFormatUtils::MixerChannelToSpeaker

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 373 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TOptional<EAudioSpeakers> WavFormatUtils::MixerChannelToSpeaker(const EAudioMixerChannel::Type InChannel)
```

AST · строки 373–390

```
375 Объявляет — using EAudioMixerChannel::Type;
376 Выбор ветви — switch (InChannel)
378   Ветка Type::FrontLeft
378     Возвращает SPEAKER_FrontLeft
379   Ветка Type::FrontRight
379     Возвращает SPEAKER_FrontRight
380   Ветка Type::FrontCenter
380     Возвращает SPEAKER_FrontCenter
381   Ветка Type::LowFrequency
381     Возвращает SPEAKER_LowFrequency
382   Ветка Type::SideLeft
382     Возвращает SPEAKER_LeftSurround
383   Ветка Type::SideRight
383     Возвращает SPEAKER_RightSurround
384   Ветка Type::BackLeft
384     Возвращает SPEAKER_LeftBack
385   Ветка Type::BackRight
385     Возвращает SPEAKER_RightBack
386   Ветка default
387     Выходит из ближайшего цикла или switch — break;
389 Возвращает {}
```

<a id="sym-1552060"></a>

## WavFormatUtils::MixerChannelsToSpeakers

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 392 · function

```
bool WavFormatUtils::MixerChannelsToSpeakers(const TArray<EAudioMixerChannel::Type> & InChannels,TArray<EAudioSpeakers> & OutSpeakers)
```

AST · строки 392–405

```
394 Объявляет — bool bAllConverted = true;
395 Вызывает Algo::Transform(InChannels, OutSpeakers, [&bAllConverted](const EAudioMixerChannel::Type InChannel) -> EAudioSpeakers { if (TOptional<EAudioSpeakers> Speaker = MixerChannelToSpeaker(InChannel); Speaker.IsSet()) { return *Speaker; } bAllConverted = false; return SPEAKER_FrontLeft; // Failed to convert, so just use front left. })
404 Возвращает bAllConverted
```

<a id="sym-1552061"></a>

## WavFormatUtils::MixerChannelsToSpeakers::__anon827857450802

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 396 · function

```
EAudioSpeakers WavFormatUtils::MixerChannelsToSpeakers::__anon827857450802(const EAudioMixerChannel::Type InChannel)
```

Лямбда AST · строки 396–403

```
395 Захват лямбды — [&bAllConverted]
397 Если (TOptional<EAudioSpeakers> Speaker = MixerChannelToSpeaker(InChannel); Speaker.IsSet())
399   Возвращает *Speaker
401 Записывает в bAllConverted значение false
402 Возвращает SPEAKER_FrontLeft
```

<a id="sym-1552062"></a>

## WavFormatUtils::GetSurroundCookOrder

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 407 · function

```
TArray<FName> WavFormatUtils::GetSurroundCookOrder(const TArray<FName> & InChannelIds,const FString & WaveName)
```

AST · строки 407–469

```
410 Объявляет — static constexpr bool bUseLegacyCookInterleaveOrder = true;
411 Если (bUseLegacyCookInterleaveOrder)
414   Объявляет — TArray<EAudioMixerChannel::Type> RequiredChannels;
415   Объявляет — using namespace EAudioMixerChannel;
417   Выбор ветви — switch (InChannelIds.Num())
419     Ветка 4
421       Записывает в RequiredChannels значение { FrontLeft, FrontRight, BackLeft, BackRight }
422       Выходит из ближайшего цикла или switch — break;
424     Ветка 6
426       Записывает в RequiredChannels значение { FrontLeft, FrontRight, FrontCenter, LowFrequency, BackLeft, BackRight }
427       Выходит из ближайшего цикла или switch — break;
429     Ветка 8
431       Записывает в RequiredChannels значение { FrontLeft, FrontRight, FrontCenter, LowFrequency, BackLeft, BackRight, SideLeft, SideRight }
432       Выходит из ближайшего цикла или switch — break;
434     Ветка default
436       Вызывает checkNoEntry()
437       Выходит из ближайшего цикла или switch — break;
440   Объявляет — TArray<FName> LegacyOrder;
441   Объявляет — TArray<FName> Missing;
442   Перебор — for (const Type i : RequiredChannels)
444     Объявляет — const FName Id = ToName(i);
445     Если (InChannelIds.Contains(Id))
447       Вызывает LegacyOrder.Add(Id)
449     Иначе
451       Вызывает Missing.Add(Id)
456   Если (Missing.Num() > 0)
458     Объявляет — const FString MissingList = FString::JoinBy(Missing, TEXT(", "), [](const FName i) { return i.ToString(); } );
459     Объявляет — const FString ContainsList = FString::JoinBy(InChannelIds, TEXT(", "), [](const FName i) { return i.ToString(); } );
460     Вызывает UE_LOGF(LogSignalProcessing, Warning, "Legacy Channel Order for [%d] channels requires [%ls] but got [%ls], Wave=%ls", InChannelIds.Num(), *MissingList, *ContainsList, *WaveName )
464   Возвращает LegacyOrder
468 Возвращает InChannelIds
```

<a id="sym-1552063"></a>

## WavFormatUtils::GetSurroundCookOrder::__anon827857450902

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 458 · function

```
WavFormatUtils::GetSurroundCookOrder::__anon827857450902(const FName i)
```

Лямбда AST · строки 458–458

```
458 Захват лямбды — []
458 Возвращает i.ToString()
```

<a id="sym-1552064"></a>

## WavFormatUtils::GetSurroundCookOrder::__anon827857450a02

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 459 · function

```
WavFormatUtils::GetSurroundCookOrder::__anon827857450a02(const FName i)
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — []
459 Возвращает i.ToString()
```

<a id="sym-1552065"></a>

## WavFormatUtils::LexToString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 489 · function

```
const TCHAR * WavFormatUtils::LexToString(const EAudioSpeakers Speaker)
```

AST · строки 489–504

```
491 Выбор ветви — switch (Speaker)
493   Вызывает CASE_TO_STRING(SPEAKER_FrontLeft)
494   Вызывает CASE_TO_STRING(SPEAKER_FrontRight)
495   Вызывает CASE_TO_STRING(SPEAKER_FrontCenter)
496   Вызывает CASE_TO_STRING(SPEAKER_LowFrequency)
497   Вызывает CASE_TO_STRING(SPEAKER_LeftSurround)
498   Вызывает CASE_TO_STRING(SPEAKER_RightSurround)
499   Вызывает CASE_TO_STRING(SPEAKER_LeftBack)
500   Вызывает CASE_TO_STRING(SPEAKER_RightBack)
501   Вызывает CASE_TO_STRING(SPEAKER_Count)
502   Ветка default
502     Возвращает TEXT("Unknown EAudioSpeakers")
```

<a id="sym-1552066"></a>

## WavFormatUtils::LexToShortString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 506 · function

```
const TCHAR * WavFormatUtils::LexToShortString(const EAudioSpeakers InSpeaker)
```

AST · строки 506–522

```
508 Объявляет — static const TCHAR* Names[SPEAKER_Count] = { TEXT("FL"), // SPEAKER_FrontLeft TEXT("FR"), // SPEAKER_FrontRight TEXT("FC"), // SPEAKER_FrontCenter TEXT("LFE"), // SPEAKER_LowFrequency TEXT("SL"), // SPEAKER_LeftSurround TEXT("SR"), // SPEAKER_RightSurround TEXT("BL"), // SPEAKER_LeftBack TEXT("BR"), // SPEAKER_RightBack };
519 Операция — static_assert (SPEAKER_Count == 8);
520 Вызывает check(InSpeaker >= 0 && InSpeaker < SPEAKER_Count)
521 Возвращает Names[InSpeaker]
```

<a id="sym-1552067"></a>

## WavFormatUtils::MakePrettyString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 524 · function

```
FString WavFormatUtils::MakePrettyString(const TArray<EAudioSpeakers> & InSpeakers)
```

AST · строки 524–530

```
526 Возвращает FString::JoinBy(InSpeakers, TEXT(", "), [](const EAudioSpeakers i) -> FString { return LexToString(i); })
```

<a id="sym-1552068"></a>

## WavFormatUtils::MakePrettyString::__anon827857450b02

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 527 · function

```
FString WavFormatUtils::MakePrettyString::__anon827857450b02(const EAudioSpeakers i)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — []
528 Возвращает LexToString(i)
```

<a id="sym-1552069"></a>

## WavFormatUtils::MakePrettyShortString

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 532 · function

```
FString WavFormatUtils::MakePrettyShortString(const TArray<EAudioSpeakers> & InSpeakers)
```

AST · строки 532–538

```
534 Возвращает FString::JoinBy(InSpeakers, TEXT(", "), [](const EAudioSpeakers i) -> FString { return LexToShortString(i); })
```

<a id="sym-1552070"></a>

## WavFormatUtils::MakePrettyShortString::__anon827857450c02

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 535 · function

```
FString WavFormatUtils::MakePrettyShortString::__anon827857450c02(const EAudioSpeakers i)
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — []
536 Возвращает LexToShortString(i)
```

<a id="sym-1552071"></a>

## WavFormatUtils::ChannelMaskToSpeakers

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 540 · function

```
TArray<EAudioSpeakers> WavFormatUtils::ChannelMaskToSpeakers(const uint32 InChannelMask)
```

AST · строки 540–568

```
542 Объявляет — TArray<EAudioSpeakers> Speakers;
543 Объявляет — uint32 Mask = InChannelMask;
544 Перебор — for (const FWaveBitMaskToSpeaker& i : Lookup)
546   Если (i.Bit & Mask)
548     Вызывает Speakers.Add(i.Speaker)
550   Обновляет Mask операцией &= с ~i.Bit
553 Если (Mask != 0)
555   Объявляет — TArray<uint32> MissingSpeakers;
556   Цикл — for (int32 i=0; i < 32; ++i)
558     Если (1<<i & Mask)
560       Вызывает MissingSpeakers.Add(1<<i)
563   Объявляет — const FString MissingSpeakersMsg = FString::JoinBy(MissingSpeakers, TEXT(","), [](const int32 i) -> FString { return LexToStringWavChannelMask(i); });
564   Вызывает UE_LOGF(LogSignalProcessing, Warning, "Failed to map all speakers: RemainingMask=0x%x, SpeakerIDs=%ls", Mask, *MissingSpeakersMsg)
567 Возвращает Speakers
```

<a id="sym-1552072"></a>

## WavFormatUtils::ChannelMaskToSpeakers::__anon827857450d02

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 563 · function

```
FString WavFormatUtils::ChannelMaskToSpeakers::__anon827857450d02(const int32 i)
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — []
563 Возвращает LexToStringWavChannelMask(i)
```

<a id="sym-1552073"></a>

## WavFormatUtils::SpeakersToChannelMask

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 569 · function

```
uint32 WavFormatUtils::SpeakersToChannelMask(const TArray<EAudioSpeakers> & InSpeakers)
```

AST · строки 569–589

```
571 Объявляет — uint32 Mask = 0;
572 Объявляет — TArray<EAudioSpeakers> Speakers;
573 Объявляет — TArrayView<const FWaveBitMaskToSpeaker> AV = MakeArrayView(Lookup);
574 Перебор — for (const EAudioSpeakers i : InSpeakers)
576   Если (const FWaveBitMaskToSpeaker* Found = AV.FindByPredicate([&i](const FWaveBitMaskToSpeaker& j) -> bool { return j.Speaker == i; }))
581     Обновляет Mask операцией |= с Found->Bit
583   Иначе
585     Вызывает UE_LOGF(LogSignalProcessing, Warning, "Failed to map speaker: %ls", LexToString(i))
588 Возвращает Mask
```

<a id="sym-1552074"></a>

## WavFormatUtils::SpeakersToChannelMask::__anon827857450e02

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 577 · function

```
bool WavFormatUtils::SpeakersToChannelMask::__anon827857450e02(const FWaveBitMaskToSpeaker& j)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [&i]
578 Возвращает j.Speaker == i
```

<a id="sym-1552075"></a>

## WavFormatUtils::SpeakersToMixerChannels

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 591 · function

```
TArray<EAudioMixerChannel::Type> WavFormatUtils::SpeakersToMixerChannels(const TArray<EAudioSpeakers> & InSpeakers)
```

AST · строки 591–603

```
593 Объявляет — TArray<EAudioMixerChannel::Type> Channels;
594 Объявляет — const TArrayView<const FWaveBitMaskToSpeaker> Table = MakeArrayView(Lookup);
595 Перебор — for (const EAudioSpeakers i : InSpeakers)
597   Если (const FWaveBitMaskToSpeaker* Found = Table.FindByPredicate([&i](const FWaveBitMaskToSpeaker& j) -> bool { return j.Speaker == i; }))
599     Вызывает Channels.Add(ChannelMaskToMixerChannel(Found->Bit))
602 Возвращает Channels
```

<a id="sym-1552076"></a>

## WavFormatUtils::SpeakersToMixerChannels::__anon827857450f02

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 597 · function

```
bool WavFormatUtils::SpeakersToMixerChannels::__anon827857450f02(const FWaveBitMaskToSpeaker& j)
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — [&i]
597 Возвращает j.Speaker == i
```

<a id="sym-1552077"></a>

## WavFormatUtils::NumChannelsToSpeakers

Source/Runtime/SignalProcessing/Private/WavFormatUtils.cpp, строка 604 · function

```
TOptional<TArray<EAudioSpeakers>> WavFormatUtils::NumChannelsToSpeakers(const int32 InNumChannels)
```

AST · строки 604–613

```
606 Если (TOptional<uint32> Mask = NumChannelsToCommonChannelMask(InNumChannels))
608   Возвращает ChannelMaskToSpeakers(*Mask)
612 Возвращает {}
```

<a id="sym-1552078"></a>

## Audio::FWaveShaper::FWaveShaper

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 8 · function

```
Audio::FWaveShaper::FWaveShaper()
```

AST · строки 8–16

```
9 Инициализирует — : Amount(1.0f) , OutputGain(1.0f) , Bias(0.f) , Type(EWaveShaperType::ATan) , OneOverAtanAmount(1.f / (FMath::Atan(Amount))) , OneOverTanhAmount(1.f / Audio::FastTanh(Amount))
15 Пустое тело функции.
```

<a id="sym-1552079"></a>

## Audio::FWaveShaper::~FWaveShaper

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 18 · function

```
Audio::FWaveShaper::~FWaveShaper()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1552080"></a>

## Audio::FWaveShaper::Init

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 22 · function

```
void Audio::FWaveShaper::Init(const float InSampleRate)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1552081"></a>

## Audio::FWaveShaper::SetAmount

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 26 · function

```
void Audio::FWaveShaper::SetAmount(const float InAmount)
```

AST · строки 26–31

```
28 Записывает в Amount значение FMath::Max(InAmount, 1.f)
29 Записывает в OneOverAtanAmount значение 1.f / FMath::Atan(Amount)
30 Записывает в OneOverTanhAmount значение 1.f / Audio::FastTanh(Amount)
```

<a id="sym-1552082"></a>

## Audio::FWaveShaper::SetBias

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 33 · function

```
void Audio::FWaveShaper::SetBias(const float InBias)
```

AST · строки 33–36

```
35 Записывает в Bias значение FMath::Clamp(InBias, -1.f, 1.f)
```

<a id="sym-1552083"></a>

## Audio::FWaveShaper::SetOutputGainDb

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 38 · function

```
void Audio::FWaveShaper::SetOutputGainDb(const float InGainDb)
```

AST · строки 38–41

```
40 Записывает в OutputGain значение Audio::ConvertToLinear(InGainDb)
```

<a id="sym-1552084"></a>

## Audio::FWaveShaper::SetOutputGainLinear

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 43 · function

```
void Audio::FWaveShaper::SetOutputGainLinear(const float InGainLinear)
```

Выполняет присваивание OutputGain из InGainLinear. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в OutputGain значение InGainLinear
```

<a id="sym-1552085"></a>

## Audio::FWaveShaper::SetType

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 48 · function

```
void Audio::FWaveShaper::SetType(const EWaveShaperType InType)
```

Выполняет присваивание Type из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в Type значение InType
```

<a id="sym-1552086"></a>

## Audio::FWaveShaper::ProcessAudio

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 53 · function

```
void Audio::FWaveShaper::ProcessAudio(const float InSample,float & OutSample)
```

AST · строки 53–56

```
55 Записывает в OutSample значение OutputGain * FMath::Atan((InSample + Bias) * Amount) * OneOverAtanAmount
```

<a id="sym-1552087"></a>

## Audio::FWaveShaper::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 58 · function

```
void Audio::FWaveShaper::ProcessAudioBuffer(const float * InBuffer,float * OutBuffer,int32 NumFrames)
```

AST · строки 58–79

```
60 Выбор ветви — switch (Type)
62   Ветка EWaveShaperType::ATan
63     Вызывает ProcessATan(InBuffer, OutBuffer, NumFrames)
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EWaveShaperType::Cubic
66     Вызывает ProcessCubic(InBuffer, OutBuffer, NumFrames)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка EWaveShaperType::Sin
69     Вызывает ProcessSin(InBuffer, OutBuffer, NumFrames)
70     Выходит из ближайшего цикла или switch — break;
71   Ветка EWaveShaperType::HardClip
72     Вызывает ProcessHardClip(InBuffer, OutBuffer, NumFrames)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EWaveShaperType::Tanh
75   Ветка default
76     Вызывает ProcessTanh(InBuffer, OutBuffer, NumFrames)
77     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1552088"></a>

## Audio::FWaveShaper::ProcessHardClip

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 81 · function

```
void Audio::FWaveShaper::ProcessHardClip(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

AST · строки 81–87

```
83 Цикл — for (int32 Sample = 0; Sample < NumSamples; Sample++)
85   Записывает в OutBuffer[Sample] значение OutputGain * FMath::Clamp(Amount * (InBuffer[Sample] + Bias), -1.f, 1.f)
```

<a id="sym-1552089"></a>

## Audio::FWaveShaper::ProcessATan

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 89 · function

```
void Audio::FWaveShaper::ProcessATan(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

AST · строки 89–95

```
91 Цикл — for (int32 Sample = 0; Sample < NumSamples; Sample++)
93   Записывает в OutBuffer[Sample] значение OutputGain * FMath::Atan((InBuffer[Sample] + Bias) * Amount) * OneOverAtanAmount
```

<a id="sym-1552090"></a>

## Audio::FWaveShaper::ProcessCubic

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 97 · function

```
void Audio::FWaveShaper::ProcessCubic(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

AST · строки 97–118

```
99 Объявляет — static const float CubicMax = 2.f / 3.f;
100 Объявляет — static const float OneThird = 1.f / 3.f;
101 Объявляет — float InSampleCopy = 0.f;
103 Цикл — for (int32 Sample = 0; Sample < NumSamples; Sample++)
105   Записывает в InSampleCopy значение (InBuffer[Sample] + Bias) * Amount
107   Если (FMath::Abs(InSampleCopy) > 1.f)
109     Записывает в OutBuffer[Sample] значение FMath::Sign(InSampleCopy) * CubicMax
111   Иначе
113     Записывает в OutBuffer[Sample] значение InSampleCopy - (InSampleCopy * InSampleCopy * InSampleCopy * OneThird)
116   Обновляет OutBuffer[Sample] операцией *= с OutputGain
```

<a id="sym-1552091"></a>

## Audio::FWaveShaper::ProcessSin

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 120 · function

```
void Audio::FWaveShaper::ProcessSin(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

AST · строки 120–139

```
122 Объявляет — float InSampleCopy = 0.f;
124 Цикл — for (int32 Sample = 0; Sample < NumSamples; Sample++)
126   Записывает в InSampleCopy значение (InBuffer[Sample] + Bias) * Amount
128   Если (FMath::Abs(InSampleCopy) > HALF_PI)
130     Записывает в OutBuffer[Sample] значение FMath::Sign(InSampleCopy)
132   Иначе
134     Записывает в OutBuffer[Sample] значение Audio::FastSin3(InSampleCopy)
137   Обновляет OutBuffer[Sample] операцией *= с OutputGain
```

<a id="sym-1552092"></a>

## Audio::FWaveShaper::ProcessTanh

Source/Runtime/SignalProcessing/Private/WaveShaper.cpp, строка 141 · function

```
void Audio::FWaveShaper::ProcessTanh(const float * InBuffer,float * OutBuffer,int32 NumSamples)
```

AST · строки 141–147

```
143 Цикл — for (int32 Sample = 0; Sample < NumSamples; Sample++)
145   Записывает в OutBuffer[Sample] значение OutputGain * Audio::FastTanh((InBuffer[Sample] + Bias) * Amount) * OneOverTanhAmount
```

<a id="sym-1552093"></a>

## Audio::FWaveTableOsc::FWaveTableOsc

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 7 · function

```
Audio::FWaveTableOsc::FWaveTableOsc()
```

AST · строки 7–18

```
8 Инициализирует — : FrequencyHz(440.0f) , SampleRate(44100) , NormalPhaseReadIndex(0.0f) , QuadPhaseReadIndex(0.0f) , PhaseIncrement(0.0f) , OutputScale(1.0f) , OutputAdd(0.0f) , WaveTableType(EWaveTable::None)
17 Вызывает SetFrequencyHz(FrequencyHz)
```

<a id="sym-1552094"></a>

## Audio::FWaveTableOsc::~FWaveTableOsc

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 20 · function

```
Audio::FWaveTableOsc::~FWaveTableOsc()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1552095"></a>

## Audio::FWaveTableOsc::Init

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 24 · function

```
void Audio::FWaveTableOsc::Init(const float InSampleRate,const float InFrequencyHz)
```

AST · строки 24–31

```
26 Записывает в SampleRate значение InSampleRate
27 Записывает в FrequencyHz значение InFrequencyHz
29 Вызывает Reset()
30 Вызывает UpdateFrequency()
```

<a id="sym-1552096"></a>

## Audio::FWaveTableOsc::SetSampleRate

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 33 · function

```
void Audio::FWaveTableOsc::SetSampleRate(const float InSampleRate)
```

AST · строки 33–37

```
35 Записывает в SampleRate значение InSampleRate
36 Вызывает UpdateFrequency()
```

<a id="sym-1552097"></a>

## Audio::FWaveTableOsc::SetScaleAdd

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 39 · function

```
void Audio::FWaveTableOsc::SetScaleAdd(const float InScale,const float InAdd)
```

AST · строки 39–43

```
41 Записывает в OutputScale значение InScale
42 Записывает в OutputAdd значение InAdd
```

<a id="sym-1552098"></a>

## Audio::FWaveTableOsc::Reset

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 45 · function

```
void Audio::FWaveTableOsc::Reset()
```

AST · строки 45–52

```
48 Записывает в NormalPhaseReadIndex значение 0.0f
51 Записывает в QuadPhaseReadIndex значение 0.25f * WaveTableBuffer.Num()
```

<a id="sym-1552099"></a>

## Audio::FWaveTableOsc::SetFrequencyHz

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 55 · function

```
void Audio::FWaveTableOsc::SetFrequencyHz(const float InFrequencyHz)
```

AST · строки 55–59

```
57 Записывает в FrequencyHz значение InFrequencyHz
58 Вызывает UpdateFrequency()
```

<a id="sym-1552100"></a>

## Audio::FWaveTableOsc::UpdateFrequency

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 61 · function

```
void Audio::FWaveTableOsc::UpdateFrequency()
```

AST · строки 61–64

```
63 Записывает в PhaseIncrement значение (float)WaveTableBuffer.Num() * FrequencyHz / (float)SampleRate
```

<a id="sym-1552101"></a>

## Audio::FWaveTableOsc::GetTable

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 66 · function

```
TArray<float> & Audio::FWaveTableOsc::GetTable()
```

Границы Ctags · строки 66–69

```
68 Возвращает WaveTableBuffer
```

<a id="sym-1552102"></a>

## Audio::FWaveTableOsc::GetTable

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 71 · function

```
const TArray<float> & Audio::FWaveTableOsc::GetTable() const
```

Границы Ctags · строки 71–74

```
73 Возвращает WaveTableBuffer
```

<a id="sym-1552103"></a>

## Audio::FWaveTableOsc::Generate

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 76 · function

```
void Audio::FWaveTableOsc::Generate(float * OutputNormalPhase,float * OutputQuadPhase)
```

AST · строки 76–109

```
78 Объявляет — const int32 NormPhaseReadIndexPrev = (int32)NormalPhaseReadIndex;
79 Объявляет — const float Alpha = NormalPhaseReadIndex - NormPhaseReadIndexPrev;
81 Если (OutputNormalPhase)
83   Объявляет — const int32 NormPhaseReadIndexNext = (NormPhaseReadIndexPrev + 1) % WaveTableBuffer.Num();
84   Объявляет — const float NormalPhaseOutput = FMath::Lerp(WaveTableBuffer[NormPhaseReadIndexPrev], WaveTableBuffer[NormPhaseReadIndexNext], Alpha);
85   Записывает в *OutputNormalPhase значение NormalPhaseOutput * OutputScale + OutputAdd
88 Если (OutputQuadPhase)
90   Объявляет — const int32 QuadPhaseReadIndexPrev = (int32)QuadPhaseReadIndex;
91   Объявляет — const int32 QuadPhaseReadIndexNext = (QuadPhaseReadIndexPrev + 1) % WaveTableBuffer.Num();
93   Объявляет — float QuadPhaseOutput = FMath::Lerp(WaveTableBuffer[QuadPhaseReadIndexPrev], WaveTableBuffer[QuadPhaseReadIndexNext], Alpha);
94   Записывает в *OutputQuadPhase значение QuadPhaseOutput * OutputScale + OutputAdd
97 Обновляет NormalPhaseReadIndex операцией += с PhaseIncrement
98 Обновляет QuadPhaseReadIndex операцией += с PhaseIncrement
100 Цикл с условием — while (NormalPhaseReadIndex >= WaveTableBuffer.Num())
102   Обновляет NormalPhaseReadIndex операцией -= с WaveTableBuffer.Num()
105 Цикл с условием — while (QuadPhaseReadIndex >= WaveTableBuffer.Num())
107   Обновляет QuadPhaseReadIndex операцией -= с WaveTableBuffer.Num()
```

<a id="sym-1552104"></a>

## Audio::FWaveTableOsc::CreateWaveTable

Source/Runtime/SignalProcessing/Private/WaveTableOsc.cpp, строка 111 · function

```
TSharedPtr<FWaveTableOsc> Audio::FWaveTableOsc::CreateWaveTable(const EWaveTable::Type WaveTableType,const int32 WaveTableSize)
```

AST · строки 111–282

```
113 Если (WaveTableType == EWaveTable::None || WaveTableSize <= 0)
115   Возвращает nullptr
119 Объявляет — TSharedPtr<FWaveTableOsc> NewWaveTableOsc = TSharedPtr<FWaveTableOsc>(new FWaveTableOsc());
121 Вызывает NewWaveTableOsc->WaveTableBuffer.AddDefaulted(WaveTableSize)
122 Записывает в NewWaveTableOsc->WaveTableType значение WaveTableType
123 Вызывает NewWaveTableOsc->Reset()
125 Выбор ветви — switch (WaveTableType)
127   Ветка EWaveTable::SineWaveTable
129     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
131       Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение FMath::Sin(2.0f * PI * (float)i / WaveTableSize)
134     Выходит из ближайшего цикла или switch — break;
136   Ветка EWaveTable::SawWaveTable
138     Объявляет — const int32 HalfTableSize = WaveTableSize / 2;
139     Объявляет — const float Slope = 1.0f / HalfTableSize;
142     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
144       Если (i < HalfTableSize)
146         Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение Slope * i
148       Иначе
150         Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение Slope * (i - HalfTableSize - 1) - 1.0f
154     Выходит из ближайшего цикла или switch — break;
156   Ветка EWaveTable::TriangleWaveTable
158     Объявляет — const int32 QuarterTableSize = WaveTableSize / 4;
159     Объявляет — const int32 HalfTableSize = WaveTableSize / 2;
160     Объявляет — const int32 ThreeQuarterTableSize = 3 * WaveTableSize / 4;
161     Объявляет — const float SlopeUp = 1.0f / QuarterTableSize;
162     Объявляет — const float SlopeDown = -2.0f / HalfTableSize;
164     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
166       Если (i < QuarterTableSize)
168         Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение SlopeUp * i - 1.0f
170       Иначе
170         Если (i < ThreeQuarterTableSize)
172           Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение SlopeDown * (i - QuarterTableSize) + 1.0f
174         Иначе
176           Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение SlopeUp * (i - ThreeQuarterTableSize) - 1.0f
180     Выходит из ближайшего цикла или switch — break;
182   Ветка EWaveTable::SquareWaveTable
184     Объявляет — const int32 HalfTableSize = WaveTableSize / 2;
186     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
188       Если (i < HalfTableSize)
190         Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение 1.0f
192       Иначе
194         Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение -1.0f
198     Выходит из ближайшего цикла или switch — break;
200   Ветка EWaveTable::BandLimitedSawWaveTable
202     Объявляет — float MaxSample = 0.0f;
204     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
206       Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение 0.0f
207       Цикл — for (int32 g = 1; g <= 6; ++g)
209         Обновляет NewWaveTableOsc->WaveTableBuffer[i] операцией += с FMath::Pow(-1.0f, (float)(g + 1)) * (1.0f / g) * FMath::Sin(2.0f * PI * i * (float)g / WaveTableSize)
212       Если (NewWaveTableOsc->WaveTableBuffer[i] > MaxSample)
214         Записывает в MaxSample значение NewWaveTableOsc->WaveTableBuffer[i]
218     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
220       Обновляет NewWaveTableOsc->WaveTableBuffer[i] операцией /= с MaxSample
223     Выходит из ближайшего цикла или switch — break;
225   Ветка EWaveTable::BandLimitedTriangleWaveTable
227     Объявляет — float MaxSample = 0.0f;
229     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
231       Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение 0.0f
232       Цикл — for (int g = 1; g <= 6; ++g)
234         Обновляет NewWaveTableOsc->WaveTableBuffer[i] операцией += с FMath::Pow(-1.0f, (float)g) * (1.0f / FMath::Pow(2.0f * (float)g + 1.0f, 2.0f)) * FMath::Sin(2.0f * PI * (2.0f * (float)g + 1.0f) * i / WaveTableSize)
237       Если (NewWaveTableOsc->WaveTableBuffer[i] > MaxSample)
239         Записывает в MaxSample значение NewWaveTableOsc->WaveTableBuffer[i]
243     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
245       Обновляет NewWaveTableOsc->WaveTableBuffer[i] операцией /= с MaxSample
248     Выходит из ближайшего цикла или switch — break;
250   Ветка EWaveTable::BandLimitedSquareWaveTable
252     Объявляет — float MaxSample = 0.0f;
254     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
256       Записывает в NewWaveTableOsc->WaveTableBuffer[i] значение 0.0f
257       Цикл — for (int g = 1; g <= 6; ++g)
259         Обновляет NewWaveTableOsc->WaveTableBuffer[i] операцией += с (1.0f / g) * (float)FMath::Sin(2.0f * PI * i * (float)g / WaveTableSize)
262       Если (NewWaveTableOsc->WaveTableBuffer[i] > MaxSample)
264         Записывает в MaxSample значение NewWaveTableOsc->WaveTableBuffer[i]
268     Цикл — for (int32 i = 0; i < WaveTableSize; ++i)
270       Обновляет NewWaveTableOsc->WaveTableBuffer[i] операцией /= с MaxSample
273     Выходит из ближайшего цикла или switch — break;
275   Ветка EWaveTable::Custom
279     Выходит из ближайшего цикла или switch — break;
281 Возвращает NewWaveTableOsc
```

<a id="sym-1552105"></a>

## Audio::FCheckedAudioBuffer::SetName

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 21 · function

```
void Audio::FCheckedAudioBuffer::SetName(const FString & InName)
```

Выполняет присваивание DescriptiveName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в DescriptiveName значение InName
```

<a id="sym-1552106"></a>

## Audio::FCheckedAudioBuffer::SetCheckBehavior

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 22 · function

```
void Audio::FCheckedAudioBuffer::SetCheckBehavior(const ECheckBehavior InBehavior)
```

Выполняет присваивание Behavior из InBehavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в Behavior значение InBehavior
```

<a id="sym-1552107"></a>

## Audio::FCheckedAudioBuffer::SetCheckFlags

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 23 · function

```
void Audio::FCheckedAudioBuffer::SetCheckFlags(const ECheckBufferFlags InCheckFlags)
```

Выполняет присваивание CheckFlags из InCheckFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в CheckFlags значение InCheckFlags
```

<a id="sym-1552108"></a>

## Audio::FCheckedAudioBuffer::operator FAlignedFloatBuffer&

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 26 · function

```
Audio::FCheckedAudioBuffer::operator FAlignedFloatBuffer&()
```

Возвращает результат GetBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает GetBuffer()
```

<a id="sym-1552109"></a>

## Audio::FCheckedAudioBuffer::operator TArrayView<float>

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 27 · function

```
Audio::FCheckedAudioBuffer::operator TArrayView<float>()
```

Границы Ctags · строки 27–27

```
27 Возвращает MakeArrayView(GetBuffer())
```

<a id="sym-1552110"></a>

## Audio::FCheckedAudioBuffer::operator TArrayView<const float>

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 28 · function

```
Audio::FCheckedAudioBuffer::operator TArrayView<const float>() const
```

Границы Ctags · строки 28–28

```
28 Возвращает MakeArrayView(GetBuffer())
```

<a id="sym-1552111"></a>

## Audio::FCheckedAudioBuffer::operator const FAlignedFloatBuffer&

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 29 · function

```
Audio::FCheckedAudioBuffer::operator const FAlignedFloatBuffer&() const
```

Возвращает результат GetBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает GetBuffer()
```

<a id="sym-1552112"></a>

## Audio::FCheckedAudioBuffer::operator =

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 30 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::operator =(const FAlignedFloatBuffer & InOther)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550703)

<a id="sym-1552113"></a>

## Audio::FCheckedAudioBuffer::operator &

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 31 · function

```
const FAlignedFloatBuffer * Audio::FCheckedAudioBuffer::operator &() const
```

AST · строки 31–31

```
31 Возвращает &GetBuffer()
```

<a id="sym-1552114"></a>

## Audio::FCheckedAudioBuffer::operator &

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 32 · function

```
FAlignedFloatBuffer * Audio::FCheckedAudioBuffer::operator &()
```

AST · строки 32–32

```
32 Возвращает &GetBuffer()
```

<a id="sym-1552115"></a>

## Audio::FCheckedAudioBuffer::Num

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 34 · prototype

```
UE_API int32 Audio::FCheckedAudioBuffer::Num() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550705)

<a id="sym-1552116"></a>

## Audio::FCheckedAudioBuffer::Reserve

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 35 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::Reserve(const int32 InSize)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550706)

<a id="sym-1552117"></a>

## Audio::FCheckedAudioBuffer::Reset

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 36 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::Reset(const int32 InSize=0)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550707)

<a id="sym-1552118"></a>

## Audio::FCheckedAudioBuffer::AddZeroed

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 37 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::AddZeroed(const int32 InSize)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550708)

<a id="sym-1552119"></a>

## Audio::FCheckedAudioBuffer::SetNumZeroed

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 38 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::SetNumZeroed(const int32 InSize)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550709)

<a id="sym-1552120"></a>

## Audio::FCheckedAudioBuffer::SetNumUninitialized

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 39 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::SetNumUninitialized(const int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550710)

<a id="sym-1552121"></a>

## Audio::FCheckedAudioBuffer::GetBuffer

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 42 · prototype

```
UE_API const FAlignedFloatBuffer & Audio::FCheckedAudioBuffer::GetBuffer() const
```

Комментарий исходника

```
Const.
```

<a id="sym-1552122"></a>

## Audio::FCheckedAudioBuffer::GetBuffer

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 45 · prototype

```
UE_API FAlignedFloatBuffer & Audio::FCheckedAudioBuffer::GetBuffer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550711)

Комментарий исходника

```
Non-const.
```

<a id="sym-1552123"></a>

## Audio::FCheckedAudioBuffer::GetData

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 46 · prototype

```
UE_API float * Audio::FCheckedAudioBuffer::GetData()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550704)

<a id="sym-1552124"></a>

## Audio::FCheckedAudioBuffer::Append

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 48 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::Append(const FAlignedFloatBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550715)

<a id="sym-1552125"></a>

## Audio::FCheckedAudioBuffer::Append

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 49 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::Append(TArrayView<const float> InView)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550714)

<a id="sym-1552126"></a>

## Audio::FCheckedAudioBuffer::Append

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 50 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::Append(const FCheckedAudioBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550713)

<a id="sym-1552127"></a>

## Audio::FCheckedAudioBuffer::DoCheck

Source/Runtime/SignalProcessing/Public/CheckedAudioBuffer.h, строка 52 · prototype

```
UE_API void Audio::FCheckedAudioBuffer::DoCheck(TArrayView<const float> InBuffer) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550716)

<a id="sym-1552128"></a>

## Audio::FAlignedBlockBuffer::FAlignedBlockBuffer

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 19 · prototype

```
Audio::FAlignedBlockBuffer::FAlignedBlockBuffer(int32 InSampleCapacity=8192,int32 InMaxNumInspectSamples=1024,uint32 InByteAlignment=AUDIO_SIMD_BYTE_ALIGNMENT,uint32 InAllocByteAlignment=AUDIO_BUFFER_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550481)

Комментарий исходника

```
Constructor
```

<a id="sym-1552129"></a>

## Audio::FAlignedBlockBuffer::~FAlignedBlockBuffer

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 22 · prototype

```
Audio::FAlignedBlockBuffer::~FAlignedBlockBuffer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550482)

Комментарий исходника

```
Destructor
```

<a id="sym-1552130"></a>

## Audio::FAlignedBlockBuffer::GetSampleCapacity

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 25 · prototype

```
int32 Audio::FAlignedBlockBuffer::GetSampleCapacity() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550483)

Комментарий исходника

```
Maximum size of buffer
```

<a id="sym-1552131"></a>

## Audio::FAlignedBlockBuffer::GetNumAvailable

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 28 · prototype

```
int32 Audio::FAlignedBlockBuffer::GetNumAvailable() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550484)

Комментарий исходника

```
Amount of samples left over in buffer
```

<a id="sym-1552132"></a>

## Audio::FAlignedBlockBuffer::AddZeros

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 31 · prototype

```
void Audio::FAlignedBlockBuffer::AddZeros(int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550486)

Комментарий исходника

```
Add zeros to the buffer
```

<a id="sym-1552133"></a>

## Audio::FAlignedBlockBuffer::AddSamples

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 34 · prototype

```
void Audio::FAlignedBlockBuffer::AddSamples(const float * InSamples,int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550487)

Комментарий исходника

```
Add samples to the buffer.
```

<a id="sym-1552134"></a>

## Audio::FAlignedBlockBuffer::RemoveSamples

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 37 · prototype

```
void Audio::FAlignedBlockBuffer::RemoveSamples(int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550488)

Комментарий исходника

```
Remove samples from the buffer
```

<a id="sym-1552135"></a>

## Audio::FAlignedBlockBuffer::ClearSamples

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 40 · prototype

```
void Audio::FAlignedBlockBuffer::ClearSamples()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550490)

Комментарий исходника

```
Clear entire buffer
```

<a id="sym-1552136"></a>

## Audio::FAlignedBlockBuffer::InspectSamples

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 45 · prototype

```
const float * Audio::FAlignedBlockBuffer::InspectSamples(int32 InNum,int32 InOffset=0)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550489)

Комментарий исходника

```
Inspect samples in the buffer. Returned samples abide by the memory alignment specified during construction.
Warning: Not thread safe. The returned pointer is only valid as long as this object exists
and before any mutating operations are made to this object.
```

<a id="sym-1552137"></a>

## Audio::FAlignedBlockBuffer::GetMaxNumInspectSamples

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 48 · prototype

```
int32 Audio::FAlignedBlockBuffer::GetMaxNumInspectSamples() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550491)

Комментарий исходника

```
Maximum number of elements that can be inspected
```

<a id="sym-1552138"></a>

## Audio::FAlignedBlockBuffer::SetMaxNumInspectSamples

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 53 · prototype

```
void Audio::FAlignedBlockBuffer::SetMaxNumInspectSamples(int32 InMax)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550492)

Комментарий исходника

```
Set the maximum number of elements that can be inspected
```

<a id="sym-1552139"></a>

## Audio::FAlignedBlockBuffer::AllocateAlignedFloatArray

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 55 · prototype

```
float * Audio::FAlignedBlockBuffer::AllocateAlignedFloatArray(int32 InNum) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550493)

<a id="sym-1552140"></a>

## Audio::FAlignedBlockBuffer::FreeFloatArray

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 56 · prototype

```
void Audio::FAlignedBlockBuffer::FreeFloatArray(float * & Array) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550494)

<a id="sym-1552141"></a>

## Audio::FAlignedBlockBuffer::ZeroFloatArray

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 57 · prototype

```
void Audio::FAlignedBlockBuffer::ZeroFloatArray(float * InArray,int32 InNum) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550495)

<a id="sym-1552142"></a>

## Audio::FAlignedBlockBuffer::CopyFloatArray

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 58 · prototype

```
void Audio::FAlignedBlockBuffer::CopyFloatArray(float * ToArray,const float * FromArray,int32 InNum) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550496)

<a id="sym-1552143"></a>

## Audio::FAlignedBlockBuffer::CheckNumAndIncrementWriteCount

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 62 · prototype

```
int32 Audio::FAlignedBlockBuffer::CheckNumAndIncrementWriteCount(int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550485)

<a id="sym-1552144"></a>

## Audio::FAlignedBlockBuffer::operator =

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 65 · prototype

```
FAlignedBlockBuffer & Audio::FAlignedBlockBuffer::operator =(const FAlignedBlockBuffer & rhs)
```

Комментарий исходника

```
Hide copy and assignment operators
```

<a id="sym-1552145"></a>

## Audio::FAlignedBlockBuffer::FAlignedBlockBuffer

Source/Runtime/SignalProcessing/Public/DSP/AlignedBlockBuffer.h, строка 66 · prototype

```
Audio::FAlignedBlockBuffer::FAlignedBlockBuffer(const FAlignedBlockBuffer & CopyBuff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1552146"></a>

## Audio::FDelayAPF::FDelayAPF

Source/Runtime/SignalProcessing/Public/DSP/AllPassFilter.h, строка 16 · prototype

```
Audio::FDelayAPF::FDelayAPF()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550497)

Комментарий исходника

```
Constructor
```

<a id="sym-1552147"></a>

## Audio::FDelayAPF::~FDelayAPF

Source/Runtime/SignalProcessing/Public/DSP/AllPassFilter.h, строка 19 · prototype

```
Audio::FDelayAPF::~FDelayAPF()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550498)

Комментарий исходника

```
Destructor
```

<a id="sym-1552148"></a>

## Audio::FDelayAPF::SetG

Source/Runtime/SignalProcessing/Public/DSP/AllPassFilter.h, строка 22 · function

```
void Audio::FDelayAPF::SetG(float InG)
```

Выполняет присваивание G из InG. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в G значение InG
```

<a id="sym-1552149"></a>

## Audio::FDelayAPF::ProcessAudioSample

Source/Runtime/SignalProcessing/Public/DSP/AllPassFilter.h, строка 25 · prototype

```
float Audio::FDelayAPF::ProcessAudioSample(const float pInput)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550499)

Комментарий исходника

```
overrides
```

<a id="sym-1552150"></a>

## Audio::FAllPassFractionalDelay::FAllPassFractionalDelay

Source/Runtime/SignalProcessing/Public/DSP/AllPassFractionalDelay.h, строка 17 · prototype

```
Audio::FAllPassFractionalDelay::FAllPassFractionalDelay(int32 InMaxDelay,int32 InNumInternalBufferSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550500)

Комментарий исходника

```
InMaxDelay sets the maximum allowable delay that this object can support. The minimum delay is 0.5
InNumInternalBufferSamples sets the maximum block processing size.
```

<a id="sym-1552151"></a>

## Audio::FAllPassFractionalDelay::~FAllPassFractionalDelay

Source/Runtime/SignalProcessing/Public/DSP/AllPassFractionalDelay.h, строка 19 · prototype

```
Audio::FAllPassFractionalDelay::~FAllPassFractionalDelay()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550501)

<a id="sym-1552152"></a>

## Audio::FAllPassFractionalDelay::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/AllPassFractionalDelay.h, строка 23 · prototype

```
void Audio::FAllPassFractionalDelay::ProcessAudio(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InDelays,FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550503)

Комментарий исходника

```
Apply delay to InSamples. Fill OutSamples with data from the delay line at a delay of InDelay.
InDelay must be equal length to InSamples.
```

<a id="sym-1552153"></a>

## Audio::FAllPassFractionalDelay::Reset

Source/Runtime/SignalProcessing/Public/DSP/AllPassFractionalDelay.h, строка 26 · prototype

```
void Audio::FAllPassFractionalDelay::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550502)

Комментарий исходника

```
Set all values in internal delay line to zero.
```

<a id="sym-1552154"></a>

## Audio::FAllPassFractionalDelay::ProcessAudioBlock

Source/Runtime/SignalProcessing/Public/DSP/AllPassFractionalDelay.h, строка 29 · prototype

```
void Audio::FAllPassFractionalDelay::ProcessAudioBlock(const float * InSamples,const float * InDelays,const int32 InNum,float * OutSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550504)

<a id="sym-1552155"></a>

## Audio::EncodeMonoAmbisonicMixIn

Source/Runtime/SignalProcessing/Public/DSP/Ambisonics.h, строка 9 · prototype

```
void Audio::EncodeMonoAmbisonicMixIn(TArrayView<const float> Src,TArrayView<float * > Dst,TArrayView<const float> AmbisonicGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550505)

<a id="sym-1552156"></a>

## Audio::DecodeMonoAmbisonicMixIn

Source/Runtime/SignalProcessing/Public/DSP/Ambisonics.h, строка 10 · prototype

```
void Audio::DecodeMonoAmbisonicMixIn(TArrayView<const float * > Src,TArrayView<float> Dst,TArrayView<const float> AmbisonicGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550506)

<a id="sym-1552157"></a>

## Audio::FWetDry::FWetDry

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 18 · function

```
Audio::FWetDry::FWetDry(float InWetLevel=1.0f,float InDryLevel=0.0f)
```

AST · строки 18–22

```
19 Инициализирует — : WetLevel(InWetLevel) , DryLevel(InDryLevel)
21 Пустое тело функции.
```

<a id="sym-1552158"></a>

## Audio::FAmp::FAmp

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 29 · prototype

```
Audio::FAmp::FAmp()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550507)

<a id="sym-1552159"></a>

## Audio::FAmp::~FAmp

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 30 · prototype

```
Audio::FAmp::~FAmp()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550508)

<a id="sym-1552160"></a>

## Audio::FAmp::Init

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 33 · prototype

```
void Audio::FAmp::Init(const int32 InVoiceId=INDEX_NONE,FModulationMatrix * ModMatrix=nullptr)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550509)

Комментарий исходника

```
Initializes the amp with the mod matrix
```

<a id="sym-1552161"></a>

## Audio::FAmp::SetGainDb

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 36 · prototype

```
void Audio::FAmp::SetGainDb(const float InGainDB)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550510)

Комментарий исходника

```
Sets the direct gain in decibel
```

<a id="sym-1552162"></a>

## Audio::FAmp::SetGainModDb

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 39 · prototype

```
void Audio::FAmp::SetGainModDb(const float InGainModDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550511)

Комментарий исходника

```
Sets the gain modulation in decibel
```

<a id="sym-1552163"></a>

## Audio::FAmp::SetGain

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 42 · prototype

```
void Audio::FAmp::SetGain(const float InGainLinear)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550512)

Комментарий исходника

```
Sets the direct gain in linear
```

<a id="sym-1552164"></a>

## Audio::FAmp::SetGainMod

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 45 · prototype

```
void Audio::FAmp::SetGainMod(const float InBipolarGainModLinear)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550513)

Комментарий исходника

```
Sets the gain modulation in linear. Expects modulation value to be bipolar (for AM synth, etc)
```

<a id="sym-1552165"></a>

## Audio::FAmp::SetGainEnv

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 48 · prototype

```
void Audio::FAmp::SetGainEnv(const float InGainEnv)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550514)

Комментарий исходника

```
Sets the gain based on an envelope value
```

<a id="sym-1552166"></a>

## Audio::FAmp::SetGainEnvDb

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 51 · prototype

```
void Audio::FAmp::SetGainEnvDb(const float InGainEnvDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550515)

Комментарий исходника

```
Sets the gain based on an envelope value
```

<a id="sym-1552167"></a>

## Audio::FAmp::SetGainRange

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 54 · prototype

```
void Audio::FAmp::SetGainRange(const float InMin,const float InMax)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550516)

Комментарий исходника

```
Change the allowed range of the gain output
```

<a id="sym-1552168"></a>

## Audio::FAmp::SetVelocity

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 57 · prototype

```
void Audio::FAmp::SetVelocity(const float InVelocity)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550517)

Комментарий исходника

```
Sets the gain using a midi velocity value
```

<a id="sym-1552169"></a>

## Audio::FAmp::SetPan

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 60 · prototype

```
void Audio::FAmp::SetPan(const float InPan)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550518)

Комментарий исходника

```
Sets the pan
```

<a id="sym-1552170"></a>

## Audio::FAmp::SetPanModulator

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 63 · prototype

```
void Audio::FAmp::SetPanModulator(const float InPanMod)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550519)

Комментарий исходника

```
Sets the pan modulator
```

<a id="sym-1552171"></a>

## Audio::FAmp::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 66 · prototype

```
void Audio::FAmp::ProcessAudio(const float LeftIn,float * LeftOutput,float * RightOutput)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550522)

Комментарий исходника

```
Takes mono input and generates stereo output
```

<a id="sym-1552172"></a>

## Audio::FAmp::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 69 · prototype

```
void Audio::FAmp::ProcessAudio(const float LeftIn,const float RightIn,float * LeftOutput,float * RightOutput)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550523)

Комментарий исходника

```
Takes stereo input and generates stereo output
```

<a id="sym-1552173"></a>

## Audio::FAmp::Generate

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 72 · prototype

```
void Audio::FAmp::Generate(float & OutGainLeft,float & OutGainRight)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550521)

Комментарий исходника

```
Generates a new gain value for left and right outputs.
```

<a id="sym-1552174"></a>

## Audio::FAmp::Reset

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 74 · prototype

```
void Audio::FAmp::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550524)

<a id="sym-1552175"></a>

## Audio::FAmp::Update

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 77 · prototype

```
void Audio::FAmp::Update()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550520)

Комментарий исходника

```
Updates the final output left and right gain based on current settings
```

<a id="sym-1552176"></a>

## Audio::FAmp::GetModDestGainScale

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 79 · function

```
const FPatchDestination Audio::FAmp::GetModDestGainScale() const
```

AST · строки 79–79

```
79 Возвращает GainScaleDest
```

<a id="sym-1552177"></a>

## Audio::FAmp::GetModDestGainEnv

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 80 · function

```
const FPatchDestination Audio::FAmp::GetModDestGainEnv() const
```

AST · строки 80–80

```
80 Возвращает GainEnvDest
```

<a id="sym-1552178"></a>

## Audio::FAmp::GetModDestPan

Source/Runtime/SignalProcessing/Public/DSP/Amp.h, строка 81 · function

```
const FPatchDestination Audio::FAmp::GetModDestPan() const
```

AST · строки 81–81

```
81 Возвращает GainPanDest
```

<a id="sym-1552179"></a>

## Audio::FAudioBufferDistanceAttenuationSettings::FAudioBufferDistanceAttenuationSettings

Source/Runtime/SignalProcessing/Public/DSP/AudioBufferDistanceAttenuation.h, строка 14 · prototype

```
Audio::FAudioBufferDistanceAttenuationSettings::FAudioBufferDistanceAttenuationSettings()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552180"></a>

## Audio::FAudioBufferDistanceAttenuationSettings::~FAudioBufferDistanceAttenuationSettings

Source/Runtime/SignalProcessing/Public/DSP/AudioBufferDistanceAttenuation.h, строка 15 · prototype

```
Audio::FAudioBufferDistanceAttenuationSettings::~FAudioBufferDistanceAttenuationSettings()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552181"></a>

## Audio::DistanceAttenuationProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/AudioBufferDistanceAttenuation.h, строка 35 · prototype

```
void Audio::DistanceAttenuationProcessAudio(TArrayView<int16> & InOutBuffer,uint32 InNumChannels,float InDistance,const FAudioBufferDistanceAttenuationSettings & InSettings,float & InOutAttenuation)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550526)

Комментарий исходника

```
Processes the audio buffer with the given distance attenuation
InOutAudioFrames - The audio buffer to attenuate. Note there is a function override for int16 and float formats.
InFrameCount - The number of frames of audio in the buffer
InNumChannels - The number of channels of audio in the buffer
InDistance - The current distance to use to compute the attenuation
InSettings - The settings to use to compute the attenuation
InOutAttenuation - The input value of previous attenuation and the output value after performing the current distance
attenuation. Use -1.0 if this is the first call to this function. The value is used to interpolate the attenuation smoothly.
```

<a id="sym-1552182"></a>

## Audio::DistanceAttenuationProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/AudioBufferDistanceAttenuation.h, строка 42 · prototype

```
void Audio::DistanceAttenuationProcessAudio(TArrayView<float> & InOutBuffer,uint32 InNumChannels,float InDistance,const FAudioBufferDistanceAttenuationSettings & InSettings,float & InOutAttenuation)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550527)

<a id="sym-1552183"></a>

## Audio::IChannelFormatConverter::~IChannelFormatConverter

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 30 · prototype

```
Audio::IChannelFormatConverter::~IChannelFormatConverter()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552184"></a>

## Audio::IChannelFormatConverter::GetInputFormat

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 33 · prototype

```
const FInputFormat & Audio::IChannelFormatConverter::GetInputFormat() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552185"></a>

## Audio::IChannelFormatConverter::GetOutputFormat

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 36 · prototype

```
const FOutputFormat & Audio::IChannelFormatConverter::GetOutputFormat() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552186"></a>

## Audio::IChannelFormatConverter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 47 · prototype

```
void Audio::IChannelFormatConverter::ProcessAudio(const TArray<FAlignedFloatBuffer> & InInputBuffers,TArray<FAlignedFloatBuffer> & OutOutputBuffers)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552187"></a>

## Audio::FBaseChannelFormatConverter::~FBaseChannelFormatConverter

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 74 · prototype

```
Audio::FBaseChannelFormatConverter::~FBaseChannelFormatConverter()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550528)

<a id="sym-1552188"></a>

## Audio::FBaseChannelFormatConverter::GetInputFormat

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 77 · prototype

```
const FInputFormat & Audio::FBaseChannelFormatConverter::GetInputFormat() const
```

Комментарий исходника

```
Return the input format handled by this converter.
```

<a id="sym-1552189"></a>

## Audio::FBaseChannelFormatConverter::GetOutputFormat

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 80 · prototype

```
const FOutputFormat & Audio::FBaseChannelFormatConverter::GetOutputFormat() const
```

Комментарий исходника

```
Return the output format handled by this converter.
```

<a id="sym-1552190"></a>

## Audio::FBaseChannelFormatConverter::SetOutputGain

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 89 · prototype

```
void Audio::FBaseChannelFormatConverter::SetOutputGain(float InOutputGain,bool bFadeToGain=true)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550531)

Комментарий исходника

```
Sets the output gain scalar to apply to all output audio. 

@param InOutputGain - Scalar gain value. 
@param bFadeToGain - If true, gain values are linearly faded over 
                     the duration of a single buffer. If false,
                     gain values are applied immediately.
```

<a id="sym-1552191"></a>

## Audio::FBaseChannelFormatConverter::SetMixGain

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 98 · prototype

```
void Audio::FBaseChannelFormatConverter::SetMixGain(const FChannelMixEntry & InEntry,bool bFadeToGain=true)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550532)

Комментарий исходника

```
Sets the gain scalar to apply to a specific input/output channel pair.

@param InMixEntry - Description of mix routing and gain.
@param bFadeToGain - If true, gain values are linearly faded over 
                     the duration of a single buffer. If false,
                     gain values are applied immediately.
```

<a id="sym-1552192"></a>

## Audio::FBaseChannelFormatConverter::SetMixGain

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 110 · prototype

```
void Audio::FBaseChannelFormatConverter::SetMixGain(int32 InInputChannelIndex,int32 InOutputChannelIndex,float InGain,bool bFadeToGain=true)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550533)

Комментарий исходника

```
Sets the gain scalar to apply to a specific input/output channel pair.

@param InInputChannelIndex - The index of the source channel audio. 
@param InOutputChannelIndex - The index of the destination channel audio. 
@param InGain - The scalar gain to apply to the source channel before
				   adding it to the destination channel.
@param bFadeToGain - If true, gain values are linearly faded over 
                     the duration of a single buffer. If false,
                     gain values are applied immediately.
```

<a id="sym-1552193"></a>

## Audio::FBaseChannelFormatConverter::GetTargetMixGain

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 118 · prototype

```
float Audio::FBaseChannelFormatConverter::GetTargetMixGain(int32 InInputChannelIndex,int32 InOutputChannelIndex) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550534)

Комментарий исходника

```
Returns the scalar gain used to mix the input channel index into 
the output channel index.  

If the gains are to be faded during the subsequent call to ProcessAudio(),
this will return the ending gain.
```

<a id="sym-1552194"></a>

## Audio::FBaseChannelFormatConverter::GetTargetOutputGain

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 125 · prototype

```
float Audio::FBaseChannelFormatConverter::GetTargetOutputGain() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550535)

Комментарий исходника

```
Returns the scalar gain applied to the output audio.

If the gain is to be faded during the subsequent call to ProcessAudio(),
this will return the ending gain.
```

<a id="sym-1552195"></a>

## Audio::FBaseChannelFormatConverter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 136 · prototype

```
void Audio::FBaseChannelFormatConverter::ProcessAudio(const TArray<FAlignedFloatBuffer> & InInputBuffers,TArray<FAlignedFloatBuffer> & OutOutputBuffers)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550536)

Комментарий исходника

```
Converter the audio format from the FInputFormat to the FOutputFormat. 

The input buffer array must have the same number of channels as the
FInputFormat return from GetInputFormat().  Each buffer within that 
array must have `InNumFramesPerCall` as set on creation. 

@param InInputBuffers - An array of input audio buffers.
@param OutOutputBuffers - An array of buffers where output audio is stored.
```

<a id="sym-1552196"></a>

## Audio::FBaseChannelFormatConverter::CreateBaseFormatConverter

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 148 · prototype

```
TUniquePtr<FBaseChannelFormatConverter> Audio::FBaseChannelFormatConverter::CreateBaseFormatConverter(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,TArrayView<const FChannelMixEntry> InMixEntries,int32 InNumFramesPerCall)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550537)

Комментарий исходника

```
Create a FBaseChannelFormatConverter

@param InInputFormat - The format of the input audio.
@param InOutputFormat - The desired output audio format.
@param InMixEntries - An array of mixing values to use to mix input audio to output audio.
@param InNumFramesPerCall - The number of frames used for each call to ProcessAudio.

@return A TUniquePtr to a FBaseChannelFormatConverter.
```

<a id="sym-1552197"></a>

## Audio::FBaseChannelFormatConverter::FBaseChannelFormatConverter

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 152 · prototype

```
Audio::FBaseChannelFormatConverter::FBaseChannelFormatConverter(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,TArrayView<const FChannelMixEntry> InMixEntries,int32 InNumFramesPerCall)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550538)

<a id="sym-1552198"></a>

## Audio::FBaseChannelFormatConverter::FChannelMixState::FChannelMixState

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 167 · prototype

```
Audio::FBaseChannelFormatConverter::FChannelMixState::FChannelMixState()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552199"></a>

## Audio::FBaseChannelFormatConverter::FChannelMixState::FChannelMixState

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 169 · function

```
Audio::FBaseChannelFormatConverter::FChannelMixState::FChannelMixState(const FChannelMixEntry & InEntry)
```

AST · строки 169–172

```
170 Инициализирует — : FChannelMixEntry(InEntry)
171 Пустое тело функции.
```

<a id="sym-1552200"></a>

## Audio::FBaseChannelFormatConverter::FChannelMixKey::FChannelMixKey

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 184 · function

```
Audio::FBaseChannelFormatConverter::FChannelMixKey::FChannelMixKey(int32 InInputChannelIndex,int32 InOutputChannelIndex)
```

AST · строки 184–188

```
185 Инициализирует — : InputChannelIndex(InInputChannelIndex) , OutputChannelIndex(InOutputChannelIndex)
187 Пустое тело функции.
```

<a id="sym-1552201"></a>

## Audio::FBaseChannelFormatConverter::FChannelMixKey::FChannelMixKey

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 190 · function

```
Audio::FBaseChannelFormatConverter::FChannelMixKey::FChannelMixKey(const FChannelMixEntry & InEntry)
```

AST · строки 190–194

```
191 Инициализирует — : InputChannelIndex(InEntry.InputChannelIndex) , OutputChannelIndex(InEntry.OutputChannelIndex)
193 Пустое тело функции.
```

<a id="sym-1552202"></a>

## Audio::FBaseChannelFormatConverter::operator <

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelFormatConverter.h, строка 197 · function

```
bool Audio::FBaseChannelFormatConverter::operator <(const FChannelMixKey & InLHS,const FChannelMixKey & InRHS)
```

AST · строки 197–205

```
199 Если (InLHS.InputChannelIndex == InRHS.InputChannelIndex)
201   Возвращает InLHS.OutputChannelIndex < InRHS.OutputChannelIndex
204 Возвращает InLHS.InputChannelIndex < InRHS.InputChannelIndex
```

<a id="sym-1552203"></a>

## Audio::ChannelUtils::GetChannelTypeAtIndex

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelUtils.h, строка 11 · prototype

```
UE_API bool Audio::ChannelUtils::GetChannelTypeAtIndex(const int32 Index,EAudioMixerChannel::Type & OutType)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550539)

Комментарий исходника

```
Helper function to get the channel map type at the given index.
```

<a id="sym-1552204"></a>

## Audio::ChannelUtils::GetChannelWeight

Source/Runtime/SignalProcessing/Public/DSP/AudioChannelUtils.h, строка 14 · prototype

```
UE_API float Audio::ChannelUtils::GetChannelWeight(EAudioMixerChannel::Type InType)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550541)

Комментарий исходника

```
Helper function to get the channel weight given a channel type.
```

<a id="sym-1552205"></a>

## BreakWhenAudible

Source/Runtime/SignalProcessing/Public/DSP/AudioDebuggingUtilities.h, строка 9 · prototype

```
void BreakWhenAudible(float * InBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550542)

<a id="sym-1552206"></a>

## BreakWhenTooLoud

Source/Runtime/SignalProcessing/Public/DSP/AudioDebuggingUtilities.h, строка 10 · prototype

```
void BreakWhenTooLoud(float * InBuffer,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550543)

<a id="sym-1552207"></a>

## Audio::GenerateRectangularWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 31 · prototype

```
void Audio::GenerateRectangularWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550544)

Комментарий исходника

```
Utility functions for generating different types of windows. Called in FWindow::Generate.
```

<a id="sym-1552208"></a>

## Audio::GenerateHammingWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 32 · prototype

```
void Audio::GenerateHammingWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550545)

<a id="sym-1552209"></a>

## Audio::GenerateHannWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 33 · prototype

```
void Audio::GenerateHannWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550546)

<a id="sym-1552210"></a>

## Audio::GenerateBlackmanWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 34 · prototype

```
void Audio::GenerateBlackmanWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550547)

<a id="sym-1552211"></a>

## Audio::GenerateWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 35 · prototype

```
void Audio::GenerateWindow(float * InOutWindowBuffer,EWindowType InType,int32 InNumFrames,int32 InNumChannels,bool bIsPeriodic)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550548)

<a id="sym-1552212"></a>

## Audio::GetCOLAHopSizeForWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 40 · prototype

```
uint32 Audio::GetCOLAHopSizeForWindow(EWindowType InType,uint32 WindowLength)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550549)

Комментарий исходника

```
Returns the hop size in samples necessary to maintain constant overlap add.
For more information on COLA, see the following page:
https://ccrma.stanford.edu/~jos/sasp/Overlap_Add_OLA_STFT_Processing.html
```

<a id="sym-1552213"></a>

## Audio::FWindow::FWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 48 · prototype

```
Audio::FWindow::FWindow()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1552214"></a>

## Audio::FWindow::FWindow

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 59 · prototype

```
Audio::FWindow::FWindow(EWindowType InType,int32 InNumFrames,int32 InNumChannels,bool bIsPeriodic)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550550)

Комментарий исходника

```
Constructor. Allocates buffer and generates window inside of it.
@param InType: The type of window that should be generated.
@param InNumFrames: The number of samples that should be generated divided by the number of channels.
@param InNumChannels: The amount of channels that will be used in the signal this is applied to.
@param bIsPeriodic: If false, the window will be symmetrical. If true, the window will be periodic.
                    Generally, set this to false if using this window with an STFT, but use true
                    if this window will be used on an entire, self-contained signal.
```

<a id="sym-1552215"></a>

## Audio::FWindow::ApplyToBuffer

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 63 · prototype

```
void Audio::FWindow::ApplyToBuffer(float * InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550551)

Комментарий исходника

```
Apply this window to InBuffer, which is expected to be an interleaved buffer with the same amount of frames
and channels this window was constructed with.
```

<a id="sym-1552216"></a>

## Audio::FWindow::GetWindowType

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 65 · prototype

```
EWindowType Audio::FWindow::GetWindowType() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550552)

<a id="sym-1552217"></a>

## Audio::FWindow::Generate

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 73 · prototype

```
void Audio::FWindow::Generate(int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550553)

Комментарий исходника

```
Generate the window. Called on constructor.
```

<a id="sym-1552218"></a>

## Audio::CeilLog2

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 77 · prototype

```
int32 Audio::CeilLog2(int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550555)

Комментарий исходника

```
Return the ceiling of the log2 of InNum
```

<a id="sym-1552219"></a>

## Audio::GetPowerSpectrumScaling

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 81 · prototype

```
float Audio::GetPowerSpectrumScaling(int32 FFTSize,EFFTScaling InCurrentScaling,EFFTScaling InTargetScaling)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550556)

Комментарий исходника

```
Return the scaling factor needed to apply to a power spectrum given a current
and target FFT scaling.
```

<a id="sym-1552220"></a>

## Audio::ScalePowerSpectrumInPlace

Source/Runtime/SignalProcessing/Public/DSP/AudioFFT.h, строка 85 · prototype

```
void Audio::ScalePowerSpectrumInPlace(int32 FFTSize,EFFTScaling InCurrentScaling,EFFTScaling InTargetScaling,TArrayView<float> InPowerSpectrum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550557)

Комментарий исходника

```
Scale the power spectrum to remove any scaling introduced by the FFT algorithm
implementation.
```

<a id="sym-1552221"></a>

## Audio::FLinearCurve::FLinearCurve

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 15 · prototype

```
Audio::FLinearCurve::FLinearCurve()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552222"></a>

## Audio::FLinearCurve::FLinearCurve

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 16 · prototype

```
Audio::FLinearCurve::FLinearCurve(const TArray<FVector2D> & InCurve)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550558)

<a id="sym-1552223"></a>

## Audio::FLinearCurve::FLinearCurve

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 17 · prototype

```
Audio::FLinearCurve::FLinearCurve(TArray<FVector2D> && InCurve)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550559)

<a id="sym-1552224"></a>

## Audio::FLinearCurve::~FLinearCurve

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 19 · prototype

```
Audio::FLinearCurve::~FLinearCurve()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552225"></a>

## Audio::FLinearCurve::SetCurvePoints

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 22 · prototype

```
void Audio::FLinearCurve::SetCurvePoints(const TArray<FVector2D> & InPoints)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550560)

Комментарий исходника

```
Sets curve array
```

<a id="sym-1552226"></a>

## Audio::FLinearCurve::SetCurvePoints

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 23 · prototype

```
void Audio::FLinearCurve::SetCurvePoints(TArray<FVector2D> && InPoints)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550561)

<a id="sym-1552227"></a>

## Audio::FLinearCurve::ClearPoints

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 26 · prototype

```
void Audio::FLinearCurve::ClearPoints()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550562)

Комментарий исходника

```
Clears the points array
```

<a id="sym-1552228"></a>

## Audio::FLinearCurve::Num

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 29 · function

```
int32 Audio::FLinearCurve::Num() const
```

Возвращает результат Points.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Points.Num()
```

<a id="sym-1552229"></a>

## Audio::FLinearCurve::AddPoint

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 32 · prototype

```
void Audio::FLinearCurve::AddPoint(const FVector2D & InPoint)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550563)

Комментарий исходника

```
Adds individual points
```

<a id="sym-1552230"></a>

## Audio::FLinearCurve::AddPoints

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 33 · prototype

```
void Audio::FLinearCurve::AddPoints(const TArray<FVector2D> & InPoints)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550564)

<a id="sym-1552231"></a>

## Audio::FLinearCurve::GetCurvePoints

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 36 · prototype

```
const TArray<FVector2D> & Audio::FLinearCurve::GetCurvePoints() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550565)

Комментарий исходника

```
Retrieves curve array
```

<a id="sym-1552232"></a>

## Audio::FLinearCurve::Eval

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 41 · prototype

```
bool Audio::FLinearCurve::Eval(float InDomain,float & OutValue) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550568)

Комментарий исходника

```
Evaluates the curve with the given domain.
Returns false if the curve was incapable of evaluation (i.e. empty).
Will clamp the output to the values of the domain
```

<a id="sym-1552233"></a>

## Audio::FLinearCurve::Sort

Source/Runtime/SignalProcessing/Public/DSP/AudioLinearCurve.h, строка 46 · prototype

```
void Audio::FLinearCurve::Sort()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550566)

Комментарий исходника

```
Will sort the curve according to increasing domain values
```

<a id="sym-1552234"></a>

## Audio::FBiquad::FBiquad

Source/Runtime/SignalProcessing/Public/DSP/BiQuadFilter.h, строка 17 · function

```
Audio::FBiquad::FBiquad()
```

AST · строки 17–25

```
18 Инициализирует — : A0(1.0f) , A1(0.0f) , A2(0.0f) , B1(0.0f) , B2(0.0f)
24 Вызывает Reset()
```

<a id="sym-1552235"></a>

## Audio::FBiquad::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/BiQuadFilter.h, строка 27 · function

```
float Audio::FBiquad::ProcessAudio(const float InSample)
```

AST · строки 27–40

```
30 Объявляет — const float Output = A0 * InSample + A1 * X_Z1 + A2 * X_Z2 - B1 * Y_Z1 - B2 * Y_Z2;
33 Записывает в Y_Z2 значение Y_Z1
34 Записывает в Y_Z1 значение Output
36 Записывает в X_Z2 значение X_Z1
37 Записывает в X_Z1 значение InSample
39 Возвращает Output
```

<a id="sym-1552236"></a>

## Audio::FBiquad::Reset

Source/Runtime/SignalProcessing/Public/DSP/BiQuadFilter.h, строка 43 · function

```
void Audio::FBiquad::Reset()
```

AST · строки 43–49

```
45 Записывает в X_Z1 значение 0.0f
46 Записывает в X_Z2 значение 0.0f
47 Записывает в Y_Z1 значение 0.0f
48 Записывает в Y_Z2 значение 0.0f
```

<a id="sym-1552237"></a>

## Audio::FBitCrusher::FBitCrusher

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 16 · prototype

```
Audio::FBitCrusher::FBitCrusher()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550570)

Комментарий исходника

```
Constructor
```

<a id="sym-1552238"></a>

## Audio::FBitCrusher::~FBitCrusher

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 19 · prototype

```
Audio::FBitCrusher::~FBitCrusher()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550571)

Комментарий исходника

```
Destructor
```

<a id="sym-1552239"></a>

## Audio::FBitCrusher::Init

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 22 · prototype

```
void Audio::FBitCrusher::Init(const float InSampleRate,const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550572)

Комментарий исходника

```
Initialize the equalizer
```

<a id="sym-1552240"></a>

## Audio::FBitCrusher::SetSampleRateCrush

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 25 · prototype

```
void Audio::FBitCrusher::SetSampleRateCrush(const float InFrequency)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550573)

Комментарий исходника

```
The amount to reduce the sample rate of the audio stream.
```

<a id="sym-1552241"></a>

## Audio::FBitCrusher::SetBitDepthCrush

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 28 · prototype

```
void Audio::FBitCrusher::SetBitDepthCrush(const float InBitDepth)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550574)

Комментарий исходника

```
The amount to reduce the bit depth of the audio stream.
```

<a id="sym-1552242"></a>

## Audio::FBitCrusher::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 31 · prototype

```
void Audio::FBitCrusher::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550575)

Комментарий исходника

```
Processes audio
```

<a id="sym-1552243"></a>

## Audio::FBitCrusher::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 32 · prototype

```
void Audio::FBitCrusher::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550576)

<a id="sym-1552244"></a>

## Audio::FBitCrusher::GetMaxBitDepth

Source/Runtime/SignalProcessing/Public/DSP/BitCrusher.h, строка 35 · prototype

```
float Audio::FBitCrusher::GetMaxBitDepth()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550577)

Комментарий исходника

```
Returns the maximum value given bit depths will be clamped to.
```

<a id="sym-1552245"></a>

## Audio::FBlockCorrelator::FBlockCorrelator

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 30 · prototype

```
Audio::FBlockCorrelator::FBlockCorrelator(const FBlockCorrelatorSettings & InSettings)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550578)

Комментарий исходника

```
Construct a block correlator with FBlockCorrelatorSettings
```

<a id="sym-1552246"></a>

## Audio::FBlockCorrelator::GetSettings

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 33 · prototype

```
const FBlockCorrelatorSettings & Audio::FBlockCorrelator::GetSettings() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550579)

Комментарий исходника

```
Return settings used to construct block correlator.
```

<a id="sym-1552247"></a>

## Audio::FBlockCorrelator::GetNumInputValues

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 36 · prototype

```
int32 Audio::FBlockCorrelator::GetNumInputValues() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550580)

Комментарий исходника

```
Returns the number of input values to use when calling CrossCorrelate(...) or AutoCorrelate(...)
```

<a id="sym-1552248"></a>

## Audio::FBlockCorrelator::GetNumOutputValues

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 39 · prototype

```
int32 Audio::FBlockCorrelator::GetNumOutputValues() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550581)

Комментарий исходника

```
Returns the number of output values to use when calling CrossCorrelate(...) or AutoCorrelate(...)
```

<a id="sym-1552249"></a>

## Audio::FBlockCorrelator::CrossCorrelate

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 56 · prototype

```
void Audio::FBlockCorrelator::CrossCorrelate(const FAlignedFloatBuffer & InputA,const FAlignedFloatBuffer & InputB,FAlignedFloatBuffer & Output)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550582)

Комментарий исходника

```
Cross correlate two input signals. 

The Output array is filled with the cross correlation between InputA and InputB. Care should be taken 
when interpreting the output as the elements are ordered so that the cross correlation value of zero
lag is in the first element.

CrossCorr[k] = Sum_n(InputA[n] * InputB[n + k])

Then for M = `GetNumInputValues()` the Output array contains:
Output = [CrossCorr[0], CrossCorr[1], ..., CrossCorr[M-1], CrossCorr[M], CrossCorr[-M + 1], CrossCorr[-M + 2], ..., CrossCorr[-2], CrossCorr[-1]]

@param InputA - First input block with `GetNumInputValues()` elements. 
@param InputB - Second input block with `GetNumInputValues()` elements. 
@param Output - Output block with `GetNumOutputValues()` elements.
```

<a id="sym-1552250"></a>

## Audio::FBlockCorrelator::AutoCorrelate

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 71 · prototype

```
void Audio::FBlockCorrelator::AutoCorrelate(const FAlignedFloatBuffer & Input,FAlignedFloatBuffer & Output)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550583)

Комментарий исходника

```
Autocorrelate an input signal. 

The Output array is filled with the autocorrelation of the Input. Care should be taken when interpreting the 
output as the elements are ordered so that the autocorrelation value of zero lag is in the first element.

AutoCorr[k] = Sum_n(Input[n] * Input[n + k])

Then for M = `GetNumInputValues()` the Output array contains:
Output = [AutoCorr[0], AutoCorr[1], ..., AutoCorr[M-1], AutoCorr[M], AutoCorr[-M + 1], AutoCorr[-M + 2], ..., AutoCorr[-2], AutoCorr[-1]]

@param Input - input block with `GetNumInputValues()` elements. 
@param Output - Output block with `GetNumOutputValues()` elements.
```

<a id="sym-1552251"></a>

## Audio::FBlockCorrelator::CyclicCrossCorrelate

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 76 · prototype

```
void Audio::FBlockCorrelator::CyclicCrossCorrelate(const FAlignedFloatBuffer & InputA,const FAlignedFloatBuffer & InputB,FAlignedFloatBuffer & Output)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550584)

Комментарий исходника

```
No normalization or windowing.
```

<a id="sym-1552252"></a>

## Audio::FBlockCorrelator::CyclicAutoCorrelate

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 79 · prototype

```
void Audio::FBlockCorrelator::CyclicAutoCorrelate(const FAlignedFloatBuffer & Input,FAlignedFloatBuffer & Output)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550585)

Комментарий исходника

```
No normalization or windowing.
```

<a id="sym-1552253"></a>

## Audio::FBlockCorrelator::InitializeNormalizationBuffer

Source/Runtime/SignalProcessing/Public/DSP/BlockCorrelator.h, строка 81 · prototype

```
void Audio::FBlockCorrelator::InitializeNormalizationBuffer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550586)

<a id="sym-1552254"></a>

## Audio::IsDenormalized

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 21 · function

```
bool Audio::IsDenormalized(const float InValue)
```

AST · строки 21–27

```
25 Объявляет — const FFloat32 F(InValue);
26 Возвращает F.Components.Exponent == 0 && F.Components.Mantissa != 0
```

<a id="sym-1552255"></a>

## Audio::FindDenormalized

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 29 · prototype

```
int32 Audio::FindDenormalized(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550587)

<a id="sym-1552256"></a>

## Audio::ContainsDenormalized

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 31 · prototype

```
bool Audio::ContainsDenormalized(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550589)

<a id="sym-1552257"></a>

## Audio::IsInfinity

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 36 · function

```
bool Audio::IsInfinity(const float InValue)
```

AST · строки 36–42

```
40 Объявляет — const FFloat32 F(InValue);
41 Возвращает F.Components.Exponent == 255 && F.Components.Mantissa == 0
```

<a id="sym-1552258"></a>

## Audio::FindInfinity

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 44 · prototype

```
int32 Audio::FindInfinity(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550590)

<a id="sym-1552259"></a>

## Audio::ContainsInfinity

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 45 · prototype

```
bool Audio::ContainsInfinity(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550592)

<a id="sym-1552260"></a>

## Audio::FindNan

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 50 · prototype

```
int32 Audio::FindNan(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550593)

Комментарий исходника

```
NaN (Not a number)
```

<a id="sym-1552261"></a>

## Audio::ContainsNan

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 52 · prototype

```
bool Audio::ContainsNan(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550595)

<a id="sym-1552262"></a>

## Audio::operator |

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 63 · function

```
ECheckBufferFlags Audio::operator |(const ECheckBufferFlags A,const ECheckBufferFlags B)
```

AST · строки 63–66

```
65 Возвращает static_cast<ECheckBufferFlags>(static_cast<uint32>(A) | static_cast<uint32>(B))
```

<a id="sym-1552263"></a>

## Audio::operator |=

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 68 · function

```
ECheckBufferFlags & Audio::operator |=(ECheckBufferFlags & Out,const ECheckBufferFlags Other)
```

Границы Ctags · строки 68–71

```
70 Возвращает Out = Out | Other
```

<a id="sym-1552264"></a>

## Audio::operator &

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 73 · function

```
ECheckBufferFlags Audio::operator &(const ECheckBufferFlags A,const ECheckBufferFlags B)
```

AST · строки 73–76

```
75 Возвращает static_cast<ECheckBufferFlags>(static_cast<uint32>(A) & static_cast<uint32>(B))
```

<a id="sym-1552265"></a>

## Audio::ToDelimitedString

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 79 · prototype

```
FString Audio::ToDelimitedString(const ECheckBufferFlags InEnum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550620)

Комментарий исходника

```
ToString with deliminators i.e. "Nan|Infinity" etc.
```

<a id="sym-1552266"></a>

## Audio::CheckBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 87 · prototype

```
bool Audio::CheckBuffer(TArrayView<const float> InBuffer,const ECheckBufferFlags InFlags,ECheckBufferFlags & OutFailedFlags)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550597)

Комментарий исходника

```
Performs various tests on a audio buffer.
@param InBuffer Buffer to examine
@parm InFlags Bitfield of checks to perform
@return true if check passes, false otherwise
```

<a id="sym-1552267"></a>

## Audio::FCheckedBufferState::ForEach

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 102 · prototype

```
void Audio::FCheckedBufferState::ForEach(TFunctionRef<void (FCheckedBufferState &)> InCmd)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550601)

<a id="sym-1552268"></a>

## Audio::FCheckedBufferState::FCheckedBufferState

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 113 · prototype

```
Audio::FCheckedBufferState::FCheckedBufferState(const int32 InLine,const TCHAR * InFile,const TCHAR * InName,const ECheckBufferFlags InCheckFlags=ECheckBufferFlags::None,const EBufferCheckBehavior InCheckBehavior=EBufferCheckBehavior::Ensure)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550600)

<a id="sym-1552269"></a>

## Audio::FCheckedBufferState::DoCheck

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 118 · prototype

```
bool Audio::FCheckedBufferState::DoCheck(TArrayView<const float> InBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550602)

Комментарий исходника

```
The CHECK_AUDIO_BUFFER Macros calls these two member functions.
```

<a id="sym-1552270"></a>

## Audio::FCheckedBufferState::FailedBufferCheckImpl

Source/Runtime/SignalProcessing/Public/DSP/BufferDiagnostics.h, строка 119 · prototype

```
void Audio::FCheckedBufferState::FailedBufferCheckImpl(const TCHAR * InFormat,...) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550603)

<a id="sym-1552271"></a>

## Audio::FBufferOnePoleLPF::FBufferOnePoleLPF

Source/Runtime/SignalProcessing/Public/DSP/BufferOnePoleLPF.h, строка 18 · prototype

```
Audio::FBufferOnePoleLPF::FBufferOnePoleLPF(float InG=0.0f)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550621)

Комментарий исходника

```
Constructor
```

<a id="sym-1552272"></a>

## Audio::FBufferOnePoleLPF::SetG

Source/Runtime/SignalProcessing/Public/DSP/BufferOnePoleLPF.h, строка 21 · prototype

```
void Audio::FBufferOnePoleLPF::SetG(float InG)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550622)

Комментарий исходника

```
Set the LPF gain coefficient
```

<a id="sym-1552273"></a>

## Audio::FBufferOnePoleLPF::Reset

Source/Runtime/SignalProcessing/Public/DSP/BufferOnePoleLPF.h, строка 24 · prototype

```
void Audio::FBufferOnePoleLPF::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550623)

Комментарий исходника

```
Resets the sample delay to 0
```

<a id="sym-1552274"></a>

## Audio::FBufferOnePoleLPF::FlushAudio

Source/Runtime/SignalProcessing/Public/DSP/BufferOnePoleLPF.h, строка 27 · prototype

```
void Audio::FBufferOnePoleLPF::FlushAudio()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550624)

Комментарий исходника

```
Resets the audio to silence.
```

<a id="sym-1552275"></a>

## Audio::FBufferOnePoleLPF::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/BufferOnePoleLPF.h, строка 30 · prototype

```
void Audio::FBufferOnePoleLPF::SetFrequency(const float InFrequency)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550625)

Комментарий исходника

```
Sets the filter frequency using normalized frequency (between 0.0 and 1.0f or 0.0 hz and Nyquist Frequency in Hz)
```

<a id="sym-1552276"></a>

## Audio::FBufferOnePoleLPF::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/BufferOnePoleLPF.h, строка 33 · prototype

```
void Audio::FBufferOnePoleLPF::ProcessAudio(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples)
```

Комментарий исходника

```
Process InSamples and place filtered audio in OutSamples
```

<a id="sym-1552277"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 17 · prototype

```
void Audio::Apply2ChannelGain(FAlignedFloatBuffer & StereoBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550627)

Комментарий исходника

```
Takes a 2 channel interleaved buffer and applies Gains to it. Gains is expected to point to a 2 float long buffer.
 StereoBuffer must have an even number of frames.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552278"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 18 · prototype

```
void Audio::Apply2ChannelGain(float * RESTRICT StereoBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550628)

<a id="sym-1552279"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 19 · prototype

```
void Audio::Apply2ChannelGain(FAlignedFloatBuffer & StereoBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550629)

<a id="sym-1552280"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 20 · prototype

```
void Audio::Apply2ChannelGain(float * RESTRICT StereoBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550630)

<a id="sym-1552281"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 26 · prototype

```
void Audio::MixMonoTo2ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550631)

Комментарий исходника

```
Takes a 1 channel buffer and mixes it to a stereo buffer using Gains. Gains is expected to point to a 2 float long buffer.
 these buffers must have an even number of frames.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552282"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 27 · prototype

```
void Audio::MixMonoTo2ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550632)

<a id="sym-1552283"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 28 · prototype

```
void Audio::MixMonoTo2ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550633)

<a id="sym-1552284"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 29 · prototype

```
void Audio::MixMonoTo2ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550634)

<a id="sym-1552285"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 30 · prototype

```
void Audio::MixMonoTo2ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550635)

<a id="sym-1552286"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 31 · prototype

```
void Audio::MixMonoTo2ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550636)

<a id="sym-1552287"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 38 · prototype

```
void Audio::Mix2ChannelsTo2ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550637)

Комментарий исходника

```
Takes a 2 channel buffer and mixes it to an 2 channel interleaved buffer using Gains. Gains is expected to point to a 16 float long buffer.
 Output gains for the left input channel should be the first 8 values in Gains, and Output gains for the right input channel should be rest.
 NumFrames must be a multiple of 4.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552288"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 39 · prototype

```
void Audio::Mix2ChannelsTo2ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550638)

<a id="sym-1552289"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 40 · prototype

```
void Audio::Mix2ChannelsTo2ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550639)

<a id="sym-1552290"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 41 · prototype

```
void Audio::Mix2ChannelsTo2ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550640)

<a id="sym-1552291"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 46 · prototype

```
void Audio::Apply4ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550641)

Комментарий исходника

```
Takes a 4 channel interleaved buffer and applies Gains to it. Gains is expected to point to a 2 float long buffer.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552292"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 47 · prototype

```
void Audio::Apply4ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550642)

<a id="sym-1552293"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 48 · prototype

```
void Audio::Apply4ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550643)

<a id="sym-1552294"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 49 · prototype

```
void Audio::Apply4ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550644)

<a id="sym-1552295"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 55 · prototype

```
void Audio::MixMonoTo4ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550645)

Комментарий исходника

```
Takes a 1 channel buffer and mixes it to an 8 channel interleaved buffer using Gains. Gains is expected to point to a 8 float long buffer.
 these buffers must have an even number of frames.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552296"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 56 · prototype

```
void Audio::MixMonoTo4ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550646)

<a id="sym-1552297"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 57 · prototype

```
void Audio::MixMonoTo4ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550647)

<a id="sym-1552298"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 58 · prototype

```
void Audio::MixMonoTo4ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550648)

<a id="sym-1552299"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 65 · prototype

```
void Audio::Mix2ChannelsTo4ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550649)

Комментарий исходника

```
Takes a 2 channel buffer and mixes it to an 8 channel interleaved buffer using Gains. Gains is expected to point to a 16 float long buffer.
 Output gains for the left input channel should be the first 8 values in Gains, and Output gains for the right input channel should be rest.
 NumFrames must be a multiple of 4.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552300"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 66 · prototype

```
void Audio::Mix2ChannelsTo4ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550650)

<a id="sym-1552301"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 67 · prototype

```
void Audio::Mix2ChannelsTo4ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550651)

<a id="sym-1552302"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 68 · prototype

```
void Audio::Mix2ChannelsTo4ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550652)

<a id="sym-1552303"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 73 · prototype

```
void Audio::Apply6ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550653)

Комментарий исходника

```
Takes a 6 channel interleaved buffer and applies Gains to it. Gains is expected to point to a 2 float long buffer.
 InterleavedBuffer must have an even number of frames.
```

<a id="sym-1552304"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 74 · prototype

```
void Audio::Apply6ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550654)

<a id="sym-1552305"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 75 · prototype

```
void Audio::Apply6ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550655)

<a id="sym-1552306"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 76 · prototype

```
void Audio::Apply6ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550656)

<a id="sym-1552307"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 82 · prototype

```
void Audio::MixMonoTo6ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550657)

Комментарий исходника

```
Takes a 1 channel buffer and mixes it to an 8 channel interleaved buffer using Gains. Gains is expected to point to a 8 float long buffer.
 these buffers must have an even number of frames.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552308"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 83 · prototype

```
void Audio::MixMonoTo6ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550658)

<a id="sym-1552309"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 84 · prototype

```
void Audio::MixMonoTo6ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550659)

<a id="sym-1552310"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 85 · prototype

```
void Audio::MixMonoTo6ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550660)

<a id="sym-1552311"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 92 · prototype

```
void Audio::Mix2ChannelsTo6ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550661)

Комментарий исходника

```
Takes a 2 channel buffer and mixes it to an 8 channel interleaved buffer using Gains. Gains is expected to point to a 16 float long buffer.
 Output gains for the left input channel should be the first 8 values in Gains, and Output gains for the right input channel should be rest.
 NumFrames must be a multiple of 4.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552312"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 93 · prototype

```
void Audio::Mix2ChannelsTo6ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550662)

<a id="sym-1552313"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 94 · prototype

```
void Audio::Mix2ChannelsTo6ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550663)

<a id="sym-1552314"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 95 · prototype

```
void Audio::Mix2ChannelsTo6ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550664)

<a id="sym-1552315"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 98 · prototype

```
void Audio::Apply8ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550665)

Комментарий исходника

```
Takes an 8 channel interleaved buffer and applies Gains to it. Gains is expected to point to an 8 float long buffer.
```

<a id="sym-1552316"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 99 · prototype

```
void Audio::Apply8ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550666)

<a id="sym-1552317"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 100 · prototype

```
void Audio::Apply8ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550667)

<a id="sym-1552318"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 101 · prototype

```
void Audio::Apply8ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550668)

<a id="sym-1552319"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 107 · prototype

```
void Audio::MixMonoTo8ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550669)

Комментарий исходника

```
Takes a 1 channel buffer and mixes it to an 8 channel interleaved buffer using Gains. Gains is expected to point to a 8 float long buffer.
 these buffers must have an even number of frames.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552320"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 108 · prototype

```
void Audio::MixMonoTo8ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550670)

<a id="sym-1552321"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 109 · prototype

```
void Audio::MixMonoTo8ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550671)

<a id="sym-1552322"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 110 · prototype

```
void Audio::MixMonoTo8ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550672)

<a id="sym-1552323"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 117 · prototype

```
void Audio::Mix2ChannelsTo8ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550673)

Комментарий исходника

```
Takes a 2 channel buffer and mixes it to an 8 channel interleaved buffer using Gains. Gains is expected to point to a 16 float long buffer.
 Output gains for the left input channel should be the first 8 values in Gains, and Output gains for the right input channel should be rest.
 these buffers must have an even number of frames.
 If StartGains and EndGains are provided, this function will interpolate between the two across the buffer.
```

<a id="sym-1552324"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 118 · prototype

```
void Audio::Mix2ChannelsTo8ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550674)

<a id="sym-1552325"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 119 · prototype

```
void Audio::Mix2ChannelsTo8ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550675)

<a id="sym-1552326"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 120 · prototype

```
void Audio::Mix2ChannelsTo8ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550676)

<a id="sym-1552327"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 125 · prototype

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550677)

Комментарий исходника

```
This is a generalized operation that uses the channel gain matrix provided in Gains to mix an interleaved source buffer to the interleaved downmix buffer.
 This operation is not explicitly vectorized and will almost always be slower than using one of the functions above.
```

<a id="sym-1552328"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 126 · prototype

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550678)

<a id="sym-1552329"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 127 · prototype

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550679)

<a id="sym-1552330"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 128 · prototype

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550680)

<a id="sym-1552331"></a>

## Audio::DownmixAndSumIntoBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 133 · prototype

```
void Audio::DownmixAndSumIntoBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & BufferToSumTo,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550681)

Комментарий исходника

```
This is similar to DownmixBuffer, except that it sums into DestinationBuffer rather than overwriting it.
```

<a id="sym-1552332"></a>

## Audio::DownmixAndSumIntoBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 134 · prototype

```
void Audio::DownmixAndSumIntoBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const float * RESTRICT SourceBuffer,float * RESTRICT BufferToSumTo,int32 NumFrames,const float * RESTRICT Gains)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550682)

<a id="sym-1552333"></a>

## Audio::BufferInterleave2ChannelFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 137 · prototype

```
void Audio::BufferInterleave2ChannelFast(const FAlignedFloatBuffer & InBuffer1,const FAlignedFloatBuffer & InBuffer2,FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550683)

Комментарий исходника

```
Interleaves samples from two input buffers
```

<a id="sym-1552334"></a>

## Audio::BufferInterleave2ChannelFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 140 · prototype

```
void Audio::BufferInterleave2ChannelFast(const float * RESTRICT InBuffer1,const float * RESTRICT InBuffer2,float * RESTRICT OutBuffer,const int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550684)

Комментарий исходника

```
Interleaves samples from two input buffers
```

<a id="sym-1552335"></a>

## Audio::BufferDeinterleave2ChannelFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 143 · prototype

```
void Audio::BufferDeinterleave2ChannelFast(const FAlignedFloatBuffer & InBuffer,FAlignedFloatBuffer & OutBuffer1,FAlignedFloatBuffer & OutBuffer2)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550685)

Комментарий исходника

```
Deinterleaves samples from a 2 channel input buffer
```

<a id="sym-1552336"></a>

## Audio::BufferDeinterleave2ChannelFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 146 · prototype

```
void Audio::BufferDeinterleave2ChannelFast(const float * RESTRICT InBuffer,float * RESTRICT OutBuffer1,float * RESTRICT OutBuffer2,const int32 InNum)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550686)

Комментарий исходника

```
Deinterleaves samples from a 2 channel input buffer
```

<a id="sym-1552337"></a>

## Audio::BufferSum2ChannelToMonoFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 149 · prototype

```
void Audio::BufferSum2ChannelToMonoFast(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550687)

Комментарий исходника

```
Sums 2 channel interleaved input samples. OutSamples[n] = InSamples[2n] + InSamples[2n + 1]
```

<a id="sym-1552338"></a>

## Audio::BufferSum2ChannelToMonoFast

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 152 · prototype

```
void Audio::BufferSum2ChannelToMonoFast(const float * RESTRICT InSamples,float * RESTRICT OutSamples,const int32 InNumFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550688)

Комментарий исходника

```
Sums 2 channel interleaved input samples. OutSamples[n] = InSamples[2n] + InSamples[2n + 1]
```

<a id="sym-1552339"></a>

## Audio::FBufferLinearEase::FBufferLinearEase

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 158 · prototype

```
Audio::FBufferLinearEase::FBufferLinearEase()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550689)

<a id="sym-1552340"></a>

## Audio::FBufferLinearEase::FBufferLinearEase

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 159 · prototype

```
Audio::FBufferLinearEase::FBufferLinearEase(const FAlignedFloatBuffer & InSourceValues,const FAlignedFloatBuffer & InTargetValues,int32 InLerpLength)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550690)

<a id="sym-1552341"></a>

## Audio::FBufferLinearEase::~FBufferLinearEase

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 160 · prototype

```
Audio::FBufferLinearEase::~FBufferLinearEase()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550691)

<a id="sym-1552342"></a>

## Audio::FBufferLinearEase::Init

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 163 · prototype

```
void Audio::FBufferLinearEase::Init(const FAlignedFloatBuffer & InSourceValues,const FAlignedFloatBuffer & InTargetValues,int32 InLerpLength)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550692)

Комментарий исходника

```
will cache SourceValues ptr and manually update SourceValues on Update()
```

<a id="sym-1552343"></a>

## Audio::FBufferLinearEase::Update

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 166 · prototype

```
bool Audio::FBufferLinearEase::Update(FAlignedFloatBuffer & InSourceValues)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550693)

Комментарий исходника

```
Performs Vectorized update of SourceValues float buffer. Returns true if interpolation is complete
```

<a id="sym-1552344"></a>

## Audio::FBufferLinearEase::Update

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 169 · prototype

```
bool Audio::FBufferLinearEase::Update(uint32 StepsToJumpForward,FAlignedFloatBuffer & InSourceValues)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550694)

Комментарий исходника

```
Update overloaded to let you jump forward more than a single time-step
```

<a id="sym-1552345"></a>

## Audio::FBufferLinearEase::GetDeltaBuffer

Source/Runtime/SignalProcessing/Public/DSP/BufferVectorOperations.h, строка 172 · prototype

```
const FAlignedFloatBuffer & Audio::FBufferLinearEase::GetDeltaBuffer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550695)

Комментарий исходника

```
returns const reference to the deltas buffer for doing interpolation elsewhere
```

<a id="sym-1552346"></a>

## Audio::Create2DChannelMap

Source/Runtime/SignalProcessing/Public/DSP/ChannelMap.h, строка 85 · prototype

```
bool Audio::Create2DChannelMap(const FChannelMapParams & InParams,TArray<float> & OutChannelMap)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550701)

Комментарий исходника

```
Create a 2D channel map.

@param InParams - Configuration of channel map.
@param OutChannelMap - Array to append with channel map.

@return true on success, false on failure.
```

<a id="sym-1552347"></a>

## Audio::CreateVorbis2DChannelMap

Source/Runtime/SignalProcessing/Public/DSP/ChannelMap.h, строка 95 · prototype

```
bool Audio::CreateVorbis2DChannelMap(int32 InNumOutputChannels,EChannelMapOrder InOrder,TArray<float> & OutVorbisChannelMap)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550702)

Комментарий исходника

```
Create a 2D channel map for 5.1 vorbis input audio.

@param InNumOutputChannels - Number of channels in the output audio.
@param InOrder - Order of gian coefficients in the output channel map.
@param OutChannelMap - Array to append with channel map.

@return true on success, false on failure.
```

<a id="sym-1552348"></a>

## Audio::FChorus::FChorus

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 25 · prototype

```
Audio::FChorus::FChorus()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550717)

<a id="sym-1552349"></a>

## Audio::FChorus::~FChorus

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 26 · prototype

```
Audio::FChorus::~FChorus()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550718)

<a id="sym-1552350"></a>

## Audio::FChorus::Init

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 28 · prototype

```
void Audio::FChorus::Init(const float InSampleRate,const int32 InNumChannels,const float InDelayLengthSec=2.0f,const int32 InControlSamplePeriod=256)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550719)

<a id="sym-1552351"></a>

## Audio::FChorus::GetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 30 · function

```
int32 Audio::FChorus::GetNumChannels() const
```

AST · строки 30–33

```
32 Возвращает NumChannels
```

<a id="sym-1552352"></a>

## Audio::FChorus::SetDepth

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 35 · prototype

```
void Audio::FChorus::SetDepth(const EChorusDelays::Type InType,const float InDepth)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550720)

<a id="sym-1552353"></a>

## Audio::FChorus::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 36 · prototype

```
void Audio::FChorus::SetFrequency(const EChorusDelays::Type InType,const float InFrequency)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550721)

<a id="sym-1552354"></a>

## Audio::FChorus::SetFeedback

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 37 · prototype

```
void Audio::FChorus::SetFeedback(const EChorusDelays::Type InType,const float InFeedback)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550722)

<a id="sym-1552355"></a>

## Audio::FChorus::SetWetLevel

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 38 · prototype

```
void Audio::FChorus::SetWetLevel(const float InWetLevel)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550723)

<a id="sym-1552356"></a>

## Audio::FChorus::SetDryLevel

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 39 · prototype

```
void Audio::FChorus::SetDryLevel(const float InDryLevel)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550724)

<a id="sym-1552357"></a>

## Audio::FChorus::SetSpread

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 40 · prototype

```
void Audio::FChorus::SetSpread(const float InSpread)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550725)

<a id="sym-1552358"></a>

## Audio::FChorus::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 41 · prototype

```
void Audio::FChorus::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550726)

<a id="sym-1552359"></a>

## Audio::FChorus::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Chorus.h, строка 42 · prototype

```
void Audio::FChorus::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550727)

<a id="sym-1552360"></a>

## Audio::FPseudoConstantQKernelSettings::FPseudoConstantQKernelSettings

Source/Runtime/SignalProcessing/Public/DSP/ConstantQ.h, строка 28 · function

```
Audio::FPseudoConstantQKernelSettings::FPseudoConstantQKernelSettings()
```

AST · строки 28–34

```
29 Инициализирует — : NumBands(96) , NumBandsPerOctave(12) , KernelLowestCenterFreq(40.f) , BandWidthStretch(1.0) , Normalization(EPseudoConstantQNormalization::EqualEnergy)
34 Пустое тело функции.
```

<a id="sym-1552361"></a>

## Audio::NewPseudoConstantQKernelTransform

Source/Runtime/SignalProcessing/Public/DSP/ConstantQ.h, строка 53 · prototype

```
TUniquePtr<FContiguousSparse2DKernelTransform> Audio::NewPseudoConstantQKernelTransform(const FPseudoConstantQKernelSettings & InSettings,const int32 InFFTSize,const float InSampleRate)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550732)

Комментарий исходника

```
NewPseudoConstantQKernelTransform

 This creates a new Pseudo Constant Q Kernel Transform. Pseudo Constant Q differs from standard Constant Q in
 that it applies a window to an existing DFT output as opposed to using a bank of filters.  The use of
 an FFT speeds up the calculation but introduces some limitations in bandwidth due to the granularity of the
 DFT. 

 The resulting kernel will transform an array with (InFFTSize / 2 + 1) elements into an array with 
 InSettings.NumBands elements.

 InSettings controls the number of bands and band properties.
 InFFTSize controls the expected input size to the kernel.
 InSampleRate describes the sampling rate of the analyzed audio.

 Returns a TUniquePtr to a FContiguousSparse2DKernelTransform.
```

<a id="sym-1552362"></a>

## Audio::FPseudoConstantQ::GetConstantQCenterFrequency

Source/Runtime/SignalProcessing/Public/DSP/ConstantQ.h, строка 77 · prototype

```
float Audio::FPseudoConstantQ::GetConstantQCenterFrequency(const int32 InBandIndex,const float InBaseFrequency,const float InBandsPerOctave)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550729)

Комментарий исходника

```
Returns the center frequency of a given CQT band.
```

<a id="sym-1552363"></a>

## Audio::FPseudoConstantQ::GetConstantQBandWidth

Source/Runtime/SignalProcessing/Public/DSP/ConstantQ.h, строка 80 · prototype

```
float Audio::FPseudoConstantQ::GetConstantQBandWidth(const float InBandCenter,const float InBandsPerOctave,const float InBandWidthStretch)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550730)

Комментарий исходника

```
Returns the bandwidth for a given CQT band.
```

<a id="sym-1552364"></a>

## Audio::FPseudoConstantQ::FillArrayWithConstantQBand

Source/Runtime/SignalProcessing/Public/DSP/ConstantQ.h, строка 83 · prototype

```
void Audio::FPseudoConstantQ::FillArrayWithConstantQBand(const FPseudoConstantQBandSettings & InSettings,FAlignedFloatBuffer & OutOffsetArray,int32 & OutOffsetIndex)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550731)

Комментарий исходника

```
Fills an array with the spectrum weights to apply to an FFT magnitude or power spectrum output.
```

<a id="sym-1552365"></a>

## Audio::IConvertDeinterleave::~IConvertDeinterleave

Source/Runtime/SignalProcessing/Public/DSP/ConvertDeinterleave.h, строка 35 · prototype

```
Audio::IConvertDeinterleave::~IConvertDeinterleave()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552366"></a>

## Audio::IConvertDeinterleave::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/ConvertDeinterleave.h, строка 46 · function

```
void Audio::IConvertDeinterleave::ProcessAudio(TArrayView<const float> InSamples,FMultichannelBuffer & OutSamples) const
```

AST · строки 46–50

```
48 Объявляет — TArray<TArrayView<float>> OutMultiChannelAudio = MakeMultichannelBufferView(OutSamples);
49 Вызывает ProcessAudio(InSamples,OutMultiChannelAudio)
```

<a id="sym-1552367"></a>

## Audio::IConvertDeinterleave::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/ConvertDeinterleave.h, строка 61 · prototype

```
void Audio::IConvertDeinterleave::ProcessAudio(TArrayView<const float> InSamples,const TArray<TArrayView<float>> & OutMultiChannelAudio) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552368"></a>

## Audio::IConvertDeinterleave::Create

Source/Runtime/SignalProcessing/Public/DSP/ConvertDeinterleave.h, строка 72 · prototype

```
TUniquePtr<IConvertDeinterleave> Audio::IConvertDeinterleave::Create(const FConvertDeinterleaveParams & InParams)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550744)

Комментарий исходника

```
Create an IConvertDeinterleave object for a given number of input
and output channels. 

@param InNumInputChannels - Number of input channels in incoming audio.
@param InNumOutputChannels - Number of output channels in outgoing audio.

@return A valid TUniquePtr<> on success, an invalid TUniquePtr<> on failure.
```

<a id="sym-1552369"></a>

## Audio::FConvolutionSettings::operator ==

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 34 · function

```
bool Audio::FConvolutionSettings::operator ==(const FConvolutionSettings & Other)
```

AST · строки 34–42

```
36 Возвращает bEnableHardwareAcceleration == Other.bEnableHardwareAcceleration && BlockNumSamples == Other.BlockNumSamples && NumInputChannels == Other.NumInputChannels && NumOutputChannels == Other.NumOutputChannels && NumImpulseResponses == Other.NumImpulseResponses && MaxNumImpulseResponseSamples == Other.MaxNumImpulseResponseSamples
```

<a id="sym-1552370"></a>

## Audio::FConvolutionSettings::operator !=

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 44 · function

```
bool Audio::FConvolutionSettings::operator !=(const FConvolutionSettings & Other)
```

AST · строки 44–47

```
46 Возвращает !(*this == Other)
```

<a id="sym-1552371"></a>

## Audio::IConvolutionAlgorithm::~IConvolutionAlgorithm

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 60 · prototype

```
Audio::IConvolutionAlgorithm::~IConvolutionAlgorithm()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552372"></a>

## Audio::IConvolutionAlgorithm::GetNumSamplesInBlock

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 63 · prototype

```
int32 Audio::IConvolutionAlgorithm::GetNumSamplesInBlock() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552373"></a>

## Audio::IConvolutionAlgorithm::GetNumAudioInputs

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 66 · prototype

```
int32 Audio::IConvolutionAlgorithm::GetNumAudioInputs() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552374"></a>

## Audio::IConvolutionAlgorithm::GetNumAudioOutputs

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 69 · prototype

```
int32 Audio::IConvolutionAlgorithm::GetNumAudioOutputs() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552375"></a>

## Audio::IConvolutionAlgorithm::ProcessAudioBlock

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 79 · prototype

```
void Audio::IConvolutionAlgorithm::ProcessAudioBlock(const float * const InSamples[],float * const OutSamples[])
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552376"></a>

## Audio::IConvolutionAlgorithm::ResetAudioHistory

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 82 · prototype

```
void Audio::IConvolutionAlgorithm::ResetAudioHistory()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552377"></a>

## Audio::IConvolutionAlgorithm::GetMaxNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 85 · prototype

```
int32 Audio::IConvolutionAlgorithm::GetMaxNumImpulseResponseSamples() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552378"></a>

## Audio::IConvolutionAlgorithm::GetNumImpulseResponses

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 89 · prototype

```
int32 Audio::IConvolutionAlgorithm::GetNumImpulseResponses() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552379"></a>

## Audio::IConvolutionAlgorithm::GetNumImpulseResponseSamples

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 92 · prototype

```
int32 Audio::IConvolutionAlgorithm::GetNumImpulseResponseSamples(int32 InImpulseResponseIndex) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552380"></a>

## Audio::IConvolutionAlgorithm::SetImpulseResponse

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 95 · prototype

```
void Audio::IConvolutionAlgorithm::SetImpulseResponse(int32 InImpulseResponseIndex,const float * InSamples,int32 NumSamples)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552381"></a>

## Audio::IConvolutionAlgorithm::SetMatrixGain

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 101 · prototype

```
void Audio::IConvolutionAlgorithm::SetMatrixGain(int32 InAudioInputIndex,int32 InImpulseResponseIndex,int32 InAudioOutputIndex,float InGain)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552382"></a>

## Audio::IConvolutionAlgorithm::GetMatrixGain

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 107 · prototype

```
float Audio::IConvolutionAlgorithm::GetMatrixGain(int32 InAudioInputIndex,int32 InImpulseResponseIndex,int32 InAudioOutputIndex) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552383"></a>

## Audio::IConvolutionAlgorithmFactory::~IConvolutionAlgorithmFactory

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 117 · prototype

```
Audio::IConvolutionAlgorithmFactory::~IConvolutionAlgorithmFactory()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550745)

<a id="sym-1552384"></a>

## Audio::IConvolutionAlgorithmFactory::GetModularFeatureName

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 120 · prototype

```
const FName Audio::IConvolutionAlgorithmFactory::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550746)

Комментарий исходника

```
Name of modular feature for Convolution factory.
```

<a id="sym-1552385"></a>

## Audio::IConvolutionAlgorithmFactory::GetFactoryName

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 123 · prototype

```
const FName Audio::IConvolutionAlgorithmFactory::GetFactoryName() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552386"></a>

## Audio::IConvolutionAlgorithmFactory::IsHardwareAccelerated

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 126 · prototype

```
bool Audio::IConvolutionAlgorithmFactory::IsHardwareAccelerated() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552387"></a>

## Audio::IConvolutionAlgorithmFactory::AreConvolutionSettingsSupported

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 129 · prototype

```
bool Audio::IConvolutionAlgorithmFactory::AreConvolutionSettingsSupported(const FConvolutionSettings & InSettings) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552388"></a>

## Audio::IConvolutionAlgorithmFactory::NewConvolutionAlgorithm

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 132 · prototype

```
TUniquePtr<IConvolutionAlgorithm> Audio::IConvolutionAlgorithmFactory::NewConvolutionAlgorithm(const FConvolutionSettings & InSettings)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552389"></a>

## Audio::FConvolutionFactory::NewConvolutionAlgorithm

Source/Runtime/SignalProcessing/Public/DSP/ConvolutionAlgorithm.h, строка 153 · prototype

```
TUniquePtr<IConvolutionAlgorithm> Audio::FConvolutionFactory::NewConvolutionAlgorithm(const FConvolutionSettings & InSettings,const FName & InAlgorithmFactoryName=AnyAlgorithmFactory)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550747)

Комментарий исходника

```
NewConvolutionAlgorithm

Creates and returns a new ConvolutionAlgorithm. 

@param InSettings - The settings used to create the Convolution algorithm.
@param InAlgorithmFactoryName - If not equal to FConvolutionFactory::AnyAlgorithmFactory, will only uses Convolution algorithm facotry if IConvolutionAlgorithmFactory::GetFactoryName() equals InAlgorithmFactoryName.
@return A TUniquePtr<IConvolutionAlgorithm> to the created Convolution. This pointer can be invalid if an error occured or the fft algorithm could not be created.
```

<a id="sym-1552390"></a>

## Audio::TDeinterleaveView::TChannel::TChannel

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 31 · function

```
Audio::TDeinterleaveView::TChannel::TChannel(TArray<T,InAllocator> & InValues,const int32 InChannelIndex)
```

AST · строки 31–34

```
32 Инициализирует — : Values(InValues) , ChannelIndex(InChannelIndex)
34 Пустое тело функции.
```

<a id="sym-1552391"></a>

## Audio::TDeinterleaveView::TChannelIterator::TChannelIterator

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 62 · function

```
Audio::TDeinterleaveView::TChannelIterator::TChannelIterator(TDeinterleaveView<T> InDeinterleaveView,TArray<T,InAllocator> & InArrayToFill,int32 InChannelIndex)
```

AST · строки 62–74

```
63 Инициализирует — : DeinterleaveView(InDeinterleaveView) , ArrayToFill(InArrayToFill) , ChannelIndex(InChannelIndex)
67 Если (ChannelIndex >= DeinterleaveView.NumChannels)
70   Записывает в ChannelIndex значение ChannelIndexEnd
```

<a id="sym-1552392"></a>

## Audio::TDeinterleaveView::TChannelIterator::operator ++

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 77 · function

```
TChannelIterator & Audio::TDeinterleaveView::TChannelIterator::operator ++()
```

Границы Ctags · строки 77–88

```
79 Если (ChannelIndex != ChannelIndexEnd)
81   Операция — ChannelIndex++
82   Если (ChannelIndex >= DeinterleaveView.NumChannels)
84     Записывает в ChannelIndex значение ChannelIndexEnd
87 Возвращает *this
```

<a id="sym-1552393"></a>

## Audio::TDeinterleaveView::TChannelIterator::operator !=

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 91 · function

```
bool Audio::TDeinterleaveView::TChannelIterator::operator !=(const TChannelIterator & Other) const
```

Результат определяет оператор != для левого операнда Other.ChannelIndex и правого операнда ChannelIndex.

AST · строки 91–94

```
93 Возвращает Other.ChannelIndex != ChannelIndex
```

<a id="sym-1552394"></a>

## Audio::TDeinterleaveView::TChannelIterator::GetChannelIndex

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 97 · function

```
int32 Audio::TDeinterleaveView::TChannelIterator::GetChannelIndex() const
```

AST · строки 97–100

```
99 Возвращает ChannelIndex
```

<a id="sym-1552395"></a>

## Audio::TDeinterleaveView::TChannelIterator::operator *

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 103 · function

```
TChannel<InAllocator> Audio::TDeinterleaveView::TChannelIterator::operator *()
```

AST · строки 103–132

```
105 Если (ChannelIndex == ChannelIndexEnd)
107   Вызывает ArrayToFill.Reset(DeinterleaveView.NumElementsPerChannel)
109 Иначе
112   Вызывает ArrayToFill.Reset(DeinterleaveView.NumElementsPerChannel)
113   Если (DeinterleaveView.NumElementsPerChannel > 0)
115     Вызывает ArrayToFill.AddUninitialized(DeinterleaveView.NumElementsPerChannel)
119   Объявляет — T* ArrayToFillData = ArrayToFill.GetData();
120   Объявляет — const T* InterleavedData = DeinterleaveView.InterleavedArray.GetData();
122   Объявляет — int32 InterleavedPos = ChannelIndex;
123   Цикл — for (int32 OutPos = 0; OutPos < DeinterleaveView.NumElementsPerChannel; OutPos++, InterleavedPos += DeinterleaveView.NumChannels)
125     Записывает в ArrayToFillData[OutPos] значение InterleavedData[InterleavedPos]
131 Возвращает TChannel<InAllocator>(ArrayToFill, ChannelIndex)
```

<a id="sym-1552396"></a>

## Audio::TDeinterleaveView::TDeinterleaveView

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 140 · function

```
Audio::TDeinterleaveView::TDeinterleaveView(TArrayView<const T> InInterleavedArray,int32 InNumChannels)
```

AST · строки 140–148

```
141 Инициализирует — : InterleavedArray(InInterleavedArray) , NumChannels(InNumChannels) , NumElementsPerChannel(0)
145 Вызывает check(InterleavedArray.Num() % NumChannels == 0)
147 Записывает в NumElementsPerChannel значение InterleavedArray.Num() / NumChannels
```

<a id="sym-1552397"></a>

## Audio::TDeinterleaveView::begin

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 152 · function

```
TChannelIterator<InAllocator> Audio::TDeinterleaveView::begin(TArray<T,InAllocator> & InArrayToFill) const
```

AST · строки 152–155

```
154 Возвращает TChannelIterator<InAllocator>(*this, InArrayToFill, 0)
```

<a id="sym-1552398"></a>

## Audio::TDeinterleaveView::end

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 159 · function

```
TChannelIterator<InAllocator> Audio::TDeinterleaveView::end(TArray<T,InAllocator> & InArrayToFill) const
```

AST · строки 159–162

```
161 Возвращает TChannelIterator<InAllocator>(*this, InArrayToFill, TChannelIterator<InAllocator>::ChannelIndexEnd)
```

<a id="sym-1552399"></a>

## Audio::TAutoDeinterleaveView::TAutoDeinterleaveView

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 198 · function

```
Audio::TAutoDeinterleaveView::TAutoDeinterleaveView(TArrayView<const T> InInterleavedArray,TArray<T,InAllocator> & InArrayToFill,int32 InNumChannels)
```

AST · строки 198–201

```
199 Инициализирует — : TDeinterleaveView<T>(InInterleavedArray, InNumChannels) , ArrayToFill(InArrayToFill)
201 Пустое тело функции.
```

<a id="sym-1552400"></a>

## Audio::TAutoDeinterleaveView::begin

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 204 · function

```
TAutoChannelIterator Audio::TAutoDeinterleaveView::begin()
```

AST · строки 204–207

```
206 Возвращает TDeinterleaveView<T>::template begin<InAllocator>(ArrayToFill)
```

<a id="sym-1552401"></a>

## Audio::TAutoDeinterleaveView::end

Source/Runtime/SignalProcessing/Public/DSP/DeinterleaveView.h, строка 210 · function

```
TAutoChannelIterator Audio::TAutoDeinterleaveView::end()
```

AST · строки 210–213

```
212 Возвращает TDeinterleaveView<T>::template end<InAllocator>(ArrayToFill)
```

<a id="sym-1552402"></a>

## Audio::FDelay::FDelay

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 16 · prototype

```
Audio::FDelay::FDelay()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550752)

Комментарий исходника

```
Constructor
```

<a id="sym-1552403"></a>

## Audio::FDelay::~FDelay

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 19 · prototype

```
Audio::FDelay::~FDelay()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550753)

Комментарий исходника

```
Virtual Destructor
```

<a id="sym-1552404"></a>

## Audio::FDelay::Init

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 23 · prototype

```
void Audio::FDelay::Init(const float InSampleRate,const float InBufferLengthSec=2.0f)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550754)

Комментарий исходника

```
Initialization of the delay with given sample rate and max buffer size in samples.
(calls Reset())
```

<a id="sym-1552405"></a>

## Audio::FDelay::Reset

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 27 · prototype

```
void Audio::FDelay::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550755)

Комментарий исходника

```
Resets the delay line state, flushes buffer and resets read/write pointers.
(called by Init())
```

<a id="sym-1552406"></a>

## Audio::FDelay::ResetWithFade

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 28 · prototype

```
void Audio::FDelay::ResetWithFade()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550756)

<a id="sym-1552407"></a>

## Audio::FDelay::SetDelayMsec

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 32 · prototype

```
void Audio::FDelay::SetDelayMsec(const float InDelayMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550757)

Комментарий исходника

```
Sets the delay line length. Will clamp to within range of the max initialized delay line length (won't resize).
```

<a id="sym-1552408"></a>

## Audio::FDelay::SetDelaySamples

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 35 · prototype

```
void Audio::FDelay::SetDelaySamples(const float InDelaySamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550758)

Комментарий исходника

```
Same as SetDelayMsec, except in samples.
```

<a id="sym-1552409"></a>

## Audio::FDelay::SetEasedDelayMsec

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 38 · prototype

```
void Audio::FDelay::SetEasedDelayMsec(const float InDelayMsec,const bool bIsInit=false)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550759)

Комментарий исходника

```
Sets the delay line length but using the internal easing function for smooth delay line interpolation.
```

<a id="sym-1552410"></a>

## Audio::FDelay::SetEaseFactor

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 41 · prototype

```
void Audio::FDelay::SetEaseFactor(const float InEaseFactor)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550760)

Комментарий исходника

```
Sets the easing factor for the delay line's internal exponential interpolator.
```

<a id="sym-1552411"></a>

## Audio::FDelay::SetOutputAttenuationDB

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 44 · prototype

```
void Audio::FDelay::SetOutputAttenuationDB(const float InDelayAttenDB)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550761)

Комментарий исходника

```
Sets the output attenuation in DB
```

<a id="sym-1552412"></a>

## Audio::FDelay::GetDelayLengthSamples

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 47 · function

```
float Audio::FDelay::GetDelayLengthSamples() const
```

AST · строки 47–47

```
47 Возвращает DelayInSamples
```

<a id="sym-1552413"></a>

## Audio::FDelay::Read

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 50 · prototype

```
float Audio::FDelay::Read() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550762)

Комментарий исходника

```
Reads the delay line at current read index without writing or incrementing read/write pointers.
```

<a id="sym-1552414"></a>

## Audio::FDelay::ReadDelayAt

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 53 · prototype

```
float Audio::FDelay::ReadDelayAt(const float InReadMsec) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550763)

Комментарий исходника

```
Reads the delay line at an arbitrary time in Msec without writing or incrementing read/write pointers.
```

<a id="sym-1552415"></a>

## Audio::FDelay::WriteDelayAndInc

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 56 · prototype

```
void Audio::FDelay::WriteDelayAndInc(const float InDelayInput)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550766)

Комментарий исходника

```
Write the input and increment read/write pointers
```

<a id="sym-1552416"></a>

## Audio::FDelay::ProcessAudioSample

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 59 · prototype

```
float Audio::FDelay::ProcessAudioSample(const float InAudio)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550767)

Комментарий исходника

```
Process audio in the delay line, return the delayed value
```

<a id="sym-1552417"></a>

## Audio::FDelay::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 61 · prototype

```
void Audio::FDelay::ProcessAudioBuffer(const float * InAudio,int32 InNumSamples,float * OutAudio)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550768)

<a id="sym-1552418"></a>

## Audio::FDelay::Update

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 65 · prototype

```
void Audio::FDelay::Update(bool bForce=false)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550769)

Комментарий исходника

```
Updates delay line based on any recent changes to settings
```

<a id="sym-1552419"></a>

## Audio::FDelay::ResizeIfNeeded

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 68 · prototype

```
void Audio::FDelay::ResizeIfNeeded(const int32 InNewNumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550770)

Комментарий исходника

```
Updates delay line based on any recent changes to settings
```

<a id="sym-1552420"></a>

## Audio::FDelay::WriteToBuffer

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 107 · prototype

```
void Audio::FDelay::WriteToBuffer(const float InInput)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550764)

<a id="sym-1552421"></a>

## Audio::FDelay::AdvanceIndices

Source/Runtime/SignalProcessing/Public/DSP/Delay.h, строка 108 · prototype

```
void Audio::FDelay::AdvanceIndices()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550765)

<a id="sym-1552422"></a>

## Audio::FDelayStereo::FDelayStereo

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 27 · prototype

```
Audio::FDelayStereo::FDelayStereo()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550771)

<a id="sym-1552423"></a>

## Audio::FDelayStereo::~FDelayStereo

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 28 · prototype

```
Audio::FDelayStereo::~FDelayStereo()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550772)

<a id="sym-1552424"></a>

## Audio::FDelayStereo::Init

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 31 · prototype

```
void Audio::FDelayStereo::Init(const float InSampleRate,const int32 InNumChannels,const float InDelayLengthSec=2.0f)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550781)

Комментарий исходника

```
Initializes the stereo delay with given sample rate and default max delay length
```

<a id="sym-1552425"></a>

## Audio::FDelayStereo::Reset

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 34 · prototype

```
void Audio::FDelayStereo::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550782)

Комментарий исходника

```
Resets the stereo delay state
```

<a id="sym-1552426"></a>

## Audio::FDelayStereo::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 37 · prototype

```
void Audio::FDelayStereo::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550784)

Комментарий исходника

```
Process a single frame of audio
```

<a id="sym-1552427"></a>

## Audio::FDelayStereo::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 40 · prototype

```
void Audio::FDelayStereo::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550785)

Комментарий исходника

```
Process a buffer of audio
```

<a id="sym-1552428"></a>

## Audio::FDelayStereo::SetMode

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 43 · prototype

```
void Audio::FDelayStereo::SetMode(const EStereoDelayMode::Type InMode)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550773)

Комментарий исходника

```
Sets which delay stereo mode to use
```

<a id="sym-1552429"></a>

## Audio::FDelayStereo::GetMode

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 46 · function

```
EStereoDelayMode::Type Audio::FDelayStereo::GetMode() const
```

AST · строки 46–46

```
46 Возвращает DelayMode
```

<a id="sym-1552430"></a>

## Audio::FDelayStereo::SetDelayTimeMsec

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 49 · prototype

```
void Audio::FDelayStereo::SetDelayTimeMsec(const float InDelayTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550774)

Комментарий исходника

```
Sets the delay time in msec.
```

<a id="sym-1552431"></a>

## Audio::FDelayStereo::SetFeedback

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 52 · prototype

```
void Audio::FDelayStereo::SetFeedback(const float InFeedback)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550775)

Комментарий исходника

```
Sets the feedback amount
```

<a id="sym-1552432"></a>

## Audio::FDelayStereo::SetDelayRatio

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 55 · prototype

```
void Audio::FDelayStereo::SetDelayRatio(const float InDelayRatio)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550776)

Комментарий исходника

```
Sets the delay ratio (scales difference between left and right stereo delays)
```

<a id="sym-1552433"></a>

## Audio::FDelayStereo::SetWetLevel

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 58 · prototype

```
void Audio::FDelayStereo::SetWetLevel(const float InWetLevel)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550777)

Комментарий исходника

```
Sets the amount of the effect to mix in the output
```

<a id="sym-1552434"></a>

## Audio::FDelayStereo::SetDryLevel

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 61 · prototype

```
void Audio::FDelayStereo::SetDryLevel(const float InDryLevel)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550778)

Комментарий исходника

```
Sets the amount of the effect to mix in the output
```

<a id="sym-1552435"></a>

## Audio::FDelayStereo::SetFilterEnabled

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 64 · prototype

```
void Audio::FDelayStereo::SetFilterEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550779)

Комментарий исходника

```
Sets whether or not the filter is enabled
```

<a id="sym-1552436"></a>

## Audio::FDelayStereo::SetFilterSettings

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 67 · prototype

```
void Audio::FDelayStereo::SetFilterSettings(EBiquadFilter::Type InFilterType,const float InCutoffFrequency,const float InQ)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550780)

Комментарий исходника

```
Sets the filter settings
```

<a id="sym-1552437"></a>

## Audio::FDelayStereo::UpdateDelays

Source/Runtime/SignalProcessing/Public/DSP/DelayStereo.h, строка 71 · prototype

```
void Audio::FDelayStereo::UpdateDelays()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550783)

Комментарий исходника

```
Updates the delays based on recent parameters
```

<a id="sym-1552438"></a>

## Audio::FDirectedGraphAlgo::BuildDirectedTree

Source/Runtime/SignalProcessing/Public/DSP/DirectedGraphAlgo.h, строка 52 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void Audio::FDirectedGraphAlgo::BuildDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550787)

<a id="sym-1552439"></a>

## Audio::FDirectedGraphAlgo::BuildTransposeDirectedTree

Source/Runtime/SignalProcessing/Public/DSP/DirectedGraphAlgo.h, строка 64 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void Audio::FDirectedGraphAlgo::BuildTransposeDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550788)

<a id="sym-1552440"></a>

## Audio::FDirectedGraphAlgo::DepthFirstTraversal

Source/Runtime/SignalProcessing/Public/DSP/DirectedGraphAlgo.h, строка 79 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void Audio::FDirectedGraphAlgo::DepthFirstTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550789)

<a id="sym-1552441"></a>

## Audio::FDirectedGraphAlgo::BreadthFirstTraversal

Source/Runtime/SignalProcessing/Public/DSP/DirectedGraphAlgo.h, строка 95 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void Audio::FDirectedGraphAlgo::BreadthFirstTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550790)

<a id="sym-1552442"></a>

## Audio::FDirectedGraphAlgo::DepthFirstTopologicalSort

Source/Runtime/SignalProcessing/Public/DSP/DirectedGraphAlgo.h, строка 108 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool Audio::FDirectedGraphAlgo::DepthFirstTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550791)

<a id="sym-1552443"></a>

## Audio::FDirectedGraphAlgo::KahnTopologicalSort

Source/Runtime/SignalProcessing/Public/DSP/DirectedGraphAlgo.h, строка 121 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool Audio::FDirectedGraphAlgo::KahnTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550792)

<a id="sym-1552444"></a>

## Audio::FDirectedGraphAlgo::TarjanStronglyConnectedComponents

Source/Runtime/SignalProcessing/Public/DSP/DirectedGraphAlgo.h, строка 136 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool Audio::FDirectedGraphAlgo::TarjanStronglyConnectedComponents(const TSet<FDirectedEdge> & InEdges,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex=true)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550799)

<a id="sym-1552445"></a>

## Audio::CheckSample

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 30 · function

```
void Audio::CheckSample(float InSample,float Threshold=0.001f)
```

AST · строки 30–36

```
32 Если (InSample > Threshold || InSample < -Threshold)
34   Вызывает UE_LOGF(LogSignalProcessing, Log, "SampleValue Was %.2f", InSample)
```

<a id="sym-1552446"></a>

## Audio::UnderflowClamp

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 40 · function

```
float Audio::UnderflowClamp(const float InValue)
```

AST · строки 40–47

```
42 Если (InValue > -FLT_MIN && InValue < FLT_MIN)
44   Возвращает 0.0f
46 Возвращает InValue
```

<a id="sym-1552447"></a>

## Audio::ConvertToDecibels

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 50 · function

```
float Audio::ConvertToDecibels(const float InLinear,const float InFloor=UE_SMALL_NUMBER)
```

AST · строки 50–53

```
52 Возвращает 20.0f * FMath::LogX(10.0f, FMath::Max(InLinear, InFloor))
```

<a id="sym-1552448"></a>

## Audio::ConvertToLinear

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 56 · function

```
float Audio::ConvertToLinear(const float InDecibels)
```

Возвращает результат FMath::Pow с аргументами 10.0f, InDecibels / 20.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FMath::Pow(10.0f, InDecibels / 20.0f)
```

<a id="sym-1552449"></a>

## Audio::GetGainFromVelocity

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 62 · function

```
float Audio::GetGainFromVelocity(const float InVelocity)
```

AST · строки 62–69

```
64 Если (InVelocity == 0.0f)
66   Возвращает 0.0f
68 Возвращает (InVelocity * InVelocity) / (127.0f * 127.0f)
```

<a id="sym-1552450"></a>

## Audio::FastSin

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 73 · function

```
float Audio::FastSin(const float X)
```

AST · строки 73–76

```
75 Возвращает (4.0f * X) / UE_PI * (1.0f - FMath::Abs(X) / UE_PI)
```

<a id="sym-1552451"></a>

## Audio::FastSin2

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 79 · function

```
float Audio::FastSin2(const float X)
```

AST · строки 79–84

```
81 Объявляет — float X2 = FastSin(X);
82 Записывает в X2 значение 0.225f * (X2* FMath::Abs(X2) - X2) + X2
83 Возвращает X2
```

<a id="sym-1552452"></a>

## Audio::FastSin3

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 89 · function

```
float Audio::FastSin3(const float X)
```

AST · строки 89–95

```
91 Объявляет — const float AbsX = FMath::Abs(X);
92 Объявляет — const float Numerator = 16.0f * X * (UE_PI - AbsX);
93 Объявляет — const float Denominator = 5.0f * UE_PI * UE_PI - 4.0f * AbsX * (UE_PI - AbsX);
94 Возвращает Numerator / Denominator
```

<a id="sym-1552453"></a>

## Audio::FSinOsc2DRotation::FSinOsc2DRotation

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 128 · function

```
Audio::FSinOsc2DRotation::FSinOsc2DRotation(float InStartingPhaseRadians=0.f)
```

AST · строки 128–134

```
130 Записывает в LastPhasePerSample значение -1
131 Записывает в LastPhase значение InStartingPhaseRadians
132 Записывает в QuadDxVec значение VectorZeroFloat()
133 Записывает в QuadDyVec значение VectorZeroFloat()
```

<a id="sym-1552454"></a>

## Audio::FSinOsc2DRotation::GenerateBuffer

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 145 · function

```
void Audio::FSinOsc2DRotation::GenerateBuffer(float SampleRate,float ClampedFrequency,float * Buffer,int32 BufferSampleCount)
```

AST · строки 145–233

```
148 Объявляет — const float PhasePerSample = (ClampedFrequency * (2 * UE_PI)) / (SampleRate);
149 Если (LastPhasePerSample != PhasePerSample)
151   Объявляет — float QuadDx = FMath::Cos(PhasePerSample * 4);
152   Объявляет — float QuadDy = FMath::Sin(PhasePerSample * 4);
154   Записывает в QuadDxVec значение VectorLoadFloat1(&QuadDx)
155   Записывает в QuadDyVec значение VectorLoadFloat1(&QuadDy)
157   Записывает в LastPhasePerSample значение PhasePerSample
160 Объявляет — float* Write = Buffer;
163 Цикл с условием — while (BufferSampleCount)
174   Объявляет — alignas(16) float PhaseSource[4];
175   Записывает в PhaseSource[0] значение LastPhase + 0 * PhasePerSample
176   Записывает в PhaseSource[1] значение LastPhase + 1 * PhasePerSample
177   Записывает в PhaseSource[2] значение LastPhase + 2 * PhasePerSample
178   Записывает в PhaseSource[3] значение LastPhase + 3 * PhasePerSample
180   Объявляет — VectorRegister4Float PhaseVec = VectorLoad(PhaseSource);
181   Объявляет — VectorRegister4Float XVector, YVector;
185   Вызывает VectorSinCos(&YVector, &XVector, &PhaseVec)
188   Объявляет — VectorRegister4Float LocalDxVec = QuadDxVec;
189   Объявляет — VectorRegister4Float LocalDyVec = QuadDyVec;
191   Объявляет — int32 BlockSampleCount = BufferSampleCount;
192   Если (BlockSampleCount > 480)
193     Записывает в BlockSampleCount значение 480
196   Объявляет — int32 Block4 = BlockSampleCount >> 2;
197   Цикл с условием — while (Block4)
199     Вызывает VectorStore(YVector, Write)
202     Объявляет — VectorRegister4Float NewX = VectorSubtract(VectorMultiply(LocalDxVec, XVector), VectorMultiply(LocalDyVec, YVector));
203     Объявляет — VectorRegister4Float NewY = VectorAdd(VectorMultiply(LocalDyVec, XVector), VectorMultiply(LocalDxVec, YVector));
205     Записывает в XVector значение NewX
206     Записывает в YVector значение NewY
208     Обновляет Write операцией += с 4
209     Операция — Block4--
212   Объявляет — constexpr int32 SIMD_MASK = 0x00000003;
213   Если (BlockSampleCount & SIMD_MASK)
216     Объявляет — alignas(16) float YFloats[4];
217     Вызывает VectorStore(YVector, YFloats)
219     Объявляет — int32 Remn = BlockSampleCount & SIMD_MASK;
220     Цикл — for (int32 i = 0; i < Remn; i++)
222       Записывает в Write[i] значение YFloats[i]
227   Объявляет — float PhaseInRadians = LastPhase + (float)BlockSampleCount * PhasePerSample;
228   Обновляет PhaseInRadians операцией -= с FMath::FloorToFloat(PhaseInRadians / (2 * UE_PI)) * (2 * UE_PI)
229   Записывает в LastPhase значение PhaseInRadians
231   Обновляет BufferSampleCount операцией -= с BlockSampleCount
```

<a id="sym-1552455"></a>

## Audio::FastTanh

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 242 · function

```
float Audio::FastTanh(float X)
```

AST · строки 242–248

```
244 Если (X < -3)
244   Возвращает -1.0f
245 Если (X > 3)
245   Возвращает 1.0f
246 Объявляет — const float InputSquared = X*X;
247 Возвращает X*(27.0f + InputSquared) / (27.0f + 9.0f * InputSquared)
```

<a id="sym-1552456"></a>

## Audio::FastTan

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 251 · function

```
float Audio::FastTan(float X)
```

AST · строки 251–256

```
253 Объявляет — const float Num = X * (1.0f - FMath::Abs(X) / UE_PI);
254 Объявляет — const float Den = (X + 0.5f * UE_PI) * (1.0f - FMath::Abs(X + 0.5f * UE_PI) / UE_PI);
255 Возвращает Num / Den
```

<a id="sym-1552457"></a>

## Audio::GetBipolar

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 259 · function

```
float Audio::GetBipolar(const float X)
```

AST · строки 259–262

```
261 Возвращает 2.0f * X - 1.0f
```

<a id="sym-1552458"></a>

## Audio::GetUnipolar

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 265 · function

```
float Audio::GetUnipolar(const float X)
```

AST · строки 265–268

```
267 Возвращает 0.5f * X + 0.5f
```

<a id="sym-1552459"></a>

## Audio::ConvertBipolarBufferToUnipolar

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 272 · function

```
void Audio::ConvertBipolarBufferToUnipolar(float * InAlignedBuffer,int32 NumSamples)
```

AST · строки 272–287

```
275 Вызывает check(NumSamples % 4 == 0)
277 Объявляет — const VectorRegister4Float Half = VectorSetFloat1(0.5f);
280 Цикл — for(int32 i = NumSamples / 4; i; --i, InAlignedBuffer += 4)
282   Объявляет — VectorRegister4Float V = VectorLoad(InAlignedBuffer);
283   Записывает в V значение VectorMultiply(V, Half)
284   Записывает в V значение VectorAdd(V, Half)
285   Вызывает VectorStore(V, InAlignedBuffer)
```

<a id="sym-1552460"></a>

## Audio::IsAudioBufferSilent

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 289 · function

```
bool Audio::IsAudioBufferSilent(const float * AudioBuffer,const int32 NumSamples)
```

AST · строки 289–325

```
291 Объявляет — bool bIsSilent = true;
293 Объявляет — int32 Index = 0;
295 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
296   Объявляет — const int32 SimdNum = NumSamples & 0xFFFFFFF0;
297   Цикл — for (; Index < SimdNum; Index += 16)
299     Объявляет — const VectorRegister4x4Float Samples = VectorLoad16(&AudioBuffer[Index]);
301     Если (VectorAnyGreaterThan(VectorAbs(Samples.val[0]), GlobalVectorConstants::SmallNumber) || VectorAnyGreaterThan(VectorAbs(Samples.val[1]), GlobalVectorConstants::SmallNumber) || VectorAnyGreaterThan(VectorAbs(Samples.val[2]), GlobalVectorConstants::SmallNumber) || VectorAnyGreaterThan(VectorAbs(Samples.val[3]), GlobalVectorConstants::SmallNumber))
306       Записывает в bIsSilent значение false
307       Записывает в Index значение INT_MAX
308       Выходит из ближайшего цикла или switch — break;
314 Цикл — for (; Index < NumSamples; ++Index)
317   Если (FMath::Abs(AudioBuffer[Index]) > UE_SMALL_NUMBER)
319     Записывает в bIsSilent значение false
320     Выходит из ближайшего цикла или switch — break;
324 Возвращает bIsSilent
```

<a id="sym-1552461"></a>

## Audio::GetFrequencyFromMidi

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 328 · function

```
float Audio::GetFrequencyFromMidi(const float InMidiNote)
```

AST · строки 328–331

```
330 Возвращает 440.0f * FMath::Pow(2.0f, (InMidiNote - 69.0f) / 12.0f)
```

<a id="sym-1552462"></a>

## Audio::GetLogFrequencyClamped

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 334 · function

```
float Audio::GetLogFrequencyClamped(const float InValue,const FVector2D & Domain,const FVector2D & Range)
```

AST · строки 334–356

```
337 Если (InValue <= Domain.X)
339   Возвращает UE_REAL_TO_FLOAT(Range.X)
342 Если (InValue >= Domain.Y)
344   Возвращает UE_REAL_TO_FLOAT(Range.Y)
348 Если (FMath::IsNaN(InValue))
350   Возвращает UE_REAL_TO_FLOAT(Range.X)
353 Объявляет — const FVector2D RangeLog(FMath::Max(FMath::Loge(Range.X), UE_SMALL_NUMBER), FMath::Min(FMath::Loge(Range.Y), UE_BIG_NUMBER));
354 Объявляет — const float FreqLinear = (float)FMath::GetMappedRangeValueUnclamped(Domain, RangeLog, (FVector2D::FReal)InValue);
355 Возвращает FMath::Exp(FreqLinear)
```

<a id="sym-1552463"></a>

## Audio::GetLinearFrequencyClamped

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 359 · function

```
float Audio::GetLinearFrequencyClamped(const float InFrequencyValue,const FVector2D & Domain,const FVector2D & Range)
```

AST · строки 359–381

```
362 Если (InFrequencyValue <= Range.X)
364   Возвращает UE_REAL_TO_FLOAT(Domain.X)
367 Если (InFrequencyValue >= Range.Y)
369   Возвращает UE_REAL_TO_FLOAT(Domain.Y)
373 Если (FMath::IsNaN(InFrequencyValue))
375   Возвращает UE_REAL_TO_FLOAT(Domain.X)
378 Объявляет — const FVector2D RangeLog(FMath::Max(FMath::Loge(Range.X), UE_SMALL_NUMBER), FMath::Min(FMath::Loge(Range.Y), UE_BIG_NUMBER));
379 Объявляет — const FVector2D::FReal FrequencyLog = FMath::Loge(InFrequencyValue);
380 Возвращает UE_REAL_TO_FLOAT(FMath::GetMappedRangeValueUnclamped(RangeLog, Domain, FrequencyLog))
```

<a id="sym-1552464"></a>

## Audio::GetMidiFromFrequency

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 384 · function

```
float Audio::GetMidiFromFrequency(const float InFrequency)
```

AST · строки 384–387

```
386 Возвращает 69.0f + 12.0f * FMath::LogX(2.0f, InFrequency / 440.0f)
```

<a id="sym-1552465"></a>

## Audio::GetMidiFromFrequency

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 390 · function

```
float Audio::GetMidiFromFrequency(const float InFrequency,const float TuningFrequency)
```

AST · строки 390–397

```
392 Если (TuningFrequency <= 0.f)
394   Возвращает 0.f
396 Возвращает 69.0f + 12.0f * FMath::LogX(2.0f, InFrequency / TuningFrequency)
```

<a id="sym-1552466"></a>

## Audio::GetPitchScaleFromMIDINote

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 400 · function

```
float Audio::GetPitchScaleFromMIDINote(int32 BaseMidiNote,int32 TargetMidiNote)
```

AST · строки 400–406

```
402 Объявляет — const float BaseFrequency = GetFrequencyFromMidi(FMath::Clamp((float)BaseMidiNote, 0.0f, 127.0f));
403 Объявляет — const float TargetFrequency = 440.0f * FMath::Pow(2.0f, ((float)TargetMidiNote - 69.0f) / 12.0f);
404 Объявляет — const float PitchScale = TargetFrequency / BaseFrequency;
405 Возвращает PitchScale
```

<a id="sym-1552467"></a>

## Audio::GetFrequencyMultiplier

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 409 · function

```
float Audio::GetFrequencyMultiplier(const float InPitchSemitones)
```

AST · строки 409–417

```
411 Если (InPitchSemitones == 0.0f)
413   Возвращает 1.0f
416 Возвращает FMath::Pow(2.0f, InPitchSemitones / 12.0f)
```

<a id="sym-1552468"></a>

## Audio::GetSemitones

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 420 · function

```
float Audio::GetSemitones(const float InMultiplier)
```

AST · строки 420–427

```
422 Если (InMultiplier <= 0.0f)
424   Возвращает 12.0f * FMath::Log2(UE_SMALL_NUMBER)
426 Возвращает 12.0f * FMath::Log2(InMultiplier)
```

<a id="sym-1552469"></a>

## Audio::GetStereoPan

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 431 · function

```
void Audio::GetStereoPan(const float InLinearPan,float & OutLeft,float & OutRight)
```

AST · строки 431–437

```
433 Объявляет — const float LeftPhase = 0.5f * UE_PI * (0.5f * (InLinearPan + 1.0f) + 1.0f);
434 Объявляет — const float RightPhase = 0.25f * UE_PI * (InLinearPan + 1.0f);
435 Записывает в OutLeft значение FMath::Clamp(FastSin(LeftPhase), 0.0f, 1.0f)
436 Записывает в OutRight значение FMath::Clamp(FastSin(RightPhase), 0.0f, 1.0f)
```

<a id="sym-1552470"></a>

## Audio::EncodeMidSide

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 440 · function

```
void Audio::EncodeMidSide(float & LeftChannel,float & RightChannel)
```

AST · строки 440–446

```
442 Объявляет — const float Temp = (LeftChannel - RightChannel);
444 Записывает в LeftChannel значение (LeftChannel + RightChannel)
445 Записывает в RightChannel значение Temp
```

<a id="sym-1552471"></a>

## Audio::EncodeMidSide

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 449 · prototype

```
void Audio::EncodeMidSide(const FAlignedFloatBuffer & InLeftChannel,const FAlignedFloatBuffer & InRightChannel,FAlignedFloatBuffer & OutMidChannel,FAlignedFloatBuffer & OutSideChannel)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550800)

Комментарий исходника

```
Encodes a stereo Left/Right signal into a stereo Mid/Side signal
```

<a id="sym-1552472"></a>

## Audio::DecodeMidSide

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 457 · function

```
void Audio::DecodeMidSide(float & MidChannel,float & SideChannel)
```

AST · строки 457–463

```
459 Объявляет — const float Temp = (MidChannel - SideChannel) * 0.5f;
461 Записывает в MidChannel значение (MidChannel + SideChannel) * 0.5f
462 Записывает в SideChannel значение Temp
```

<a id="sym-1552473"></a>

## Audio::DecodeMidSide

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 466 · prototype

```
void Audio::DecodeMidSide(const FAlignedFloatBuffer & InMidChannel,const FAlignedFloatBuffer & InSideChannel,FAlignedFloatBuffer & OutLeftChannel,FAlignedFloatBuffer & OutRightChannel)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550801)

Комментарий исходника

```
Decodes a stereo Mid/Side signal into a stereo Left/Right signal
```

<a id="sym-1552474"></a>

## Audio::GetBandwidthFromQ

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 473 · function

```
float Audio::GetBandwidthFromQ(const float InQ)
```

AST · строки 473–480

```
476 Объявляет — const float Q = FMath::Max(UE_KINDA_SMALL_NUMBER, InQ);
477 Объявляет — const float Arg = 0.5f * ((1.0f / Q) + FMath::Sqrt(1.0f / (Q*Q) + 4.0f));
478 Объявляет — const float OutBandwidth = 2.0f * FMath::LogX(2.0f, Arg);
479 Возвращает OutBandwidth
```

<a id="sym-1552475"></a>

## Audio::GetQFromBandwidth

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 483 · function

```
float Audio::GetQFromBandwidth(const float InBandwidth)
```

AST · строки 483–489

```
485 Объявляет — const float InBandwidthClamped = FMath::Max(UE_KINDA_SMALL_NUMBER, InBandwidth);
486 Объявляет — const float Temp = FMath::Pow(2.0f, InBandwidthClamped);
487 Объявляет — const float OutQ = FMath::Sqrt(Temp) / (Temp - 1.0f);
488 Возвращает OutQ
```

<a id="sym-1552476"></a>

## Audio::QuadraticPeakInterpolation

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 498 · function

```
bool Audio::QuadraticPeakInterpolation(const float InValues[3],float & OutPeakLoc,float & OutPeakValue)
```

AST · строки 498–521

```
500 Объявляет — float Denom = InValues[0] - 2.f * InValues[1] + InValues[2];
502 Если (Denom >= 0.f)
505   Возвращает false
508 Объявляет — float Tmp = InValues[0] - InValues[2];
510 Записывает в OutPeakLoc значение 0.5f * Tmp / Denom
512 Если ((OutPeakLoc > 0.5f) || (OutPeakLoc < -0.5f))
515   Возвращает false
518 Записывает в OutPeakValue значение InValues[1] - 0.25f * Tmp * OutPeakLoc
520 Возвращает true
```

<a id="sym-1552477"></a>

## Audio::LagrangianInterpolation

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 525 · function

```
float Audio::LagrangianInterpolation(const TArray<FVector2D> Points,const float Alpha)
```

AST · строки 525–549

```
527 Объявляет — float Lagrangian = 1.0f;
528 Объявляет — float Output = 0.0f;
530 Объявляет — const int32 NumPoints = Points.Num();
531 Цикл — for (int32 i = 0; i < NumPoints; ++i)
533   Записывает в Lagrangian значение 1.0f
534   Цикл — for (int32 j = 0; j < NumPoints; ++j)
536     Если (i != j)
538       Объявляет — float Denom = UE_REAL_TO_FLOAT(Points[i].X - Points[j].X);
539       Если (FMath::Abs(Denom) < UE_SMALL_NUMBER)
541         Записывает в Denom значение UE_SMALL_NUMBER
543       Обновляет Lagrangian операцией *= с (Alpha - UE_REAL_TO_FLOAT(Points[j].X)) / Denom
546   Обновляет Output операцией += с Lagrangian * UE_REAL_TO_FLOAT(Points[i].Y)
548 Возвращает Output
```

<a id="sym-1552478"></a>

## Audio::FExponentialEase::FExponentialEase

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 555 · function

```
Audio::FExponentialEase::FExponentialEase(float InInitValue=0.0f,float InEaseFactor=0.001f,float InThreshold=UE_KINDA_SMALL_NUMBER)
```

AST · строки 555–563

```
556 Инициализирует — : CurrentValue(InInitValue) , Threshold(InThreshold) , TargetValue(InInitValue) , EaseFactor(InEaseFactor) , OneMinusEase(1.0f - InEaseFactor) , EaseTimesTarget(EaseFactor * InInitValue)
562 Пустое тело функции.
```

<a id="sym-1552479"></a>

## Audio::FExponentialEase::Init

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 565 · function

```
void Audio::FExponentialEase::Init(float InInitValue,float InEaseFactor=0.001f)
```

AST · строки 565–573

```
567 Записывает в CurrentValue значение InInitValue
568 Записывает в TargetValue значение InInitValue
569 Записывает в EaseFactor значение InEaseFactor
571 Записывает в OneMinusEase значение 1.0f - EaseFactor
572 Записывает в EaseTimesTarget значение TargetValue * EaseFactor
```

<a id="sym-1552480"></a>

## Audio::FExponentialEase::IsDone

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 575 · function

```
bool Audio::FExponentialEase::IsDone() const
```

AST · строки 575–578

```
577 Возвращает FMath::Abs(TargetValue - CurrentValue) < Threshold
```

<a id="sym-1552481"></a>

## Audio::FExponentialEase::GetNextValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 580 · function

```
float Audio::FExponentialEase::GetNextValue()
```

AST · строки 580–596

```
582 Если (IsDone())
584   Возвращает CurrentValue
595 Возвращает CurrentValue = OneMinusEase * CurrentValue + EaseTimesTarget
```

<a id="sym-1552482"></a>

## Audio::FExponentialEase::GetNextValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 600 · function

```
float Audio::FExponentialEase::GetNextValue(uint32 NumTicksToJumpAhead)
```

AST · строки 600–609

```
602 Цикл с условием — while (NumTicksToJumpAhead && !IsDone())
604   Записывает в CurrentValue значение OneMinusEase * CurrentValue + EaseTimesTarget
605   Операция — --NumTicksToJumpAhead
608 Возвращает CurrentValue
```

<a id="sym-1552483"></a>

## Audio::FExponentialEase::PeekCurrentValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 611 · function

```
float Audio::FExponentialEase::PeekCurrentValue() const
```

AST · строки 611–614

```
613 Возвращает CurrentValue
```

<a id="sym-1552484"></a>

## Audio::FExponentialEase::SetEaseFactor

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 616 · function

```
void Audio::FExponentialEase::SetEaseFactor(const float InEaseFactor)
```

AST · строки 616–620

```
618 Записывает в EaseFactor значение InEaseFactor
619 Записывает в OneMinusEase значение 1.0f - EaseFactor
```

<a id="sym-1552485"></a>

## Audio::FExponentialEase::operator =

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 622 · function

```
void Audio::FExponentialEase::operator =(const float & InValue)
```

Передаёт управление SetValue с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 622–625

```
624 Вызывает SetValue(InValue)
```

<a id="sym-1552486"></a>

## Audio::FExponentialEase::SetValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 627 · function

```
void Audio::FExponentialEase::SetValue(const float InValue,const bool bIsInit=false)
```

AST · строки 627–635

```
629 Записывает в TargetValue значение InValue
630 Записывает в EaseTimesTarget значение EaseFactor * TargetValue
631 Если (bIsInit)
633   Записывает в CurrentValue значение TargetValue
```

<a id="sym-1552487"></a>

## Audio::FExponentialEase::GetFactorForTau

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 639 · function

```
float Audio::FExponentialEase::GetFactorForTau(float InTau,float InSampleRate)
```

AST · строки 639–642

```
641 Возвращает 1.0f - FMath::Exp(-1.0f / (InTau * InSampleRate))
```

<a id="sym-1552488"></a>

## Audio::FLinearEase::FLinearEase

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 669 · function

```
Audio::FLinearEase::FLinearEase()
```

AST · строки 669–679

```
670 Инициализирует — : StartValue(0.0f) , CurrentValue(0.0f) , DeltaValue(0.0f) , SampleRate(44100.0f) , DurationTicks(0) , DefaultDurationTicks(0) , CurrentTick(0) , bIsInit(true)
678 Пустое тело функции.
```

<a id="sym-1552489"></a>

## Audio::FLinearEase::~FLinearEase

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 681 · prototype

```
Audio::FLinearEase::~FLinearEase()
```

Явное объявление · строки 681–681

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552490"></a>

## Audio::FLinearEase::IsDone

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 683 · function

```
bool Audio::FLinearEase::IsDone() const
```

Результат определяет оператор >= для левого операнда CurrentTick и правого операнда DurationTicks.

AST · строки 683–686

```
685 Возвращает CurrentTick >= DurationTicks
```

<a id="sym-1552491"></a>

## Audio::FLinearEase::Init

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 688 · function

```
void Audio::FLinearEase::Init(float InSampleRate)
```

AST · строки 688–692

```
690 Записывает в SampleRate значение InSampleRate
691 Записывает в bIsInit значение true
```

<a id="sym-1552492"></a>

## Audio::FLinearEase::SetValueRange

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 694 · function

```
void Audio::FLinearEase::SetValueRange(const float Start,const float End,const float InTimeSec)
```

AST · строки 694–699

```
696 Записывает в StartValue значение Start
697 Записывает в CurrentValue значение Start
698 Вызывает SetValue(End, InTimeSec)
```

<a id="sym-1552493"></a>

## Audio::FLinearEase::GetNextValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 701 · function

```
float Audio::FLinearEase::GetNextValue()
```

AST · строки 701–712

```
703 Если (IsDone())
705   Возвращает CurrentValue
708 Записывает в CurrentValue значение DeltaValue * (float)CurrentTick / (float)DurationTicks + StartValue
710 Операция — ++CurrentTick
711 Возвращает CurrentValue
```

<a id="sym-1552494"></a>

## Audio::FLinearEase::GetNextValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 716 · function

```
float Audio::FLinearEase::GetNextValue(int32 NumTicksToJumpAhead)
```

AST · строки 716–727

```
718 Если (IsDone())
720   Возвращает CurrentValue
723 Записывает в CurrentTick значение FMath::Min(CurrentTick + NumTicksToJumpAhead, DurationTicks)
724 Записывает в CurrentValue значение DeltaValue * (float)CurrentTick / (float)DurationTicks + StartValue
726 Возвращает CurrentValue
```

<a id="sym-1552495"></a>

## Audio::FLinearEase::PeekCurrentValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 729 · function

```
float Audio::FLinearEase::PeekCurrentValue() const
```

AST · строки 729–732

```
731 Возвращает CurrentValue
```

<a id="sym-1552496"></a>

## Audio::FLinearEase::SetValueInterrupt

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 736 · function

```
void Audio::FLinearEase::SetValueInterrupt(const float InValue)
```

AST · строки 736–749

```
738 Если (IsDone())
740   Записывает в CurrentValue значение InValue
742 Иначе
744   Записывает в DurationTicks значение DurationTicks - CurrentTick
745   Записывает в CurrentTick значение 0
746   Записывает в DeltaValue значение InValue - CurrentValue
747   Записывает в StartValue значение CurrentValue
```

<a id="sym-1552497"></a>

## Audio::FLinearEase::SetValue

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 751 · function

```
void Audio::FLinearEase::SetValue(const float InValue,float InTimeSec=0.0f)
```

AST · строки 751–773

```
753 Если (bIsInit)
755   Записывает в bIsInit значение false
756   Записывает в DurationTicks значение 0
758 Иначе
760   Записывает в DurationTicks значение (int32)(SampleRate * InTimeSec)
762 Записывает в CurrentTick значение 0
764 Если (DurationTicks == 0)
766   Записывает в CurrentValue значение InValue
768 Иначе
770   Записывает в DeltaValue значение InValue - CurrentValue
771   Записывает в StartValue значение CurrentValue
```

<a id="sym-1552498"></a>

## Audio::TParams::TParams

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 791 · function

```
Audio::TParams::TParams()
```

AST · строки 791–793

```
792 Инициализирует — : bChanged(false)
793 Пустое тело функции.
```

<a id="sym-1552499"></a>

## Audio::TParams::SetParams

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 796 · function

```
void Audio::TParams::SetParams(const T & InParams)
```

AST · строки 796–801

```
798 Объявляет — FScopeLock Lock(&CritSect);
799 Записывает в bChanged значение true
800 Записывает в CurrentParams значение InParams
```

<a id="sym-1552500"></a>

## Audio::TParams::GetParams

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 804 · function

```
bool Audio::TParams::GetParams(T * OutParamsCopy)
```

AST · строки 804–814

```
806 Объявляет — FScopeLock Lock(&CritSect);
807 Если (bChanged)
809   Записывает в bChanged значение false
810   Записывает в *OutParamsCopy значение CurrentParams
811   Возвращает true
813 Возвращает false
```

<a id="sym-1552501"></a>

## Audio::TParams::CopyParams

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 816 · function

```
void Audio::TParams::CopyParams(T & OutParamsCopy) const
```

AST · строки 816–820

```
818 Объявляет — FScopeLock Lock(&CritSect);
819 Записывает в OutParamsCopy значение CurrentParams
```

<a id="sym-1552502"></a>

## Audio::DisjointedArrayView::DisjointedArrayView

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 830 · function

```
Audio::DisjointedArrayView::DisjointedArrayView(TArrayView<SampleType> && InFirstBuffer,TArrayView<SampleType> && InSecondBuffer)
```

AST · строки 830–833

```
831 Инициализирует — : FirstBuffer(MoveTemp(InFirstBuffer)) , SecondBuffer(MoveTemp(InSecondBuffer))
833 Пустое тело функции.
```

<a id="sym-1552503"></a>

## Audio::DisjointedArrayView::SplitOtherToMatch

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 836 · function

```
DisjointedArrayView<OtherSampleType> Audio::DisjointedArrayView::SplitOtherToMatch(OtherSampleType * Other,int32 InNum) const
```

AST · строки 836–845

```
838 Вызывает ensure(InNum == Num())
839 Объявляет — const int32 FirstChunkNum = FirstNum();
841 Возвращает DisjointedArrayView<OtherSampleType>( TArrayView<OtherSampleType>(Other, FirstChunkNum) , TArrayView<OtherSampleType>(Other + FirstChunkNum, InNum - FirstChunkNum) )
```

<a id="sym-1552504"></a>

## Audio::DisjointedArrayView::CopyIntoBuffer

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 847 · function

```
int32 Audio::DisjointedArrayView::CopyIntoBuffer(SampleType * InDestination,int32 InNumSamples)
```

AST · строки 847–861

```
849 Вызывает check(InNumSamples >= Num())
850 Объявляет — const int32 FirstCopySize = FirstNum() * sizeof(SampleType);
851 Объявляет — const int32 SecondCopySize = SecondNum() * sizeof(SampleType);
853 Вызывает FMemory::Memcpy(InDestination, FirstBuffer.GetData(), FirstCopySize)
855 Если (SecondCopySize)
857   Вызывает FMemory::Memcpy(InDestination + FirstNum(), SecondBuffer.GetData(), SecondCopySize)
860 Возвращает Num()
```

<a id="sym-1552505"></a>

## Audio::DisjointedArrayView::FirstNum

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 863 · function

```
int32 Audio::DisjointedArrayView::FirstNum() const
```

Возвращает результат FirstBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–863

```
863 Возвращает FirstBuffer.Num()
```

<a id="sym-1552506"></a>

## Audio::DisjointedArrayView::SecondNum

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 864 · function

```
int32 Audio::DisjointedArrayView::SecondNum() const
```

Возвращает результат SecondBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–864

```
864 Возвращает SecondBuffer.Num()
```

<a id="sym-1552507"></a>

## Audio::DisjointedArrayView::Num

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 865 · function

```
int32 Audio::DisjointedArrayView::Num() const
```

AST · строки 865–865

```
865 Возвращает FirstBuffer.Num() + SecondBuffer.Num()
```

<a id="sym-1552508"></a>

## Audio::TCircularAudioBuffer::TCircularAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 889 · function

```
Audio::TCircularAudioBuffer::TCircularAudioBuffer()
```

Передаёт управление SetCapacity с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 889–892

```
891 Вызывает SetCapacity(0)
```

<a id="sym-1552509"></a>

## Audio::TCircularAudioBuffer::TCircularAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 894 · function

```
Audio::TCircularAudioBuffer::TCircularAudioBuffer(const TCircularAudioBuffer<SampleType,Alignment> & InOther)
```

AST · строки 894–897

```
896 Записывает в *this значение InOther
```

<a id="sym-1552510"></a>

## Audio::TCircularAudioBuffer::operator =

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 899 · function

```
TCircularAudioBuffer & Audio::TCircularAudioBuffer::operator =(const TCircularAudioBuffer<SampleType,Alignment> & InOther)
```

Границы Ctags · строки 899–907

```
901 Записывает в InternalBuffer значение InOther.InternalBuffer
902 Записывает в Capacity значение InOther.Capacity
903 Вызывает ReadCounter.Set(InOther.ReadCounter.GetValue())
904 Вызывает WriteCounter.Set(InOther.WriteCounter.GetValue())
906 Возвращает *this
```

<a id="sym-1552511"></a>

## Audio::TCircularAudioBuffer::TCircularAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 910 · function

```
Audio::TCircularAudioBuffer::TCircularAudioBuffer(uint32 InCapacity)
```

Передаёт управление SetCapacity с аргументами InCapacity. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает SetCapacity(InCapacity)
```

<a id="sym-1552512"></a>

## Audio::TCircularAudioBuffer::Reset

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 915 · function

```
void Audio::TCircularAudioBuffer::Reset(uint32 InCapacity=0)
```

Передаёт управление SetCapacity с аргументами InCapacity. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает SetCapacity(InCapacity)
```

<a id="sym-1552513"></a>

## Audio::TCircularAudioBuffer::Empty

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 920 · function

```
void Audio::TCircularAudioBuffer::Empty()
```

AST · строки 920–925

```
922 Вызывает ReadCounter.Set(0)
923 Вызывает WriteCounter.Set(0)
924 Вызывает InternalBuffer.Empty()
```

<a id="sym-1552514"></a>

## Audio::TCircularAudioBuffer::SetCapacity

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 927 · function

```
void Audio::TCircularAudioBuffer::SetCapacity(uint32 InCapacity)
```

AST · строки 927–935

```
929 Вызывает checkf(InCapacity < (uint32)TNumericLimits<int32>::Max(), TEXT("Max capacity for this buffer is 2,147,483,647 samples. Otherwise our index arithmetic will not work."))
930 Записывает в Capacity значение InCapacity + 1
931 Вызывает ReadCounter.Set(0)
932 Вызывает WriteCounter.Set(0)
933 Вызывает InternalBuffer.Reset()
934 Вызывает InternalBuffer.AddZeroed(Capacity)
```

<a id="sym-1552515"></a>

## Audio::TCircularAudioBuffer::Reserve

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 942 · function

```
void Audio::TCircularAudioBuffer::Reserve(uint32 InMinimumCapacity,bool bRetainExistingSamples)
```

AST · строки 942–960

```
944 Если (Capacity <= InMinimumCapacity)
946   Объявляет — uint32 NewCapacity = InMinimumCapacity + 1;
948   Вызывает checkf(NewCapacity < (uint32)TNumericLimits<int32>::Max(), TEXT("Max capacity overflow. Requested %d. Maximum allowed %d"), NewCapacity, TNumericLimits<int32>::Max())
950   Объявляет — uint32 NumToAdd = NewCapacity - Capacity;
951   Вызывает InternalBuffer.AddZeroed(NumToAdd)
952   Записывает в Capacity значение NewCapacity
955 Если (!bRetainExistingSamples)
957   Вызывает ReadCounter.Set(0)
958   Вызывает WriteCounter.Set(0)
```

<a id="sym-1552516"></a>

## Audio::TCircularAudioBuffer::Push

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 963 · function

```
int32 Audio::TCircularAudioBuffer::Push(TArrayView<const SampleType> InBuffer)
```

AST · строки 963–966

```
965 Возвращает Push(InBuffer.GetData(), InBuffer.Num())
```

<a id="sym-1552517"></a>

## Audio::TCircularAudioBuffer::Push

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 971 · function

```
int32 Audio::TCircularAudioBuffer::Push(const SampleType * InBuffer,uint32 NumSamples)
```

AST · строки 971–986

```
973 Объявляет — SampleType* DestBuffer = InternalBuffer.GetData();
974 Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
975 Объявляет — const uint32 WriteIndex = WriteCounter.GetValue();
977 Объявляет — int32 NumToCopy = FMath::Min<int32>(NumSamples, Remainder());
978 Объявляет — const int32 NumToWrite = FMath::Min<int32>(NumToCopy, Capacity - WriteIndex);
980 Вызывает FMemory::Memcpy(&DestBuffer[WriteIndex], InBuffer, NumToWrite * sizeof(SampleType))
981 Вызывает FMemory::Memcpy(&DestBuffer[0], &InBuffer[NumToWrite], (NumToCopy - NumToWrite) * sizeof(SampleType))
983 Вызывает WriteCounter.Set((WriteIndex + NumToCopy) % Capacity)
985 Возвращает NumToCopy
```

<a id="sym-1552518"></a>

## Audio::TCircularAudioBuffer::PushZeros

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 990 · function

```
int32 Audio::TCircularAudioBuffer::PushZeros(uint32 NumSamplesOfZeros)
```

AST · строки 990–1005

```
992 Объявляет — SampleType* DestBuffer = InternalBuffer.GetData();
993 Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
994 Объявляет — const uint32 WriteIndex = WriteCounter.GetValue();
996 Объявляет — int32 NumToZeroEnd = FMath::Min<int32>(NumSamplesOfZeros, Remainder());
997 Объявляет — const int32 NumToZeroBegin = FMath::Min<int32>(NumToZeroEnd, Capacity - WriteIndex);
999 Вызывает FMemory::Memzero(&DestBuffer[WriteIndex], NumToZeroBegin * sizeof(SampleType))
1000 Вызывает FMemory::Memzero(&DestBuffer[0], (NumToZeroEnd - NumToZeroBegin) * sizeof(SampleType))
1002 Вызывает WriteCounter.Set((WriteIndex + NumToZeroEnd) % Capacity)
1004 Возвращает NumToZeroEnd
```

<a id="sym-1552519"></a>

## Audio::TCircularAudioBuffer::Push

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1009 · function

```
bool Audio::TCircularAudioBuffer::Push(const SampleType & InElement)
```

AST · строки 1009–1026

```
1011 Если (Remainder() == 0)
1013   Возвращает false
1015 Иначе
1017   Объявляет — SampleType* DestBuffer = InternalBuffer.GetData();
1018   Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
1019   Объявляет — const uint32 WriteIndex = WriteCounter.GetValue();
1021   Записывает в DestBuffer[WriteIndex] значение InElement
1023   Вызывает WriteCounter.Set((WriteIndex + 1) % Capacity)
1024   Возвращает true
```

<a id="sym-1552520"></a>

## Audio::TCircularAudioBuffer::Push

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1028 · function

```
bool Audio::TCircularAudioBuffer::Push(SampleType && InElement)
```

AST · строки 1028–1045

```
1030 Если (Remainder() == 0)
1032   Возвращает false
1034 Иначе
1036   Объявляет — SampleType* DestBuffer = InternalBuffer.GetData();
1037   Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
1038   Объявляет — const uint32 WriteIndex = WriteCounter.GetValue();
1040   Записывает в DestBuffer[WriteIndex] значение MoveTemp(InElement)
1042   Вызывает WriteCounter.Set((WriteIndex + 1) % Capacity)
1043   Возвращает true
```

<a id="sym-1552521"></a>

## Audio::TCircularAudioBuffer::Peek

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1048 · function

```
int32 Audio::TCircularAudioBuffer::Peek(SampleType * OutBuffer,uint32 NumSamples) const
```

AST · строки 1048–1064

```
1050 Объявляет — const SampleType* SrcBuffer = InternalBuffer.GetData();
1051 Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
1052 Объявляет — const uint32 WriteIndex = WriteCounter.GetValue();
1054 Объявляет — int32 NumToCopy = FMath::Min<int32>(NumSamples, Num());
1056 Объявляет — const int32 NumRead = FMath::Min<int32>(NumToCopy, Capacity - ReadIndex);
1057 Вызывает FMemory::Memcpy(OutBuffer, &SrcBuffer[ReadIndex], NumRead * sizeof(SampleType))
1059 Вызывает FMemory::Memcpy(&OutBuffer[NumRead], &SrcBuffer[0], (NumToCopy - NumRead) * sizeof(SampleType))
1061 Вызывает check(NumSamples < ((uint32)TNumericLimits<int32>::Max()))
1063 Возвращает NumToCopy
```

<a id="sym-1552522"></a>

## Audio::TCircularAudioBuffer::PeekInPlace

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1068 · function

```
DisjointedArrayView<const SampleType> Audio::TCircularAudioBuffer::PeekInPlace(uint32 NumSamples) const
```

AST · строки 1068–1082

```
1070 Объявляет — const SampleType* SrcBuffer = InternalBuffer.GetData();
1071 Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
1072 Объявляет — const uint32 WriteIndex = WriteCounter.GetValue();
1074 Объявляет — int32 NumToView = FMath::Min<int32>(NumSamples, Num());
1075 Объявляет — const int32 NumRead = FMath::Min<int32>(NumToView, Capacity - ReadIndex);
1076 Вызывает check(NumSamples < ((uint32)TNumericLimits<int32>::Max()))
1078 Возвращает DisjointedArrayView < const SampleType > ( TArrayView<const SampleType>(SrcBuffer + ReadIndex, NumRead) , TArrayView<const SampleType>(SrcBuffer, (NumToView - NumRead)) )
```

<a id="sym-1552523"></a>

## Audio::TCircularAudioBuffer::Peek

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1086 · function

```
bool Audio::TCircularAudioBuffer::Peek(SampleType & OutElement) const
```

AST · строки 1086–1101

```
1088 Если (Num() == 0)
1090   Возвращает false
1092 Иначе
1094   Объявляет — SampleType* SrcBuffer = InternalBuffer.GetData();
1095   Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
1097   Записывает в OutElement значение SrcBuffer[ReadIndex]
1099   Возвращает true
```

<a id="sym-1552524"></a>

## Audio::TCircularAudioBuffer::Pop

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1105 · function

```
int32 Audio::TCircularAudioBuffer::Pop(SampleType * OutBuffer,uint32 NumSamples)
```

AST · строки 1105–1113

```
1107 Объявляет — int32 NumSamplesRead = Peek(OutBuffer, NumSamples);
1108 Вызывает check(NumSamples < ((uint32)TNumericLimits<int32>::Max()))
1110 Вызывает ReadCounter.Set((ReadCounter.GetValue() + NumSamplesRead) % Capacity)
1112 Возвращает NumSamplesRead
```

<a id="sym-1552525"></a>

## Audio::TCircularAudioBuffer::PopInPlace

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1117 · function

```
DisjointedArrayView<const SampleType> Audio::TCircularAudioBuffer::PopInPlace(uint32 NumSamples)
```

AST · строки 1117–1126

```
1119 Вызывает check(NumSamples < ((uint32)TNumericLimits<int32>::Max()))
1121 Объявляет — DisjointedArrayView<const SampleType> View = PeekInPlace(NumSamples);
1122 Объявляет — const int32 NumSamplesRead = View.Num();
1123 Вызывает ReadCounter.Set((ReadCounter.GetValue() + NumSamplesRead) % Capacity)
1125 Возвращает View
```

<a id="sym-1552526"></a>

## Audio::TCircularAudioBuffer::Pop

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1130 · function

```
int32 Audio::TCircularAudioBuffer::Pop(uint32 NumSamples)
```

AST · строки 1130–1139

```
1132 Вызывает check(NumSamples < ((uint32)TNumericLimits<int32>::Max()))
1134 Объявляет — int32 NumSamplesRead = FMath::Min<int32>(NumSamples, Num());
1136 Вызывает ReadCounter.Set((ReadCounter.GetValue() + NumSamplesRead) % Capacity)
1138 Возвращает NumSamplesRead
```

<a id="sym-1552527"></a>

## Audio::TCircularAudioBuffer::Pop

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1143 · function

```
SampleType Audio::TCircularAudioBuffer::Pop()
```

AST · строки 1143–1154

```
1146 Вызывает check(Num() > 0)
1148 Объявляет — SampleType* SrcBuffer = InternalBuffer.GetData();
1149 Объявляет — const uint32 ReadIndex = ReadCounter.GetValue();
1151 Объявляет — SampleType PoppedValue = MoveTempIfPossible(InternalBuffer[ReadIndex]);
1152 Вызывает ReadCounter.Set((ReadCounter.GetValue() + 1) % Capacity)
1153 Возвращает PoppedValue
```

<a id="sym-1552528"></a>

## Audio::TCircularAudioBuffer::SetNum

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1159 · function

```
void Audio::TCircularAudioBuffer::SetNum(uint32 NumSamples,bool bRetainOldestSamples=false)
```

AST · строки 1159–1177

```
1161 Вызывает check(NumSamples < Capacity)
1163 Если (bRetainOldestSamples)
1165   Вызывает WriteCounter.Set((ReadCounter.GetValue() + NumSamples) % Capacity)
1167 Иначе
1169   Объявляет — int64 ReadCounterNum = ((int32)WriteCounter.GetValue()) - ((int32) NumSamples);
1170   Если (ReadCounterNum < 0)
1172     Записывает в ReadCounterNum значение Capacity + ReadCounterNum
1175   Вызывает ReadCounter.Set(ReadCounterNum)
```

<a id="sym-1552529"></a>

## Audio::TCircularAudioBuffer::Num

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1180 · function

```
uint32 Audio::TCircularAudioBuffer::Num() const
```

AST · строки 1180–1193

```
1182 Объявляет — const int32 ReadIndex = ReadCounter.GetValue();
1183 Объявляет — const int32 WriteIndex = WriteCounter.GetValue();
1185 Если (WriteIndex >= ReadIndex)
1187   Возвращает WriteIndex - ReadIndex
1189 Иначе
1191   Возвращает Capacity - ReadIndex + WriteIndex
```

<a id="sym-1552530"></a>

## Audio::TCircularAudioBuffer::GetCapacity

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1196 · function

```
uint32 Audio::TCircularAudioBuffer::GetCapacity() const
```

AST · строки 1196–1199

```
1198 Возвращает Capacity
```

<a id="sym-1552531"></a>

## Audio::TCircularAudioBuffer::Remainder

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1202 · function

```
uint32 Audio::TCircularAudioBuffer::Remainder() const
```

AST · строки 1202–1205

```
1204 Возвращает Capacity - Num() - 1
```

<a id="sym-1552532"></a>

## Audio::TSample::CheckValidityOfSampleType

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1234 · function

```
void Audio::TSample::CheckValidityOfSampleType()
```

AST · строки 1234–1238

```
1236 Объявляет — constexpr bool bIsTypeValid = !!(TIsFloatingPoint<SampleTypeToCheck>::Value || TIsIntegral<SampleTypeToCheck>::Value);
1237 Операция — static_assert(bIsTypeValid, "Invalid sample type! TSampleRef only supports float or integer values.");
```

<a id="sym-1552533"></a>

## Audio::TSample::CheckValidityOfQ

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1241 · function

```
void Audio::TSample::CheckValidityOfQ()
```

AST · строки 1241–1246

```
1244 Объявляет — constexpr bool bIsTypeValid = !!(TIsFloatingPoint<SampleTypeToCheck>::Value || ((sizeof(SampleTypeToCheck) * 8) > QToCheck));
1245 Операция — static_assert(bIsTypeValid, "Invalid value for Q! TSampleRef only supports float or int types. For int types, Q must be smaller than the number of bits in the int type.");
```

<a id="sym-1552534"></a>

## Audio::TSample::TSample

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1257 · function

```
Audio::TSample::TSample(SampleType & InSample)
```

AST · строки 1257–1262

```
1258 Инициализирует — : Sample(InSample)
1260 Вызывает CheckValidityOfQ<SampleType, Q>()
1261 Вызывает CheckValidityOfSampleType<SampleType>()
```

<a id="sym-1552535"></a>

## Audio::TSample::AsFloat

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1265 · function

```
ReturnType Audio::TSample::AsFloat() const
```

AST · строки 1265–1283

```
1267 Операция — static_assert(TIsFloatingPoint<ReturnType>::Value, "Return type for AsFloat() must be a floating point type.");
1269 Если (TIsFloatingPoint<SampleType>::Value)
1271   Возвращает static_cast<ReturnType>(Sample)
1273 Иначе
1273   Если (TIsIntegral<SampleType>::Value)
1276     Возвращает static_cast<ReturnType>(Sample) / QFactor
1278   Иначе
1280     Вызывает checkNoEntry()
1281     Возвращает static_cast<ReturnType>(Sample)
```

<a id="sym-1552536"></a>

## Audio::TSample::AsFixedPrecisionInt

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1286 · function

```
ReturnType Audio::TSample::AsFixedPrecisionInt()
```

AST · строки 1286–1311

```
1288 Операция — static_assert(TIsIntegral<ReturnType>::Value, "This function must be called with an integer type as ReturnType.");
1289 Вызывает CheckValidityOfQ<ReturnType, ReturnQ>()
1291 Если (TIsIntegral<SampleType>::Value)
1293   Если (Q > ReturnQ)
1295     Возвращает Sample << (Q - ReturnQ)
1297   Иначе
1297     Если (Q < ReturnQ)
1299       Возвращает Sample >> (ReturnQ - Q)
1301     Иначе
1303       Возвращает Sample
1306 Иначе
1306   Если (TIsFloatingPoint<SampleType>::Value)
1308     Объявляет — static constexpr float ReturnQFactor = TGetPower<2, ReturnQ>::Value - 1;
1309     Возвращает (ReturnType)(Sample * ReturnQFactor)
```

<a id="sym-1552537"></a>

## Audio::TSample::operator =

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1314 · function

```
TSample<SampleType,Q> & Audio::TSample::operator =(const OtherSampleType InSample)
```

Границы Ctags · строки 1314–1340

```
1316 Вызывает CheckValidityOfSampleType<OtherSampleType>()
1318 Если (std::is_same_v<SampleType, OtherSampleType>)
1320   Записывает в Sample значение InSample
1321   Возвращает *this
1323 Иначе
1323   Если (TIsIntegral<OtherSampleType>::Value && TIsFloatingPoint<SampleType>::Value)
1326     Записывает в Sample значение ((SampleType)InSample) / QFactor
1327     Возвращает *this
1329   Иначе
1329     Если (TIsFloatingPoint<OtherSampleType>::Value && TIsIntegral<SampleType>::Value)
1332       Записывает в Sample значение static_cast<SampleType>(InSample * QFactor)
1333       Возвращает *this
1335     Иначе
1337       Вызывает checkNoEntry()
1338       Возвращает *this
```

<a id="sym-1552538"></a>

## Audio::operator *

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1343 · function

```
TSample<SampleType,Q> Audio::operator *(const TSample<SampleType,Q> & LHS,const OtherSampleType & RHS)
```

AST · строки 1343–1397

```
1345 Вызывает CheckValidityOfSampleType<OtherSampleType>()
1348 Если (TIsFloatingPoint<SampleType>::Value)
1350   Если (TIsFloatingPoint<OtherSampleType>::Value)
1353     Возвращает LHS.Sample * RHS
1355   Иначе
1355     Если (TIsIntegral<OtherSampleType>::Value)
1358       Объявляет — SampleType FloatRHS = ((SampleType)RHS) / QFactor;
1359       Возвращает LHS.Sample * FloatRHS
1361     Иначе
1363       Вызывает checkNoEntry()
1364       Возвращает LHS.Sample
1369 Иначе
1369   Если (TIsIntegral<SampleType>::Value)
1371     Если (TIsFloatingPoint<OtherSampleType>::Value)
1374       Объявляет — OtherSampleType FloatLHS = ((OtherSampleType)LHS.Sample) / QFactor;
1375       Объявляет — OtherSampleType Result = FMath::Clamp(FloatLHS * RHS, MinValue, MaxValue);
1376       Возвращает static_cast<SampleType>(Result * QFactor)
1378     Иначе
1378       Если (TIsIntegral<OtherSampleType>::Value)
1381         Объявляет — float FloatLHS = ((float)LHS.Sample) / QFactor;
1382         Объявляет — float FloatRHS = ((float)RHS) / QFactor;
1383         Объявляет — float Result = FMath::Clamp(FloatLHS * FloatRHS, MinValue, MaxValue);
1384         Возвращает static_cast<OtherSampleType>(Result * QFactor)
1386       Иначе
1388         Вызывает checkNoEntry()
1389         Возвращает LHS.Sample
1392   Иначе
1394     Вызывает checkNoEntry()
1395     Возвращает LHS.Sample
```

<a id="sym-1552539"></a>

## Audio::TSampleRef::CheckValidityOfSampleType

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1422 · function

```
void Audio::TSampleRef::CheckValidityOfSampleType()
```

AST · строки 1422–1426

```
1424 Объявляет — constexpr bool bIsTypeValid = !!(TIsFloatingPoint<SampleTypeToCheck>::Value || TIsIntegral<SampleTypeToCheck>::Value);
1425 Операция — static_assert(bIsTypeValid, "Invalid sample type! TSampleRef only supports float or integer values.");
```

<a id="sym-1552540"></a>

## Audio::TSampleRef::CheckValidityOfQ

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1429 · function

```
void Audio::TSampleRef::CheckValidityOfQ()
```

AST · строки 1429–1434

```
1432 Объявляет — constexpr bool bIsTypeValid = !!(TIsFloatingPoint<SampleTypeToCheck>::Value || (sizeof(SampleTypeToCheck) * 8) > QToCheck);
1433 Операция — static_assert(bIsTypeValid, "Invalid value for Q! TSampleRef only supports float or int types. For int types, Q must be smaller than the number of bits in the int type.");
```

<a id="sym-1552541"></a>

## Audio::TSampleRef::TSampleRef

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1445 · function

```
Audio::TSampleRef::TSampleRef(SampleType & InSample)
```

AST · строки 1445–1450

```
1446 Инициализирует — : Sample(InSample)
1448 Вызывает CheckValidityOfQ<SampleType, Q>()
1449 Вызывает CheckValidityOfSampleType<SampleType>()
```

<a id="sym-1552542"></a>

## Audio::TSampleRef::AsFloat

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1453 · function

```
ReturnType Audio::TSampleRef::AsFloat() const
```

AST · строки 1453–1471

```
1455 Операция — static_assert(TIsFloatingPoint<ReturnType>::Value, "Return type for AsFloat() must be a floating point type.");
1457 Если (TIsFloatingPoint<SampleType>::Value)
1459   Возвращает static_cast<ReturnType>(Sample)
1461 Иначе
1461   Если (TIsIntegral<SampleType>::Value)
1464     Возвращает static_cast<ReturnType>(Sample) / QFactor
1466   Иначе
1468     Вызывает checkNoEntry()
1469     Возвращает static_cast<ReturnType>(Sample)
```

<a id="sym-1552543"></a>

## Audio::TSampleRef::AsFixedPrecisionInt

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1474 · function

```
ReturnType Audio::TSampleRef::AsFixedPrecisionInt()
```

AST · строки 1474–1500

```
1476 Операция — static_assert(TIsIntegral<ReturnType>::Value, "This function must be called with an integer type as ReturnType.");
1478 Вызывает CheckValidityOfQ<ReturnType, ReturnQ>()
1480 Если (TIsIntegral<SampleType>::Value)
1482   Если (Q > ReturnQ)
1484     Возвращает Sample << (Q - ReturnQ)
1486   Иначе
1486     Если (Q < ReturnQ)
1488       Возвращает Sample >> (ReturnQ - Q)
1490     Иначе
1492       Возвращает Sample
1495 Иначе
1495   Если (TIsFloatingPoint<SampleType>::Value)
1497     Объявляет — static constexpr SampleType ReturnQFactor = TGetPower<2, ReturnQ>::Value - 1;
1498     Возвращает (ReturnType) (Sample * ReturnQFactor)
```

<a id="sym-1552544"></a>

## Audio::TSampleRef::operator =

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1503 · function

```
TSampleRef<SampleType,Q> & Audio::TSampleRef::operator =(const OtherSampleType InSample)
```

Границы Ctags · строки 1503–1529

```
1505 Вызывает CheckValidityOfSampleType<OtherSampleType>()
1507 Если (std::is_same_v<SampleType, OtherSampleType>)
1509   Записывает в Sample значение InSample
1510   Возвращает *this
1512 Иначе
1512   Если (TIsIntegral<OtherSampleType>::Value && TIsFloatingPoint<SampleType>::Value)
1515     Записывает в Sample значение ((SampleType)InSample) / QFactor
1516     Возвращает *this
1518   Иначе
1518     Если (TIsFloatingPoint<OtherSampleType>::Value && TIsIntegral<SampleType>::Value)
1521       Записывает в Sample значение (SampleType)(InSample * QFactor)
1522       Возвращает *this
1524     Иначе
1526       Вызывает checkNoEntry()
1527       Возвращает *this
```

<a id="sym-1552545"></a>

## Audio::operator *

Source/Runtime/SignalProcessing/Public/DSP/Dsp.h, строка 1532 · function

```
SampleType Audio::operator *(const TSampleRef<SampleType> & LHS,const OtherSampleType & RHS)
```

AST · строки 1532–1587

```
1534 Вызывает CheckValidityOfSampleType<OtherSampleType>()
1537 Если (TIsFloatingPoint<SampleType>::Value)
1539   Если (TIsFloatingPoint<OtherSampleType>::Value)
1542     Возвращает LHS.Sample * RHS
1544   Иначе
1544     Если (TIsIntegral<OtherSampleType>::Value)
1547       Объявляет — SampleType FloatRHS = ((SampleType)RHS) / QFactor;
1548       Возвращает LHS.Sample * FloatRHS
1550     Иначе
1552       Вызывает checkNoEntry()
1553       Возвращает LHS.Sample
1558 Иначе
1558   Если (TIsIntegral<SampleType>::Value)
1560     Если (TIsFloatingPoint<OtherSampleType>::Value)
1563       Объявляет — OtherSampleType FloatLHS = ((OtherSampleType)LHS.Sample) / QFactor;
1564       Объявляет — OtherSampleType Result = FMath::Clamp(FloatLHS * RHS, MinValue, MaxValue);
1565       Возвращает static_cast<SampleType>(Result * QFactor)
1567     Иначе
1567       Если (TIsIntegral<OtherSampleType>::Value)
1570         Объявляет — float FloatLHS = ((float)LHS.Sample) / QFactor;
1571         Объявляет — float FloatRHS = ((float)RHS) / QFactor;
1572         Объявляет — float Result = FMath::Clamp(FloatLHS * FloatRHS, MinValue, MaxValue);
1574         Возвращает static_cast<SampleType>(Result * QFactor)
1576       Иначе
1578         Вызывает checkNoEntry()
1579         Возвращает LHS.Sample
1582   Иначе
1584     Вызывает checkNoEntry()
1585     Возвращает LHS.Sample
```

<a id="sym-1552546"></a>

## Audio::FDynamicDelayAPF::FDynamicDelayAPF

Source/Runtime/SignalProcessing/Public/DSP/DynamicDelayAPF.h, строка 23 · prototype

```
Audio::FDynamicDelayAPF::FDynamicDelayAPF(float InG,int32 InMinDelay,int32 InMaxDelay,int32 InMaxNumInternalBufferSamples,float InSampleRate)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550802)

Комментарий исходника

```
InG is the filter coefficient used in the long delay all pass filter.
InMinDelay is the minimum allowable delay of the all pass filter.
InMaxDelay is the maximum allowable delay of the all pass filter.
InMaxNumInternalBufferSamples is the maximum internal block size used internally.
InSampleRate is the current rendering sample rate. Used to convert parameter ease time from seconds to samples.
```

<a id="sym-1552547"></a>

## Audio::FDynamicDelayAPF::~FDynamicDelayAPF

Source/Runtime/SignalProcessing/Public/DSP/DynamicDelayAPF.h, строка 26 · prototype

```
Audio::FDynamicDelayAPF::~FDynamicDelayAPF()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550803)

Комментарий исходника

```
Destructor
```

<a id="sym-1552548"></a>

## Audio::FDynamicDelayAPF::SetG

Source/Runtime/SignalProcessing/Public/DSP/DynamicDelayAPF.h, строка 29 · function

```
void Audio::FDynamicDelayAPF::SetG(float InG)
```

Передаёт управление G.SetValue с аргументами InG, EaseTimeInSec. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает G.SetValue(InG, EaseTimeInSec)
```

<a id="sym-1552549"></a>

## Audio::FDynamicDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/DynamicDelayAPF.h, строка 36 · prototype

```
void Audio::FDynamicDelayAPF::ProcessAudio(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InDelays,FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550804)

Комментарий исходника

```
Processes InSamples through the all pass filter and populates OutSamples with the filter output.
InDelays denotes the per-sample delay of the allpass. It must have an equal number of elements as InSamples
```

<a id="sym-1552550"></a>

## Audio::FDynamicDelayAPF::Reset

Source/Runtime/SignalProcessing/Public/DSP/DynamicDelayAPF.h, строка 39 · prototype

```
void Audio::FDynamicDelayAPF::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550806)

Комментарий исходника

```
Zeros the internal delay line.
```

<a id="sym-1552551"></a>

## Audio::FDynamicDelayAPF::SetEaseTimeInSec

Source/Runtime/SignalProcessing/Public/DSP/DynamicDelayAPF.h, строка 41 · function

```
void Audio::FDynamicDelayAPF::SetEaseTimeInSec(float InEaseTimeInSec)
```

Выполняет присваивание EaseTimeInSec из InEaseTimeInSec. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в EaseTimeInSec значение InEaseTimeInSec
```

<a id="sym-1552552"></a>

## Audio::FDynamicDelayAPF::ProcessAudioBlock

Source/Runtime/SignalProcessing/Public/DSP/DynamicDelayAPF.h, строка 46 · prototype

```
void Audio::FDynamicDelayAPF::ProcessAudioBlock(const float * InSamples,const FAlignedFloatBuffer & InFractionalDelays,const int32 InNum,float * OutSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550805)

Комментарий исходника

```
Process one block of audio.
```

<a id="sym-1552553"></a>

## Audio::FDynamicStateVariableFilter::Init

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 21 · prototype

```
void Audio::FDynamicStateVariableFilter::Init(const float InSampleRate,const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550807)

<a id="sym-1552554"></a>

## Audio::FDynamicStateVariableFilter::Reset

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 22 · prototype

```
void Audio::FDynamicStateVariableFilter::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550808)

<a id="sym-1552555"></a>

## Audio::FDynamicStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 24 · prototype

```
void Audio::FDynamicStateVariableFilter::ProcessAudio(const float * InSamples,float * OutSamples,const int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550812)

<a id="sym-1552556"></a>

## Audio::FDynamicStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 25 · prototype

```
void Audio::FDynamicStateVariableFilter::ProcessAudio(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550813)

<a id="sym-1552557"></a>

## Audio::FDynamicStateVariableFilter::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 27 · prototype

```
void Audio::FDynamicStateVariableFilter::SetFrequency(const float InFrequency)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550818)

<a id="sym-1552558"></a>

## Audio::FDynamicStateVariableFilter::SetQ

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 28 · prototype

```
void Audio::FDynamicStateVariableFilter::SetQ(const float InQ)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550819)

<a id="sym-1552559"></a>

## Audio::FDynamicStateVariableFilter::SetGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 29 · prototype

```
void Audio::FDynamicStateVariableFilter::SetGain(const float InGain)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550820)

<a id="sym-1552560"></a>

## Audio::FDynamicStateVariableFilter::SetFilterType

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 30 · prototype

```
void Audio::FDynamicStateVariableFilter::SetFilterType(const EDynamicFilterType InFilterType)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550821)

<a id="sym-1552561"></a>

## Audio::FDynamicStateVariableFilter::SetAnalog

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 32 · prototype

```
void Audio::FDynamicStateVariableFilter::SetAnalog(const bool bInAnalog)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550822)

<a id="sym-1552562"></a>

## Audio::FDynamicStateVariableFilter::SetAttackTime

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 33 · prototype

```
void Audio::FDynamicStateVariableFilter::SetAttackTime(const float InAttackTime)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550823)

<a id="sym-1552563"></a>

## Audio::FDynamicStateVariableFilter::SetReleaseTime

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 34 · prototype

```
void Audio::FDynamicStateVariableFilter::SetReleaseTime(const float InReleaseTime)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550824)

<a id="sym-1552564"></a>

## Audio::FDynamicStateVariableFilter::SetThreshold

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 35 · prototype

```
void Audio::FDynamicStateVariableFilter::SetThreshold(const float InThresholdDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550825)

<a id="sym-1552565"></a>

## Audio::FDynamicStateVariableFilter::SetEnvMode

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 36 · prototype

```
void Audio::FDynamicStateVariableFilter::SetEnvMode(const EPeakMode::Type InMode)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550826)

<a id="sym-1552566"></a>

## Audio::FDynamicStateVariableFilter::SetDynamicRange

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 37 · prototype

```
void Audio::FDynamicStateVariableFilter::SetDynamicRange(const float InDynamicRange)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550827)

<a id="sym-1552567"></a>

## Audio::FDynamicStateVariableFilter::SetRatio

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 38 · prototype

```
void Audio::FDynamicStateVariableFilter::SetRatio(const float InRatio)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550828)

<a id="sym-1552568"></a>

## Audio::FDynamicStateVariableFilter::SetKnee

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 39 · prototype

```
void Audio::FDynamicStateVariableFilter::SetKnee(const float InKnee)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550829)

<a id="sym-1552569"></a>

## Audio::FDynamicStateVariableFilter::GetGainReduction

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 41 · prototype

```
float Audio::FDynamicStateVariableFilter::GetGainReduction()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550830)

<a id="sym-1552570"></a>

## Audio::FDynamicStateVariableFilter::FSVFState::ProcessSample

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 103 · prototype

```
void Audio::FDynamicStateVariableFilter::FSVFState::ProcessSample(const FSVFCoefficients & Coeffs,const float InSample)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550831)

<a id="sym-1552571"></a>

## Audio::FDynamicStateVariableFilter::ProcessBell

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 119 · prototype

```
void Audio::FDynamicStateVariableFilter::ProcessBell(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550814)

<a id="sym-1552572"></a>

## Audio::FDynamicStateVariableFilter::ProcessLowShelf

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 120 · prototype

```
void Audio::FDynamicStateVariableFilter::ProcessLowShelf(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550815)

<a id="sym-1552573"></a>

## Audio::FDynamicStateVariableFilter::ProcessHighShelf

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 121 · prototype

```
void Audio::FDynamicStateVariableFilter::ProcessHighShelf(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550816)

<a id="sym-1552574"></a>

## Audio::FDynamicStateVariableFilter::UpdateSettings

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 123 · prototype

```
void Audio::FDynamicStateVariableFilter::UpdateSettings()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550809)

<a id="sym-1552575"></a>

## Audio::FDynamicStateVariableFilter::UpdatePreFilterVariables

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 124 · prototype

```
void Audio::FDynamicStateVariableFilter::UpdatePreFilterVariables()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550810)

<a id="sym-1552576"></a>

## Audio::FDynamicStateVariableFilter::UpdatePostFilterVariables

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 125 · prototype

```
void Audio::FDynamicStateVariableFilter::UpdatePostFilterVariables()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550811)

<a id="sym-1552577"></a>

## Audio::FDynamicStateVariableFilter::CalcGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicStateVariableFilter.h, строка 127 · prototype

```
float Audio::FDynamicStateVariableFilter::CalcGain(const float KeySample)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550817)

<a id="sym-1552578"></a>

## Audio::FDynamicsProcessor::FDynamicsProcessor

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 39 · prototype

```
Audio::FDynamicsProcessor::FDynamicsProcessor()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550832)

<a id="sym-1552579"></a>

## Audio::FDynamicsProcessor::~FDynamicsProcessor

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 40 · prototype

```
Audio::FDynamicsProcessor::~FDynamicsProcessor()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550833)

<a id="sym-1552580"></a>

## Audio::FDynamicsProcessor::Init

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 42 · prototype

```
void Audio::FDynamicsProcessor::Init(const float InSampleRate,const int32 InNumChannels=2)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550834)

<a id="sym-1552581"></a>

## Audio::FDynamicsProcessor::GetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 44 · prototype

```
int32 Audio::FDynamicsProcessor::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550835)

<a id="sym-1552582"></a>

## Audio::FDynamicsProcessor::GetKeyNumChannels

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 45 · prototype

```
int32 Audio::FDynamicsProcessor::GetKeyNumChannels() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550836)

<a id="sym-1552583"></a>

## Audio::FDynamicsProcessor::GetMaxLookaheadMsec

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 46 · prototype

```
float Audio::FDynamicsProcessor::GetMaxLookaheadMsec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1552584"></a>

## Audio::FDynamicsProcessor::SetLookaheadMsec

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 48 · prototype

```
void Audio::FDynamicsProcessor::SetLookaheadMsec(const float InLookAheadMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550838)

<a id="sym-1552585"></a>

## Audio::FDynamicsProcessor::SetAttackTime

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 49 · prototype

```
void Audio::FDynamicsProcessor::SetAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550839)

<a id="sym-1552586"></a>

## Audio::FDynamicsProcessor::SetReleaseTime

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 50 · prototype

```
void Audio::FDynamicsProcessor::SetReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550840)

<a id="sym-1552587"></a>

## Audio::FDynamicsProcessor::SetThreshold

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 51 · prototype

```
void Audio::FDynamicsProcessor::SetThreshold(const float InThresholdDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550841)

<a id="sym-1552588"></a>

## Audio::FDynamicsProcessor::SetRatio

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 52 · prototype

```
void Audio::FDynamicsProcessor::SetRatio(const float InCompressionRatio)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550842)

<a id="sym-1552589"></a>

## Audio::FDynamicsProcessor::SetKneeBandwidth

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 53 · prototype

```
void Audio::FDynamicsProcessor::SetKneeBandwidth(const float InKneeBandwidthDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550843)

<a id="sym-1552590"></a>

## Audio::FDynamicsProcessor::SetInputGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 54 · prototype

```
void Audio::FDynamicsProcessor::SetInputGain(const float InInputGainDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550844)

<a id="sym-1552591"></a>

## Audio::FDynamicsProcessor::SetKeyAudition

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 55 · prototype

```
void Audio::FDynamicsProcessor::SetKeyAudition(const bool InAuditionEnabled)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550845)

<a id="sym-1552592"></a>

## Audio::FDynamicsProcessor::SetKeyGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 56 · prototype

```
void Audio::FDynamicsProcessor::SetKeyGain(const float InKeyGain)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550846)

<a id="sym-1552593"></a>

## Audio::FDynamicsProcessor::SetKeyHighshelfCutoffFrequency

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 57 · prototype

```
void Audio::FDynamicsProcessor::SetKeyHighshelfCutoffFrequency(const float InCutoffFreq)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550847)

<a id="sym-1552594"></a>

## Audio::FDynamicsProcessor::SetKeyHighshelfEnabled

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 58 · prototype

```
void Audio::FDynamicsProcessor::SetKeyHighshelfEnabled(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550848)

<a id="sym-1552595"></a>

## Audio::FDynamicsProcessor::SetKeyHighshelfGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 59 · prototype

```
void Audio::FDynamicsProcessor::SetKeyHighshelfGain(const float InGainDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550849)

<a id="sym-1552596"></a>

## Audio::FDynamicsProcessor::SetKeyLowshelfCutoffFrequency

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 60 · prototype

```
void Audio::FDynamicsProcessor::SetKeyLowshelfCutoffFrequency(const float InCutoffFreq)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550850)

<a id="sym-1552597"></a>

## Audio::FDynamicsProcessor::SetKeyLowshelfEnabled

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 61 · prototype

```
void Audio::FDynamicsProcessor::SetKeyLowshelfEnabled(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550851)

<a id="sym-1552598"></a>

## Audio::FDynamicsProcessor::SetKeyLowshelfGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 62 · prototype

```
void Audio::FDynamicsProcessor::SetKeyLowshelfGain(const float InGainDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550852)

<a id="sym-1552599"></a>

## Audio::FDynamicsProcessor::SetKeyNumChannels

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 63 · prototype

```
void Audio::FDynamicsProcessor::SetKeyNumChannels(const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550853)

<a id="sym-1552600"></a>

## Audio::FDynamicsProcessor::SetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 64 · prototype

```
void Audio::FDynamicsProcessor::SetNumChannels(const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550857)

<a id="sym-1552601"></a>

## Audio::FDynamicsProcessor::SetOutputGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 65 · prototype

```
void Audio::FDynamicsProcessor::SetOutputGain(const float InOutputGainDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550854)

<a id="sym-1552602"></a>

## Audio::FDynamicsProcessor::SetChannelLinkMode

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 66 · prototype

```
void Audio::FDynamicsProcessor::SetChannelLinkMode(const EDynamicsProcessorChannelLinkMode InLinkMode)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550855)

<a id="sym-1552603"></a>

## Audio::FDynamicsProcessor::SetAnalogMode

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 67 · prototype

```
void Audio::FDynamicsProcessor::SetAnalogMode(const bool bInIsAnalogMode)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550856)

<a id="sym-1552604"></a>

## Audio::FDynamicsProcessor::SetPeakMode

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 68 · prototype

```
void Audio::FDynamicsProcessor::SetPeakMode(const EPeakMode::Type InEnvelopeFollowerModeType)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550858)

<a id="sym-1552605"></a>

## Audio::FDynamicsProcessor::SetProcessingMode

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 69 · prototype

```
void Audio::FDynamicsProcessor::SetProcessingMode(const EDynamicsProcessingMode::Type ProcessingMode)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550859)

<a id="sym-1552606"></a>

## Audio::FDynamicsProcessor::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 71 · prototype

```
void Audio::FDynamicsProcessor::ProcessAudioFrame(const float * InFrame,float * OutFrame,const float * InKeyFrame)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550860)

<a id="sym-1552607"></a>

## Audio::FDynamicsProcessor::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 72 · prototype

```
void Audio::FDynamicsProcessor::ProcessAudioFrame(const float * InFrame,float * OutFrame,const float * InKeyFrame,float * OutGain)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550861)

<a id="sym-1552608"></a>

## Audio::FDynamicsProcessor::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 73 · prototype

```
void Audio::FDynamicsProcessor::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer,const float * InKeyBuffer=nullptr,float * OutEnvelope=nullptr)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550862)

<a id="sym-1552609"></a>

## Audio::FDynamicsProcessor::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 76 · prototype

```
void Audio::FDynamicsProcessor::ProcessAudio(const float * const * const InBuffers,const int32 InNumFrames,float * const * OutBuffers,const float * const * const InKeyBuffers,float * const * OutEnvelopes)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550863)

Комментарий исходника

```
For single channels of audio OR non-interleaved blocks of multichannel audio.
```

<a id="sym-1552610"></a>

## Audio::FDynamicsProcessor::ComputeGain

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 79 · prototype

```
float Audio::FDynamicsProcessor::ComputeGain(const float InEnvFollowerDb)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550867)

<a id="sym-1552611"></a>

## Audio::FDynamicsProcessor::ComputeGains

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 80 · prototype

```
void Audio::FDynamicsProcessor::ComputeGains(float * InEnvFollowerDbOutGain,const int32 InNumSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550868)

<a id="sym-1552612"></a>

## Audio::FDynamicsProcessor::ProcessKeyFrame

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 84 · prototype

```
bool Audio::FDynamicsProcessor::ProcessKeyFrame(const float * InKeyFrame,float * OutFrame,bool bKeyIsInput)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550865)

Комментарий исходника

```
Process key frame, returning true if should continue processing
(Returns false in audition mode and writes straight to output).
```

<a id="sym-1552613"></a>

## Audio::FDynamicsProcessor::IsInProcessingThreshold

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 86 · prototype

```
bool Audio::FDynamicsProcessor::IsInProcessingThreshold(const float InEnvFollowerDb) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550866)

<a id="sym-1552614"></a>

## Audio::FDynamicsProcessor::ProcessAudioDeinterleaveInternal

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 168 · prototype

```
void Audio::FDynamicsProcessor::ProcessAudioDeinterleaveInternal(const float * const * const InBuffers,const int32 InNumFrames,float * const * OutBuffers,const float * const * const InKeyBuffers,float * const * OutEnvelopes)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550864)

Комментарий исходника

```
OutBuffers is also used a temporary buffer for processing the Key.
Thus, OutBuffers must supply enough valid memory to support it's use as a
temporary buffer and needs to have Max(NumInputChannels, NumKeyChannels)
buffers available.
```

<a id="sym-1552615"></a>

## Audio::FDynamicsProcessor::GetNumDelayFrames

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 170 · prototype

```
int32 Audio::FDynamicsProcessor::GetNumDelayFrames() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550869)

<a id="sym-1552616"></a>

## Audio::FDynamicsProcessor::CalculateSlope

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 172 · prototype

```
void Audio::FDynamicsProcessor::CalculateSlope()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550870)

<a id="sym-1552617"></a>

## Audio::FDynamicsProcessor::CalculateKnee

Source/Runtime/SignalProcessing/Public/DSP/DynamicsProcessor.h, строка 174 · prototype

```
void Audio::FDynamicsProcessor::CalculateKnee()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550871)

<a id="sym-1552618"></a>

## Audio::FEqualizer::FEqualizer

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 17 · prototype

```
Audio::FEqualizer::FEqualizer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550872)

Комментарий исходника

```
Constructor
```

<a id="sym-1552619"></a>

## Audio::FEqualizer::~FEqualizer

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 20 · prototype

```
Audio::FEqualizer::~FEqualizer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550873)

Комментарий исходника

```
Destructor
```

<a id="sym-1552620"></a>

## Audio::FEqualizer::Init

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 23 · prototype

```
void Audio::FEqualizer::Init(const float InSampleRate,const int32 InNumBands,const int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550874)

Комментарий исходника

```
Initialize the equalizer
```

<a id="sym-1552621"></a>

## Audio::FEqualizer::SetBandEnabled

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 26 · prototype

```
void Audio::FEqualizer::SetBandEnabled(const int32 InBand,const bool bEnabled)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550875)

Комментарий исходника

```
Sets whether or not the band is enabled
```

<a id="sym-1552622"></a>

## Audio::FEqualizer::SetBandParams

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 29 · prototype

```
void Audio::FEqualizer::SetBandParams(const int32 InBand,const float InFrequency,const float InBandwidth,const float InGainDB)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550876)

Комментарий исходника

```
Sets all params of the band at once
```

<a id="sym-1552623"></a>

## Audio::FEqualizer::SetBandFrequency

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 32 · prototype

```
void Audio::FEqualizer::SetBandFrequency(const int32 InBand,const float InFrequency)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550877)

Комментарий исходника

```
Sets the band frequency
```

<a id="sym-1552624"></a>

## Audio::FEqualizer::SetBandBandwidth

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 35 · prototype

```
void Audio::FEqualizer::SetBandBandwidth(const int32 InBand,const float InBandwidth)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550878)

Комментарий исходника

```
Sets the band resonance (use alternatively to bandwidth)
```

<a id="sym-1552625"></a>

## Audio::FEqualizer::SetBandGainDB

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 38 · prototype

```
void Audio::FEqualizer::SetBandGainDB(const int32 InBand,const float InGainDB)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550879)

Комментарий исходника

```
Sets the band gain in decibels
```

<a id="sym-1552626"></a>

## Audio::FEqualizer::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/EQ.h, строка 41 · prototype

```
void Audio::FEqualizer::ProcessAudioFrame(const float * InAudio,float * OutAudio)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550880)

Комментарий исходника

```
Processes the audio frame (audio frame must have channels equal to that used during initialization)
```

<a id="sym-1552627"></a>

## Audio::FEarlyReflectionsFastSettings::FEarlyReflectionsFastSettings

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 31 · prototype

```
Audio::FEarlyReflectionsFastSettings::FEarlyReflectionsFastSettings()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550882)

<a id="sym-1552628"></a>

## Audio::FEarlyReflectionsFastSettings::operator ==

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 33 · prototype

```
bool Audio::FEarlyReflectionsFastSettings::operator ==(const FEarlyReflectionsFastSettings & Other) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550883)

<a id="sym-1552629"></a>

## Audio::FEarlyReflectionsFastSettings::operator !=

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 35 · prototype

```
bool Audio::FEarlyReflectionsFastSettings::operator !=(const FEarlyReflectionsFastSettings & Other) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550884)

<a id="sym-1552630"></a>

## Audio::FEarlyReflectionsFast::FEarlyReflectionsFast

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 60 · prototype

```
Audio::FEarlyReflectionsFast::FEarlyReflectionsFast(float InSampleRate,int32 InMaxNumInternalBufferSamples,const FEarlyReflectionsFastSettings & InSettings=DefaultSettings)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550885)

Комментарий исходника

```
InMaxNumInternalBufferSamples sets the maximum possible samples in an internal buffer.
```

<a id="sym-1552631"></a>

## Audio::FEarlyReflectionsFast::~FEarlyReflectionsFast

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 61 · prototype

```
Audio::FEarlyReflectionsFast::~FEarlyReflectionsFast()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550886)

<a id="sym-1552632"></a>

## Audio::FEarlyReflectionsFast::SetSettings

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 64 · prototype

```
void Audio::FEarlyReflectionsFast::SetSettings(const FEarlyReflectionsFastSettings & InSettings)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550888)

Комментарий исходника

```
Sets the reverb settings, clamps, applies, and updates
```

<a id="sym-1552633"></a>

## Audio::FEarlyReflectionsFast::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 67 · prototype

```
void Audio::FEarlyReflectionsFast::ProcessAudio(const FAlignedFloatBuffer & InSamples,const int32 InNumChannels,FAlignedFloatBuffer & OutLeftSamples,FAlignedFloatBuffer & OutRightSamples)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550890)

Комментарий исходника

```
Process the single audio frame
```

<a id="sym-1552634"></a>

## Audio::FEarlyReflectionsFast::FlushAudio

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 70 · prototype

```
void Audio::FEarlyReflectionsFast::FlushAudio()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550891)

Комментарий исходника

```
Silence internal audio.
```

<a id="sym-1552635"></a>

## Audio::FEarlyReflectionsFast::ClampSettings

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 73 · prototype

```
void Audio::FEarlyReflectionsFast::ClampSettings(FEarlyReflectionsFastSettings & InOutSettings)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550887)

Комментарий исходника

```
Clamps settings to acceptable values.
```

<a id="sym-1552636"></a>

## Audio::FEarlyReflectionsFast::ApplySettings

Source/Runtime/SignalProcessing/Public/DSP/EarlyReflectionsFast.h, строка 76 · prototype

```
void Audio::FEarlyReflectionsFast::ApplySettings()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550889)

<a id="sym-1552637"></a>

## Audio::IAudioEncoder::IAudioEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 23 · prototype

```
Audio::IAudioEncoder::IAudioEncoder(uint32 AudioBufferSlack,uint32 DataBufferSlack=4096)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551243)

Комментарий исходника

```
Must be constructed with AudioBufferSlack.
Optionally, DataBufferSlack can be called with a different value
depending on how often PushAudio, EncodeIfPossible, or PopData will be called.
```

<a id="sym-1552638"></a>

## Audio::IAudioEncoder::~IAudioEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 24 · prototype

```
Audio::IAudioEncoder::~IAudioEncoder()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551244)

<a id="sym-1552639"></a>

## Audio::IAudioEncoder::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 32 · prototype

```
bool Audio::IAudioEncoder::PushAudio(const float * InBuffer,int32 NumSamples,bool bEncodeIfPossible=true)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551245)

Комментарий исходника

```
Call this function when audio is available. 
If you would like to handle compression on a separate thread or call,
Call this function with bEncodeIfPossible set to false.
Returns true if audio was successfully pushed, false, if the internal buffer is full.
```

<a id="sym-1552640"></a>

## Audio::IAudioEncoder::PopData

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 39 · prototype

```
int32 Audio::IAudioEncoder::PopData(uint8 * OutData,int32 DataSize)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551246)

Комментарий исходника

```
Pop compressed data. If you are using this encoder for streaming over network,
use the size returned by GetCompressedPacketSize().
Returns number of bytes written.
```

<a id="sym-1552641"></a>

## Audio::IAudioEncoder::GetCompressedPacketSize

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 44 · prototype

```
int32 Audio::IAudioEncoder::GetCompressedPacketSize() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552642"></a>

## Audio::IAudioEncoder::EncodeIfPossible

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 50 · prototype

```
bool Audio::IAudioEncoder::EncodeIfPossible()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551247)

Комментарий исходника

```
If you'd like to run audio encoding on a separate thread, use this call.
Otherwise, ensure that bEncodeIfPossible is set to true when you call PushAudio.
```

<a id="sym-1552643"></a>

## Audio::IAudioEncoder::Finalize

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 56 · prototype

```
int64 Audio::IAudioEncoder::Finalize()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551248)

Комментарий исходника

```
Call this once you are finished pushing audio.
Returns the amount of bytes left to pop if positive, and if negative indicates a failiure.
```

<a id="sym-1552644"></a>

## Audio::IAudioEncoder::Init

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 63 · prototype

```
void Audio::IAudioEncoder::Init(const FSoundQualityInfo & InQualityInfo)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551249)

Комментарий исходника

```
Should be called in the constructor of any implementation of IAudioEncoder.
Calls StartFile if necessary.
```

<a id="sym-1552645"></a>

## Audio::IAudioEncoder::SamplesRequiredPerEncode

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 68 · prototype

```
int64 Audio::IAudioEncoder::SamplesRequiredPerEncode() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552646"></a>

## Audio::IAudioEncoder::StartFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 75 · prototype

```
bool Audio::IAudioEncoder::StartFile(const FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutFileStart)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552647"></a>

## Audio::IAudioEncoder::EncodeChunk

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 81 · prototype

```
bool Audio::IAudioEncoder::EncodeChunk(const TArray<float> & InAudio,TArray<uint8> & OutBytes)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552648"></a>

## Audio::IAudioEncoder::EndFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 87 · prototype

```
bool Audio::IAudioEncoder::EndFile(TArray<uint8> & OutBytes)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552649"></a>

## Audio::IAudioEncoder::IAudioEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/IAudioEncoder.h, строка 90 · prototype

```
Audio::IAudioEncoder::IAudioEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1552650"></a>

## FOggVorbisEncoder::FOggVorbisEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OggVorbisEncoder.h, строка 15 · prototype

```
FOggVorbisEncoder::FOggVorbisEncoder(const FSoundQualityInfo & InInfo,int32 AverageBufferCallbackSize)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551503)

<a id="sym-1552651"></a>

## FOggVorbisEncoder::GetCompressedPacketSize

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OggVorbisEncoder.h, строка 18 · prototype

```
int32 FOggVorbisEncoder::GetCompressedPacketSize() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551504)

Комментарий исходника

```
From IAudioEncoder: returns 0, since Ogg Vorbis is not built for networked streaming.
```

<a id="sym-1552652"></a>

## FOggVorbisEncoder::SamplesRequiredPerEncode

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OggVorbisEncoder.h, строка 23 · prototype

```
int64 FOggVorbisEncoder::SamplesRequiredPerEncode() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551505)

Комментарий исходника

```
From IAudioEncoder:
```

<a id="sym-1552653"></a>

## FOggVorbisEncoder::StartFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OggVorbisEncoder.h, строка 24 · prototype

```
bool FOggVorbisEncoder::StartFile(const FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutFileStart)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551506)

<a id="sym-1552654"></a>

## FOggVorbisEncoder::EncodeChunk

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OggVorbisEncoder.h, строка 25 · prototype

```
bool FOggVorbisEncoder::EncodeChunk(const TArray<float> & InAudio,TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551507)

<a id="sym-1552655"></a>

## FOggVorbisEncoder::EndFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OggVorbisEncoder.h, строка 26 · prototype

```
bool FOggVorbisEncoder::EndFile(TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551508)

<a id="sym-1552656"></a>

## FOggVorbisEncoder::FOggVorbisEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OggVorbisEncoder.h, строка 29 · prototype

```
FOggVorbisEncoder::FOggVorbisEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1552657"></a>

## FOpusEncoder::FOpusEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 34 · prototype

```
FOpusEncoder::FOpusEncoder(const FSoundQualityInfo & InInfo,int32 AverageBufferCallbackSize,EOpusFrameSizes InFrameSize=EOpusFrameSizes::MediumLow,EOpusMode InMode=EOpusMode::File)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551519)

<a id="sym-1552658"></a>

## FOpusEncoder::~FOpusEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 35 · prototype

```
FOpusEncoder::~FOpusEncoder()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551520)

<a id="sym-1552659"></a>

## FOpusEncoder::GetCompressedPacketSize

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 37 · prototype

```
int32 FOpusEncoder::GetCompressedPacketSize() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551523)

<a id="sym-1552660"></a>

## FOpusEncoder::SamplesRequiredPerEncode

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 40 · prototype

```
int64 FOpusEncoder::SamplesRequiredPerEncode() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551524)

<a id="sym-1552661"></a>

## FOpusEncoder::StartFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 41 · prototype

```
bool FOpusEncoder::StartFile(const FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutFileStart)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551525)

<a id="sym-1552662"></a>

## FOpusEncoder::EncodeChunk

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 42 · prototype

```
bool FOpusEncoder::EncodeChunk(const TArray<float> & InAudio,TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551526)

<a id="sym-1552663"></a>

## FOpusEncoder::EndFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 43 · prototype

```
bool FOpusEncoder::EndFile(TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551527)

<a id="sym-1552664"></a>

## FOpusEncoder::FOpusEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 46 · prototype

```
FOpusEncoder::FOpusEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1552665"></a>

## FOpusEncoder::GetNumSamplesForEncode

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 48 · prototype

```
int32 FOpusEncoder::GetNumSamplesForEncode(EOpusFrameSizes InFrameSize) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551521)

<a id="sym-1552666"></a>

## FOpusEncoder::GetNumSamplesForPreskip

Source/Runtime/SignalProcessing/Public/DSP/Encoders/OpusEncoder.h, строка 49 · prototype

```
int32 FOpusEncoder::GetNumSamplesForPreskip()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551522)

<a id="sym-1552667"></a>

## FWavEncoder::FWavEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/WavEncoder.h, строка 11 · prototype

```
FWavEncoder::FWavEncoder(const FSoundQualityInfo & InInfo,int32 AudioCallbackSize)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552023)

<a id="sym-1552668"></a>

## FWavEncoder::GetCompressedPacketSize

Source/Runtime/SignalProcessing/Public/DSP/Encoders/WavEncoder.h, строка 13 · prototype

```
int32 FWavEncoder::GetCompressedPacketSize() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552024)

<a id="sym-1552669"></a>

## FWavEncoder::SamplesRequiredPerEncode

Source/Runtime/SignalProcessing/Public/DSP/Encoders/WavEncoder.h, строка 16 · prototype

```
int64 FWavEncoder::SamplesRequiredPerEncode() const
```

[Разбор связанной реализации](symbols-1553.md#sym-1552025)

<a id="sym-1552670"></a>

## FWavEncoder::StartFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/WavEncoder.h, строка 17 · prototype

```
bool FWavEncoder::StartFile(const FSoundQualityInfo & InQualityInfo,TArray<uint8> & OutFileStart)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552029)

<a id="sym-1552671"></a>

## FWavEncoder::EncodeChunk

Source/Runtime/SignalProcessing/Public/DSP/Encoders/WavEncoder.h, строка 18 · prototype

```
bool FWavEncoder::EncodeChunk(const TArray<float> & InAudio,TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552030)

<a id="sym-1552672"></a>

## FWavEncoder::EndFile

Source/Runtime/SignalProcessing/Public/DSP/Encoders/WavEncoder.h, строка 19 · prototype

```
bool FWavEncoder::EndFile(TArray<uint8> & OutBytes)
```

[Разбор связанной реализации](symbols-1553.md#sym-1552031)

<a id="sym-1552673"></a>

## FWavEncoder::FWavEncoder

Source/Runtime/SignalProcessing/Public/DSP/Encoders/WavEncoder.h, строка 24 · prototype

```
FWavEncoder::FWavEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1552674"></a>

## Audio::FEnvelope::FEnvelope

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 27 · prototype

```
Audio::FEnvelope::FEnvelope()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550892)

<a id="sym-1552675"></a>

## Audio::FEnvelope::~FEnvelope

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 28 · prototype

```
Audio::FEnvelope::~FEnvelope()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550893)

<a id="sym-1552676"></a>

## Audio::FEnvelope::Init

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 31 · prototype

```
void Audio::FEnvelope::Init(const float InSampleRate,const int32 InVoiceId=0,FModulationMatrix * InModMatrix=nullptr,const bool bInSimulateAnalog=true)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550894)

Комментарий исходника

```
Initialize the envelope with the given sample rate
```

<a id="sym-1552677"></a>

## Audio::FEnvelope::SetSimulateAnalog

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 34 · prototype

```
void Audio::FEnvelope::SetSimulateAnalog(const bool bInSimulatingAnalog)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550896)

Комментарий исходника

```
Sets the envelope mode
```

<a id="sym-1552678"></a>

## Audio::FEnvelope::SetLegato

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 37 · function

```
void Audio::FEnvelope::SetLegato(const bool bInLegatoMode)
```

Выполняет присваивание bIsLegatoMode из bInLegatoMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bIsLegatoMode значение bInLegatoMode
```

<a id="sym-1552679"></a>

## Audio::FEnvelope::SetRetrigger

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 40 · function

```
void Audio::FEnvelope::SetRetrigger(const bool bInRetrigger)
```

Выполняет присваивание bIsRetriggerMode из bInRetrigger. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bIsRetriggerMode значение bInRetrigger
```

<a id="sym-1552680"></a>

## Audio::FEnvelope::IsRetrigger

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 41 · function

```
bool Audio::FEnvelope::IsRetrigger() const
```

AST · строки 41–41

```
41 Возвращает bIsRetriggerMode
```

<a id="sym-1552681"></a>

## Audio::FEnvelope::Start

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 44 · prototype

```
void Audio::FEnvelope::Start()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550897)

Комментарий исходника

```
Start the envelope, puts envelope in attack state
```

<a id="sym-1552682"></a>

## Audio::FEnvelope::StartLegato

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 47 · prototype

```
void Audio::FEnvelope::StartLegato(const float InNewDepth)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550898)

Комментарий исходника

```
For truly legato envelope logic, we need to know the new sustain gain (if its being changed).
```

<a id="sym-1552683"></a>

## Audio::FEnvelope::StartLegato

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 48 · function

```
void Audio::FEnvelope::StartLegato()
```

Передаёт управление StartLegato с аргументами Depth. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает StartLegato(Depth)
```

<a id="sym-1552684"></a>

## Audio::FEnvelope::Stop

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 51 · prototype

```
void Audio::FEnvelope::Stop()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550899)

Комментарий исходника

```
Stop the envelope, puts in the release state. Can optionally force to off state.
```

<a id="sym-1552685"></a>

## Audio::FEnvelope::Shutdown

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 54 · prototype

```
void Audio::FEnvelope::Shutdown()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550900)

Комментарий исходника

```
Puts envelope into shutdown mode, which is a much faster cutoff than release, but avoids pops
```

<a id="sym-1552686"></a>

## Audio::FEnvelope::Kill

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 57 · prototype

```
void Audio::FEnvelope::Kill()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550901)

Комментарий исходника

```
Kills the envelope (will cause discontinuity)
```

<a id="sym-1552687"></a>

## Audio::FEnvelope::IsDone

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 60 · prototype

```
bool Audio::FEnvelope::IsDone() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550902)

Комментарий исходника

```
Queries if the envelope has finished
```

<a id="sym-1552688"></a>

## Audio::FEnvelope::Reset

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 63 · prototype

```
void Audio::FEnvelope::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550903)

Комментарий исходника

```
Resets the envelope
```

<a id="sym-1552689"></a>

## Audio::FEnvelope::Update

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 66 · prototype

```
void Audio::FEnvelope::Update()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550904)

Комментарий исходника

```
Update the state of the envelope
```

<a id="sym-1552690"></a>

## Audio::FEnvelope::Generate

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 70 · prototype

```
float Audio::FEnvelope::Generate(float * BiasedOutput=nullptr)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550905)

Комментарий исходника

```
Generate the next output value of the envelope.
Optionally outputs the bias output (i.e. -1.0 to 1.0)
```

<a id="sym-1552691"></a>

## Audio::FEnvelope::GetState

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 72 · prototype

```
EEnvelopeState Audio::FEnvelope::GetState() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550895)

<a id="sym-1552692"></a>

## Audio::FEnvelope::SetAttackTime

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 75 · prototype

```
void Audio::FEnvelope::SetAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550906)

Комментарий исходника

```
Sets the envelope attack time in msec
```

<a id="sym-1552693"></a>

## Audio::FEnvelope::SetDecayTime

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 78 · prototype

```
void Audio::FEnvelope::SetDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550907)

Комментарий исходника

```
Sets the envelope decay time in msec
```

<a id="sym-1552694"></a>

## Audio::FEnvelope::SetSustainGain

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 81 · prototype

```
void Audio::FEnvelope::SetSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550908)

Комментарий исходника

```
Sets the envelope sustain gain in linear gain values
```

<a id="sym-1552695"></a>

## Audio::FEnvelope::SetReleaseTime

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 84 · prototype

```
void Audio::FEnvelope::SetReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550909)

Комментарий исходника

```
Sets the envelope release time in msec
```

<a id="sym-1552696"></a>

## Audio::FEnvelope::SetInvert

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 87 · prototype

```
void Audio::FEnvelope::SetInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550910)

Комментарий исходника

```
Inverts the value of envelope output
```

<a id="sym-1552697"></a>

## Audio::FEnvelope::SetBiasInvert

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 90 · prototype

```
void Audio::FEnvelope::SetBiasInvert(const bool bInBiasInvert)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550911)

Комментарий исходника

```
Inverts the value of the biased envelope output
```

<a id="sym-1552698"></a>

## Audio::FEnvelope::SetDepth

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 93 · prototype

```
void Audio::FEnvelope::SetDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550912)

Комментарий исходника

```
Sets the envelope depth.
```

<a id="sym-1552699"></a>

## Audio::FEnvelope::SetBiasDepth

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 96 · prototype

```
void Audio::FEnvelope::SetBiasDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550913)

Комментарий исходника

```
Sets the depth of the bias output.
```

<a id="sym-1552700"></a>

## Audio::FEnvelope::GetModSourceEnv

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 99 · function

```
const FPatchSource Audio::FEnvelope::GetModSourceEnv() const
```

AST · строки 99–99

```
99 Возвращает EnvSource
```

<a id="sym-1552701"></a>

## Audio::FEnvelope::GetModSourceBiasEnv

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 100 · function

```
const FPatchSource Audio::FEnvelope::GetModSourceBiasEnv() const
```

AST · строки 100–100

```
100 Возвращает BiasedEnvSource
```

<a id="sym-1552702"></a>

## Audio::FEnvelope::FEnvData::FEnvData

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 110 · function

```
Audio::FEnvelope::FEnvData::FEnvData()
```

AST · строки 110–115

```
111 Инициализирует — : Coefficient(0.0f) , Offset(0.0f) , TCO(0.0f) , TimeSamples(0.0f)
115 Пустое тело функции.
```

<a id="sym-1552703"></a>

## Audio::FADEnvelope::FADEnvelope

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 172 · function

```
Audio::FADEnvelope::FADEnvelope()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1552704"></a>

## Audio::FADEnvelope::~FADEnvelope

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 173 · prototype

```
Audio::FADEnvelope::~FADEnvelope()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552705"></a>

## Audio::FADEnvelope::Init

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 175 · prototype

```
void Audio::FADEnvelope::Init(int32 InSampleRate)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550914)

<a id="sym-1552706"></a>

## Audio::FADEnvelope::SetAttackTimeSeconds

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 177 · prototype

```
void Audio::FADEnvelope::SetAttackTimeSeconds(float InAttackTimeSeconds)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550915)

<a id="sym-1552707"></a>

## Audio::FADEnvelope::SetDecayTimeSeconds

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 178 · prototype

```
void Audio::FADEnvelope::SetDecayTimeSeconds(float InReleaseTimeSeconds)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550916)

<a id="sym-1552708"></a>

## Audio::FADEnvelope::SetAttackCurveFactor

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 179 · prototype

```
void Audio::FADEnvelope::SetAttackCurveFactor(float InAttackCurve)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550917)

<a id="sym-1552709"></a>

## Audio::FADEnvelope::SetDecayCurveFactor

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 180 · prototype

```
void Audio::FADEnvelope::SetDecayCurveFactor(float InDecayCurve)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550918)

<a id="sym-1552710"></a>

## Audio::FADEnvelope::SetLooping

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 182 · function

```
void Audio::FADEnvelope::SetLooping(bool bInIsLooping)
```

Выполняет присваивание bIsLooping из bInIsLooping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в bIsLooping значение bInIsLooping
```

<a id="sym-1552711"></a>

## Audio::FADEnvelope::IsLooping

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 183 · function

```
bool Audio::FADEnvelope::IsLooping() const
```

AST · строки 183–183

```
183 Возвращает bIsLooping
```

<a id="sym-1552712"></a>

## Audio::FADEnvelope::Attack

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 186 · prototype

```
void Audio::FADEnvelope::Attack()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550919)

Комментарий исходника

```
Call function to trigger a new attack-phase of the envelope generator
```

<a id="sym-1552713"></a>

## Audio::FADEnvelope::GetNextEnvelopeOut

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 189 · prototype

```
void Audio::FADEnvelope::GetNextEnvelopeOut(int32 StartFrame,int32 EndFrame,TArray<int32> & OutFinishedFrames,Audio::AlignedFloatBuffer & OutEnvelope)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550920)

Комментарий исходника

```
Generates an output audio buffer (used for audio-rate envelopes)
```

<a id="sym-1552714"></a>

## Audio::FADEnvelope::GetNextEnvelopeOut

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 192 · prototype

```
void Audio::FADEnvelope::GetNextEnvelopeOut(int32 StartFrame,int32 EndFrame,TArray<int32> & OutFinishedFrames,float & OutEnvelope)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550922)

Комментарий исходника

```
Generates a single float value (used for control-rate envelopes)
```

<a id="sym-1552715"></a>

## Audio::FADEnvelope::GetNextEnvelopeOut

Source/Runtime/SignalProcessing/Public/DSP/Envelope.h, строка 193 · prototype

```
bool Audio::FADEnvelope::GetNextEnvelopeOut(float & OutEnvelope)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550921)

<a id="sym-1552716"></a>

## Audio::FAttackRelease::FAttackRelease

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 43 · prototype

```
Audio::FAttackRelease::FAttackRelease(float InSampleRate,float InAttackTimeMsec,float InReleaseTimeMsec,bool bInIsAnalog)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550926)

Комментарий исходника

```
Construct an FAttackRelease object.

@param InSampleRate - The number of frames per a second.
@param InAttackTimeMsec - The desired attack time in milliseconds.
@param InReleaseTimeMsec - The desired release time in milliseconds.
@param bInIsAnalog - Whether to model analog RC circuits or use digital models.
```

<a id="sym-1552717"></a>

## Audio::FAttackRelease::SetAnalog

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 45 · prototype

```
void Audio::FAttackRelease::SetAnalog(bool bInIsAnalog)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550928)

<a id="sym-1552718"></a>

## Audio::FAttackRelease::SetAttackTime

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 46 · prototype

```
void Audio::FAttackRelease::SetAttackTime(float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550929)

<a id="sym-1552719"></a>

## Audio::FAttackRelease::SetReleaseTime

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 47 · prototype

```
void Audio::FAttackRelease::SetReleaseTime(float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550930)

<a id="sym-1552720"></a>

## Audio::FAttackRelease::GetAnalog

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 50 · function

```
bool Audio::FAttackRelease::GetAnalog() const
```

AST · строки 50–50

```
50 Возвращает bIsAnalog
```

<a id="sym-1552721"></a>

## Audio::FAttackRelease::GetAttackTimeSamples

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 53 · function

```
float Audio::FAttackRelease::GetAttackTimeSamples() const
```

AST · строки 53–53

```
53 Возвращает AttackTimeSamples
```

<a id="sym-1552722"></a>

## Audio::FAttackRelease::GetReleaseTimeSamples

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 56 · function

```
float Audio::FAttackRelease::GetReleaseTimeSamples() const
```

AST · строки 56–56

```
56 Возвращает ReleaseTimeSamples
```

<a id="sym-1552723"></a>

## Audio::FAttackRelease::GetAttackTimeMsec

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 59 · function

```
float Audio::FAttackRelease::GetAttackTimeMsec() const
```

AST · строки 59–59

```
59 Возвращает AttackTimeMsec
```

<a id="sym-1552724"></a>

## Audio::FAttackRelease::GetReleaseTimeMsec

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 62 · function

```
float Audio::FAttackRelease::GetReleaseTimeMsec() const
```

AST · строки 62–62

```
62 Возвращает ReleaseTimeMsec
```

<a id="sym-1552725"></a>

## Audio::FAttackRelease::GetSampleRate

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 65 · function

```
float Audio::FAttackRelease::GetSampleRate() const
```

AST · строки 65–65

```
65 Возвращает SampleRate
```

<a id="sym-1552726"></a>

## Audio::FAttackRelease::SetSampleRate

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 69 · prototype

```
void Audio::FAttackRelease::SetSampleRate(float InSampleRate)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550927)

<a id="sym-1552727"></a>

## Audio::FAttackReleaseSmoother::FAttackReleaseSmoother

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 94 · prototype

```
Audio::FAttackReleaseSmoother::FAttackReleaseSmoother(float InSampleRate,int32 InNumChannels,float InAttackTimeMsec,float InReleaseTimeMsec,bool bInIsAnalog)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550931)

Комментарий исходника

```
Construct an FAttackReleaseSmoother.

@param InSampleRate - The number of samples per a second of incoming data.
@param InNumChannels - The number of input channels. 
@param InAttackTimeMsec - The desired attack time in milliseconds.
@param InReleaseTimeMsec - The desired release time in milliseconds.
@param bInIsAnalog - Whether to model analog RC circuits or use digital models.
```

<a id="sym-1552728"></a>

## Audio::FAttackReleaseSmoother::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 101 · prototype

```
void Audio::FAttackReleaseSmoother::ProcessAudio(const float * InBuffer,int32 InNumFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550932)

Комментарий исходника

```
Process channel interleaved data.

@param InBuffer - Interleaved channel data. 
@param InNumFrames - Number of frames in InBuffer.
```

<a id="sym-1552729"></a>

## Audio::FAttackReleaseSmoother::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 109 · prototype

```
void Audio::FAttackReleaseSmoother::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550933)

Комментарий исходника

```
Process channel interleaved data.

@param InBuffer - Interleaved input data. 
@param InNumFrames - Number of frames in InBuffer.
@param OutBuffer - Output interleaved envelope data. Should be same size as InBuffer.
```

<a id="sym-1552730"></a>

## Audio::FAttackReleaseSmoother::GetEnvelopeValues

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 112 · prototype

```
const TArray<float> & Audio::FAttackReleaseSmoother::GetEnvelopeValues() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550934)

Комментарий исходника

```
Retrieve the final values of the envelope for each channel.
```

<a id="sym-1552731"></a>

## Audio::FAttackReleaseSmoother::SetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 115 · prototype

```
void Audio::FAttackReleaseSmoother::SetNumChannels(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550935)

Комментарий исходника

```
Set the number of input channels
```

<a id="sym-1552732"></a>

## Audio::FAttackReleaseSmoother::Reset

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 117 · prototype

```
void Audio::FAttackReleaseSmoother::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550936)

<a id="sym-1552733"></a>

## Audio::FMeanSquaredFIR::FMeanSquaredFIR

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 137 · prototype

```
Audio::FMeanSquaredFIR::FMeanSquaredFIR(float InSampleRate,int32 InNumChannels,float InWindowTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550937)

Комментарий исходника

```
Construct an FMeanSquaredFIR

@parma InSampleRate - Number of frames per a second.
@param InNumChannels - Number of channels per a frame.
@param InWindowTimeMsec - Number of milliseconds per a mean squared window.
```

<a id="sym-1552734"></a>

## Audio::FMeanSquaredFIR::SetWindowSize

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 140 · prototype

```
void Audio::FMeanSquaredFIR::SetWindowSize(float InWindowTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550938)

Комментарий исходника

```
Set the size of the analysis window.
```

<a id="sym-1552735"></a>

## Audio::FMeanSquaredFIR::SetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 143 · prototype

```
void Audio::FMeanSquaredFIR::SetNumChannels(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550940)

Комментарий исходника

```
Set the number of input channels.
```

<a id="sym-1552736"></a>

## Audio::FMeanSquaredFIR::Reset

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 145 · prototype

```
void Audio::FMeanSquaredFIR::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550939)

<a id="sym-1552737"></a>

## Audio::FMeanSquaredFIR::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 153 · prototype

```
void Audio::FMeanSquaredFIR::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550941)

Комментарий исходника

```
Calculate mean squared per sample.

@param InBuffer - Interleaved input data. 
@param InNumFrames - Number of frames in InBuffer.
@param OutBuffer - Output interleaved data. Should be same size as InBuffer.
```

<a id="sym-1552738"></a>

## Audio::FMeanSquaredIIR::FMeanSquaredIIR

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 178 · prototype

```
Audio::FMeanSquaredIIR::FMeanSquaredIIR(float InSampleRate,int32 InNumChannels,float InWindowTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550942)

Комментарий исходника

```
Construct an FMeanSquaredIIR

@parma InSampleRate - Number of frames per a second.
@param InNumChannels - Number of channels per a frame.
@param InWindowTimeMsec - Number of milliseconds per a mean squared window.
```

<a id="sym-1552739"></a>

## Audio::FMeanSquaredIIR::SetWindowSize

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 181 · prototype

```
void Audio::FMeanSquaredIIR::SetWindowSize(float InWindowTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550943)

Комментарий исходника

```
Set the size of the analysis window.
```

<a id="sym-1552740"></a>

## Audio::FMeanSquaredIIR::SetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 184 · prototype

```
void Audio::FMeanSquaredIIR::SetNumChannels(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550944)

Комментарий исходника

```
Set the number of input channels.
```

<a id="sym-1552741"></a>

## Audio::FMeanSquaredIIR::Reset

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 186 · prototype

```
void Audio::FMeanSquaredIIR::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550945)

<a id="sym-1552742"></a>

## Audio::FMeanSquaredIIR::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 194 · prototype

```
void Audio::FMeanSquaredIIR::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550946)

Комментарий исходника

```
Calculate mean squared per sample.

@param InBuffer - Interleaved input data. 
@param InNumFrames - Number of frames in InBuffer.
@param OutBuffer - Output interleaved data. Should be same size as InBuffer.
```

<a id="sym-1552743"></a>

## Audio::FTruePeak::FTruePeak

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 209 · function

```
Audio::FTruePeak::FTruePeak(int32 InNumChannels)
```

AST · строки 209–216

```
210 Инициализирует — : NumChannels(InNumChannels)
212 Если (InNumChannels > 0)
214   Вызывает Reset()
```

<a id="sym-1552744"></a>

## Audio::FTruePeak::SetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 218 · function

```
void Audio::FTruePeak::SetNumChannels(int32 InNumChannels)
```

AST · строки 218–225

```
220 Если (NumChannels != InNumChannels)
222   Записывает в NumChannels значение InNumChannels
223   Вызывает Reset()
```

<a id="sym-1552745"></a>

## Audio::FTruePeak::Reset

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 227 · prototype

```
void Audio::FTruePeak::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550947)

<a id="sym-1552746"></a>

## Audio::FTruePeak::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 228 · prototype

```
void Audio::FTruePeak::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550948)

<a id="sym-1552747"></a>

## Audio::FEnvelopeFollower::FEnvelopeFollower

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 261 · prototype

```
Audio::FEnvelopeFollower::FEnvelopeFollower()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550949)

Комментарий исходника

```
Construct an envelope follower.
```

<a id="sym-1552748"></a>

## Audio::FEnvelopeFollower::FEnvelopeFollower

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 264 · prototype

```
Audio::FEnvelopeFollower::FEnvelopeFollower(const FEnvelopeFollowerInitParams & InParams)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550950)

Комментарий исходника

```
Construct an envelope follower.
```

<a id="sym-1552749"></a>

## Audio::FEnvelopeFollower::Init

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 267 · prototype

```
void Audio::FEnvelopeFollower::Init(const FEnvelopeFollowerInitParams & InParams)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550951)

Комментарий исходника

```
Initialize the envelope follower.
```

<a id="sym-1552750"></a>

## Audio::FEnvelopeFollower::GetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 270 · prototype

```
int32 Audio::FEnvelopeFollower::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550952)

Комментарий исходника

```
Returns the number of channels per an input frame
```

<a id="sym-1552751"></a>

## Audio::FEnvelopeFollower::GetSampleRate

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 273 · prototype

```
float Audio::FEnvelopeFollower::GetSampleRate() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550953)

Комментарий исходника

```
Returns the number of frames per a second set on initialization
```

<a id="sym-1552752"></a>

## Audio::FEnvelopeFollower::GetAttackTimeMsec

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 276 · prototype

```
float Audio::FEnvelopeFollower::GetAttackTimeMsec() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550954)

Комментарий исходника

```
Returns the envelope follower attack time (how fast the envelope responds to input)
```

<a id="sym-1552753"></a>

## Audio::FEnvelopeFollower::GetReleaseTimeMsec

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 279 · prototype

```
float Audio::FEnvelopeFollower::GetReleaseTimeMsec() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550955)

Комментарий исходника

```
Returns the envelope follower release time (how slow the envelope dampens from input)
```

<a id="sym-1552754"></a>

## Audio::FEnvelopeFollower::GetAnalog

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 282 · prototype

```
bool Audio::FEnvelopeFollower::GetAnalog() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550956)

Комментарий исходника

```
Returns whether or not to use analog or digital time constants
```

<a id="sym-1552755"></a>

## Audio::FEnvelopeFollower::GetMode

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 285 · prototype

```
EPeakMode::Type Audio::FEnvelopeFollower::GetMode() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550957)

Комментарий исходника

```
Returns the input mode of the envelope follower
```

<a id="sym-1552756"></a>

## Audio::FEnvelopeFollower::SetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 288 · prototype

```
void Audio::FEnvelopeFollower::SetNumChannels(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550958)

Комментарий исходника

```
Set the number of channels per an input frame.
```

<a id="sym-1552757"></a>

## Audio::FEnvelopeFollower::SetAnalog

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 291 · prototype

```
void Audio::FEnvelopeFollower::SetAnalog(bool bInIsAnalog)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550960)

Комментарий исходника

```
Sets whether or not to use analog or digital time constants
```

<a id="sym-1552758"></a>

## Audio::FEnvelopeFollower::SetAttackTime

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 294 · prototype

```
void Audio::FEnvelopeFollower::SetAttackTime(float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550961)

Комментарий исходника

```
Sets the envelope follower attack time (how fast the envelope responds to input)
```

<a id="sym-1552759"></a>

## Audio::FEnvelopeFollower::SetReleaseTime

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 297 · prototype

```
void Audio::FEnvelopeFollower::SetReleaseTime(float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550962)

Комментарий исходника

```
Sets the envelope follower release time (how slow the envelope dampens from input)
```

<a id="sym-1552760"></a>

## Audio::FEnvelopeFollower::SetMode

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 300 · prototype

```
void Audio::FEnvelopeFollower::SetMode(EPeakMode::Type InMode)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550963)

Комментарий исходника

```
Sets the input mode of the envelope follower
```

<a id="sym-1552761"></a>

## Audio::FEnvelopeFollower::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 308 · prototype

```
void Audio::FEnvelopeFollower::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550964)

Комментарий исходника

```
Calculate envelope per sample.

@param InBuffer - Interleaved input data. 
@param InNumFrames - Number of frames in InBuffer.
@param OutBuffer - Output interleaved data. Should be same size as InBuffer.
```

<a id="sym-1552762"></a>

## Audio::FEnvelopeFollower::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 315 · prototype

```
void Audio::FEnvelopeFollower::ProcessAudio(const float * InBuffer,int32 InNumFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550965)

Комментарий исходника

```
Calculate envelope

@param InBuffer - Interleaved input data. 
@param InNumFrames - Number of frames in InBuffer.
```

<a id="sym-1552763"></a>

## Audio::FEnvelopeFollower::GetEnvelopeValues

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 318 · prototype

```
const TArray<float> & Audio::FEnvelopeFollower::GetEnvelopeValues() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550967)

Комментарий исходника

```
Retrieve the final values of the envelope for each channel.
```

<a id="sym-1552764"></a>

## Audio::FEnvelopeFollower::Reset

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 321 · prototype

```
void Audio::FEnvelopeFollower::Reset()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550959)

Комментарий исходника

```
Resets the state of the envelope follower
```

<a id="sym-1552765"></a>

## Audio::FEnvelopeFollower::ProcessWorkBuffer

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 324 · prototype

```
void Audio::FEnvelopeFollower::ProcessWorkBuffer(const float * InBuffer,int32 InNumFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550966)

<a id="sym-1552766"></a>

## Audio::FInlineEnvelopeFollower::FInlineEnvelopeFollower

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 361 · function

```
Audio::FInlineEnvelopeFollower::FInlineEnvelopeFollower(const FInlineEnvelopeFollowerInitParams & InParams)
```

AST · строки 361–370

```
362 Инициализирует — : FAttackRelease(InParams.SampleRate, InParams.AttackTimeMsec, InParams.ReleaseTimeMsec, InParams.bIsAnalog) , Value(0.f) , Mode((InParams.Mode != EPeakMode::TruePeak) ? InParams.Mode : EPeakMode::Peak) , AnalysisValue(0.f) , AnalysisWindowMsec(5.f)
368 Вызывает ensure(InParams.Mode != EPeakMode::TruePeak)
369 Вызывает SetAnalysisWindow(InParams.AnalysisWindowMsec)
```

<a id="sym-1552767"></a>

## Audio::FInlineEnvelopeFollower::FInlineEnvelopeFollower

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 372 · function

```
Audio::FInlineEnvelopeFollower::FInlineEnvelopeFollower()
```

AST · строки 372–375

```
373 Инициализирует — : FInlineEnvelopeFollower(FInlineEnvelopeFollowerInitParams{})
374 Пустое тело функции.
```

<a id="sym-1552768"></a>

## Audio::FInlineEnvelopeFollower::Init

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 378 · function

```
void Audio::FInlineEnvelopeFollower::Init(const FInlineEnvelopeFollowerInitParams & InParams)
```

AST · строки 378–387

```
380 Вызывает ensure(InParams.Mode != EPeakMode::TruePeak)
381 Вызывает SetSampleRate(InParams.SampleRate)
382 Вызывает SetAttackTime(InParams.AttackTimeMsec)
383 Вызывает SetReleaseTime(InParams.ReleaseTimeMsec)
384 Вызывает SetMode((InParams.Mode != EPeakMode::TruePeak) ? InParams.Mode : EPeakMode::Peak)
385 Вызывает SetAnalog(InParams.bIsAnalog)
386 Вызывает SetAnalysisWindow(InParams.AnalysisWindowMsec)
```

<a id="sym-1552769"></a>

## Audio::FInlineEnvelopeFollower::SetMode

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 390 · function

```
void Audio::FInlineEnvelopeFollower::SetMode(EPeakMode::Type InMode)
```

AST · строки 390–396

```
392 Если (ensure(InMode != EPeakMode::TruePeak))
394   Записывает в Mode значение InMode
```

<a id="sym-1552770"></a>

## Audio::FInlineEnvelopeFollower::SetAnalysisWindow

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 399 · function

```
void Audio::FInlineEnvelopeFollower::SetAnalysisWindow(float InAnalysisWindowMsec)
```

AST · строки 399–406

```
401 Если (ensure(InAnalysisWindowMsec > 0.f))
403   Записывает в AnalysisWindowMsec значение InAnalysisWindowMsec
404   Вызывает InitMeanSquaredCoefficients(AnalysisWindowMsec, GetSampleRate())
```

<a id="sym-1552771"></a>

## Audio::FInlineEnvelopeFollower::ProcessSample

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 409 · function

```
float Audio::FInlineEnvelopeFollower::ProcessSample(float InSample)
```

AST · строки 409–424

```
411 Объявляет — float NormSample = NormalizeSample(InSample);
413 Объявляет — float Diff = Value - NormSample;
414 Если (Value <= NormSample)
416   Записывает в Value значение (GetAttackTimeSamples() * Diff) + NormSample
418 Иначе
420   Записывает в Value значение (GetReleaseTimeSamples() * Diff) + NormSample
423 Возвращает Value
```

<a id="sym-1552772"></a>

## Audio::FInlineEnvelopeFollower::ProcessBuffer

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 426 · function

```
void Audio::FInlineEnvelopeFollower::ProcessBuffer(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

AST · строки 426–446

```
428 Вызывает check(InSamples != OutSamples)
430 Вызывает NormalizeSamples(InSamples, InNumSamples, OutSamples)
432 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
434   Объявляет — float NormSample = OutSamples[SampleIndex];
435   Объявляет — float Diff = Value - NormSample;
436   Если (Value <= NormSample)
438     Записывает в Value значение (GetAttackTimeSamples() * Diff) + NormSample
440   Иначе
442     Записывает в Value значение (GetReleaseTimeSamples() * Diff) + NormSample
444   Записывает в OutSamples[SampleIndex] значение Value
```

<a id="sym-1552773"></a>

## Audio::FInlineEnvelopeFollower::Reset

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 448 · function

```
void Audio::FInlineEnvelopeFollower::Reset()
```

AST · строки 448–451

```
450 Записывает в Value значение 0.f
```

<a id="sym-1552774"></a>

## Audio::FInlineEnvelopeFollower::GetValue

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 454 · function

```
float Audio::FInlineEnvelopeFollower::GetValue() const
```

AST · строки 454–457

```
456 Возвращает Value
```

<a id="sym-1552775"></a>

## Audio::FInlineEnvelopeFollower::NormalizeSample

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 460 · function

```
float Audio::FInlineEnvelopeFollower::NormalizeSample(float InSample)
```

AST · строки 460–491

```
462 Выбор ветви — switch (Mode)
464   Ветка EPeakMode::Peak
465     Возвращает FMath::Abs(InSample)
467   Ветка EPeakMode::MeanSquared
470     Объявляет — float SampleSquared = InSample * InSample;
471     Записывает в AnalysisValue значение AnalysisFilterBeta * SampleSquared + AnalysisFilterAlpha * AnalysisValue
472     Возвращает AnalysisValue
475   Ветка EPeakMode::RootMeanSquared
478     Объявляет — float SampleSquared = InSample * InSample;
479     Записывает в AnalysisValue значение AnalysisFilterBeta * SampleSquared + AnalysisFilterAlpha * AnalysisValue
480     Возвращает FMath::Sqrt(AnalysisValue)
483   Ветка EPeakMode::TruePeak
484   Ветка default
486     Вызывает checkNoEntry()
490 Возвращает InSample
```

<a id="sym-1552776"></a>

## Audio::FInlineEnvelopeFollower::NormalizeSamples

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 493 · function

```
void Audio::FInlineEnvelopeFollower::NormalizeSamples(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

AST · строки 493–533

```
495 Объявляет — TArrayView<const float> In = TArrayView<const float>(InSamples, InNumSamples);
496 Объявляет — TArrayView<float> Out = TArrayView<float>(OutSamples, InNumSamples);
497 Выбор ветви — switch (Mode)
499   Ветка EPeakMode::Peak
500     Вызывает ArrayAbs(In, Out)
501     Завершает вызов без значения
503   Ветка EPeakMode::MeanSquared
505     Вызывает ArraySquare(In, Out)
506     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
508       Записывает в AnalysisValue значение AnalysisFilterBeta * OutSamples[SampleIndex] + AnalysisFilterAlpha * AnalysisValue
509       Записывает в OutSamples[SampleIndex] значение AnalysisValue
511     Завершает вызов без значения
514   Ветка EPeakMode::RootMeanSquared
517     Вызывает ArraySquare(In, Out)
518     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
520       Записывает в AnalysisValue значение AnalysisFilterBeta * OutSamples[SampleIndex] + AnalysisFilterAlpha * AnalysisValue
521       Записывает в OutSamples[SampleIndex] значение AnalysisValue
523     Вызывает ArraySqrtInPlace(Out)
524     Завершает вызов без значения
527   Ветка EPeakMode::TruePeak
528   Ветка default
530     Вызывает checkNoEntry()
```

<a id="sym-1552777"></a>

## Audio::FInlineEnvelopeFollower::InitMeanSquaredCoefficients

Source/Runtime/SignalProcessing/Public/DSP/EnvelopeFollower.h, строка 535 · function

```
void Audio::FInlineEnvelopeFollower::InitMeanSquaredCoefficients(float InWinMsec,float InSampleRate)
```

AST · строки 535–542

```
537 Если (ensure((InSampleRate > 0.f) && (InWinMsec > 0.f)))
539   Записывает в AnalysisFilterAlpha значение FMath::Exp(-1000.f / (InSampleRate * InWinMsec))
540   Записывает в AnalysisFilterBeta значение 1.f - AnalysisFilterAlpha
```

<a id="sym-1552778"></a>

## Audio::FEventQuantizationSettings::FEventQuantizationSettings

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 49 · function

```
Audio::FEventQuantizationSettings::FEventQuantizationSettings()
```

AST · строки 49–56

```
50 Инициализирует — : SampleRate(0.0f) , NumChannels(2) , BeatsPerMinute(90.0f) , BeatsPerBar(4) , GlobalQuantization(EEventQuantization::Bar) , BeatDivision(4)
56 Пустое тело функции.
```

<a id="sym-1552779"></a>

## Audio::IQuantizedEventListener::OnEvent

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 70 · prototype

```
void Audio::IQuantizedEventListener::OnEvent(EEventQuantization EventQuantizationType,int32 Bars,float Beat)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552780"></a>

## Audio::FEventQuantizer::FEventQuantizer

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 77 · prototype

```
Audio::FEventQuantizer::FEventQuantizer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550968)

<a id="sym-1552781"></a>

## Audio::FEventQuantizer::~FEventQuantizer

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 78 · prototype

```
Audio::FEventQuantizer::~FEventQuantizer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550969)

<a id="sym-1552782"></a>

## Audio::FEventQuantizer::SetQuantizationSettings

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 81 · prototype

```
void Audio::FEventQuantizer::SetQuantizationSettings(const FEventQuantizationSettings & QuantizationSettings)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550970)

Комментарий исходника

```
Sets the quantization settings for the event quantizer
```

<a id="sym-1552783"></a>

## Audio::FEventQuantizer::GetQuantizationSettings

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 82 · function

```
const FEventQuantizationSettings & Audio::FEventQuantizer::GetQuantizationSettings() const
```

Границы Ctags · строки 82–82

```
82 Возвращает QuantizationSettings
```

<a id="sym-1552784"></a>

## Audio::FEventQuantizer::SetBPM

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 85 · prototype

```
void Audio::FEventQuantizer::SetBPM(const float InBPM)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550975)

Комментарий исходника

```
Allows continuous control over BPM for the event quantizer
```

<a id="sym-1552785"></a>

## Audio::FEventQuantizer::GetBPM

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 86 · function

```
float Audio::FEventQuantizer::GetBPM() const
```

AST · строки 86–86

```
86 Возвращает QuantizationSettings.BeatsPerMinute
```

<a id="sym-1552786"></a>

## Audio::FEventQuantizer::SetBeatDivision

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 89 · prototype

```
void Audio::FEventQuantizer::SetBeatDivision(const uint16 InBeatDivision)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550977)

Комментарий исходника

```
Set the beat division
```

<a id="sym-1552787"></a>

## Audio::FEventQuantizer::GetBeatDivision

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 90 · function

```
uint16 Audio::FEventQuantizer::GetBeatDivision() const
```

AST · строки 90–90

```
90 Возвращает QuantizationSettings.BeatDivision
```

<a id="sym-1552788"></a>

## Audio::FEventQuantizer::GetPlaybacktimeSeconds

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 92 · prototype

```
float Audio::FEventQuantizer::GetPlaybacktimeSeconds() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550981)

<a id="sym-1552789"></a>

## Audio::FEventQuantizer::GetDurationInFrames

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 94 · prototype

```
uint32 Audio::FEventQuantizer::GetDurationInFrames(int32 NumBars,float NumBeats) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550982)

<a id="sym-1552790"></a>

## Audio::FEventQuantizer::NotifyEvents

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 98 · prototype

```
void Audio::FEventQuantizer::NotifyEvents(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550980)

Комментарий исходника

```
Called to perform notifications for any events which happen in the next given number of frames.
This function should be called in an audio buffer render callback.
```

<a id="sym-1552791"></a>

## Audio::FEventQuantizer::EnqueueEvent

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 101 · prototype

```
void Audio::FEventQuantizer::EnqueueEvent(EEventQuantization InQuantization,TFunction<void (uint32 NumFramesOffset)> Lambda)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550983)

Комментарий исходника

```
Enqueues a quantized event
```

<a id="sym-1552792"></a>

## Audio::FEventQuantizer::RegisterListenerForEvent

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 104 · prototype

```
void Audio::FEventQuantizer::RegisterListenerForEvent(IQuantizedEventListener * InListener,EEventQuantization InQuantization)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550984)

Комментарий исходника

```
Register event listener for specific events
```

<a id="sym-1552793"></a>

## Audio::FEventQuantizer::UnregisterListenerForEvent

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 107 · prototype

```
void Audio::FEventQuantizer::UnregisterListenerForEvent(IQuantizedEventListener * InListener)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550985)

Комментарий исходника

```
Unregisters the event listener for all quantization events
```

<a id="sym-1552794"></a>

## Audio::FEventQuantizer::UnregisterListenerForEvent

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 110 · prototype

```
void Audio::FEventQuantizer::UnregisterListenerForEvent(IQuantizedEventListener * InListener,EEventQuantization InQuantization)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550986)

Комментарий исходника

```
Unregister the event listener for specific quantization event
```

<a id="sym-1552795"></a>

## Audio::FEventQuantizer::SetQuantizationSettingsInternal

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 114 · prototype

```
void Audio::FEventQuantizer::SetQuantizationSettingsInternal(const FEventQuantizationSettings & QuantizationSettings)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550972)

<a id="sym-1552796"></a>

## Audio::FEventQuantizer::SetBPMInternal

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 115 · prototype

```
void Audio::FEventQuantizer::SetBPMInternal(const float InBPM)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550974)

<a id="sym-1552797"></a>

## Audio::FEventQuantizer::ResetEventState

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 116 · prototype

```
void Audio::FEventQuantizer::ResetEventState()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550973)

<a id="sym-1552798"></a>

## Audio::FEventQuantizer::FEventQuantizationState::FEventQuantizationState

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 133 · function

```
Audio::FEventQuantizer::FEventQuantizationState::FEventQuantizationState()
```

AST · строки 133–136

```
134 Инициализирует — : FrameCount(0) , EventFrameDuration(INDEX_NONE)
136 Пустое тело функции.
```

<a id="sym-1552799"></a>

## Audio::FEventQuantizer::NotifyEventForState

Source/Runtime/SignalProcessing/Public/DSP/EventQuantizer.h, строка 139 · prototype

```
void Audio::FEventQuantizer::NotifyEventForState(FEventQuantizationState & State,EEventQuantization Type,bool bIsQuantizationEvent,int32 NumFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550979)

<a id="sym-1552800"></a>

## Audio::IFFTAlgorithm::~IFFTAlgorithm

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 59 · prototype

```
Audio::IFFTAlgorithm::~IFFTAlgorithm()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550994)

Комментарий исходника

```
virtual destructor for inheritance.
```

<a id="sym-1552801"></a>

## Audio::IFFTAlgorithm::Size

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 62 · prototype

```
int32 Audio::IFFTAlgorithm::Size() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552802"></a>

## Audio::IFFTAlgorithm::NumInputFloats

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 65 · function

```
int32 Audio::IFFTAlgorithm::NumInputFloats() const
```

Возвращает результат Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Size()
```

<a id="sym-1552803"></a>

## Audio::IFFTAlgorithm::NumOutputFloats

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 68 · function

```
int32 Audio::IFFTAlgorithm::NumOutputFloats() const
```

AST · строки 68–68

```
68 Возвращает Size() + 2
```

<a id="sym-1552804"></a>

## Audio::IFFTAlgorithm::ForwardScaling

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 71 · prototype

```
EFFTScaling Audio::IFFTAlgorithm::ForwardScaling() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552805"></a>

## Audio::IFFTAlgorithm::InverseScaling

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 74 · prototype

```
EFFTScaling Audio::IFFTAlgorithm::InverseScaling() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552806"></a>

## Audio::IFFTAlgorithm::ForwardRealToComplex

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 84 · prototype

```
void Audio::IFFTAlgorithm::ForwardRealToComplex(const float * RESTRICT InReal,float * RESTRICT OutComplex)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552807"></a>

## Audio::IFFTAlgorithm::InverseComplexToReal

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 93 · prototype

```
void Audio::IFFTAlgorithm::InverseComplexToReal(const float * RESTRICT InComplex,float * RESTRICT OutReal)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552808"></a>

## Audio::IFFTAlgorithm::BatchForwardRealToComplex

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 103 · prototype

```
void Audio::IFFTAlgorithm::BatchForwardRealToComplex(int32 InCount,const float * const RESTRICT InReal[],float * RESTRICT OutComplex[])
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552809"></a>

## Audio::IFFTAlgorithm::BatchInverseComplexToReal

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 113 · prototype

```
void Audio::IFFTAlgorithm::BatchInverseComplexToReal(int32 InCount,const float * const RESTRICT InComplex[],float * RESTRICT OutReal[])
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552810"></a>

## Audio::IFFTAlgorithmFactory::~IFFTAlgorithmFactory

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 123 · prototype

```
Audio::IFFTAlgorithmFactory::~IFFTAlgorithmFactory()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1552811"></a>

## Audio::IFFTAlgorithmFactory::GetModularFeatureName

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 126 · prototype

```
const FName Audio::IFFTAlgorithmFactory::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550995)

Комментарий исходника

```
Name of modular feature for FFT factory.
```

<a id="sym-1552812"></a>

## Audio::IFFTAlgorithmFactory::GetFactoryName

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 129 · prototype

```
FName Audio::IFFTAlgorithmFactory::GetFactoryName() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552813"></a>

## Audio::IFFTAlgorithmFactory::IsHardwareAccelerated

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 132 · prototype

```
bool Audio::IFFTAlgorithmFactory::IsHardwareAccelerated() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552814"></a>

## Audio::IFFTAlgorithmFactory::Expects128BitAlignedArrays

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 135 · prototype

```
bool Audio::IFFTAlgorithmFactory::Expects128BitAlignedArrays() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552815"></a>

## Audio::IFFTAlgorithmFactory::AreFFTSettingsSupported

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 138 · prototype

```
bool Audio::IFFTAlgorithmFactory::AreFFTSettingsSupported(const FFFTSettings & InSettings) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552816"></a>

## Audio::IFFTAlgorithmFactory::NewFFTAlgorithm

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 141 · prototype

```
TUniquePtr<IFFTAlgorithm> Audio::IFFTAlgorithmFactory::NewFFTAlgorithm(const FFFTSettings & InSettings)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552817"></a>

## Audio::FFFTFactory::NewFFTAlgorithm

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 162 · prototype

```
TUniquePtr<IFFTAlgorithm> Audio::FFFTFactory::NewFFTAlgorithm(const FFFTSettings & InSettings,const FName & InAlgorithmFactoryName=AnyAlgorithmFactory)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550996)

Комментарий исходника

```
NewFFTAlgorithm

Creates and returns a new FFTAlgorithm. 

@param InSettings - The settings used to create the FFT algorithm.
@param InAlgorithmFactoryName - If not equal to FFFTFactory::AnyAlgorithmFactory, will only uses FFT algorithm facotry if IFFTAlgorithmFactory::GetFactoryName() equals InAlgorithmFactoryName.
@return A TUniquePtr<IFFTAlgorithm> to the created FFT. This pointer can be invalid if an error occured or the fft algorithm could not be created.
```

<a id="sym-1552818"></a>

## Audio::FFFTFactory::AreFFTSettingsSupported

Source/Runtime/SignalProcessing/Public/DSP/FFTAlgorithm.h, строка 172 · prototype

```
bool Audio::FFFTFactory::AreFFTSettingsSupported(const FFFTSettings & InSettings,const FName & InAlgorithmFactoryName=AnyAlgorithmFactory)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550997)

Комментарий исходника

```
AreFFTSettingsSupported

Returns true if a valid FFT algorithm can be created which satifies the given settings.

@param InSettings - Settings describing desired FFT algorithm.
@param InAlgorithmFactoryName - If not equal to FFFTFactory::AnyAlgorithmFactory, will only uses FFT algorithm facotry if IFFTAlgorithmFactory::GetFactoryName() equals InAlgorithmFactoryName.
@return True if settings are supported. Otherwise false.
```

<a id="sym-1552819"></a>

## Audio::FFDNDelaySettings::DefaultLeftDelays

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 26 · prototype

```
FFDNDelaySettings Audio::FFDNDelaySettings::DefaultLeftDelays(float InSampleRate)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550999)

Комментарий исходника

```
Default delay line settings for left channel.
```

<a id="sym-1552820"></a>

## Audio::FFDNDelaySettings::DefaultRightDelays

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 28 · prototype

```
FFDNDelaySettings Audio::FFDNDelaySettings::DefaultRightDelays(float InSampleRate)
```

[Разбор связанной реализации](symbols-1551.md#sym-1551000)

Комментарий исходника

```
Default delay line settings for right channel.
```

<a id="sym-1552821"></a>

## Audio::FFeedbackDelayNetwork::FFeedbackDelayNetwork

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 52 · prototype

```
Audio::FFeedbackDelayNetwork::FFeedbackDelayNetwork(int32 InMaxNumInternalBufferSamples,const FFDNDelaySettings & InSettings)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551001)

Комментарий исходника

```
InMaxNumInternalBufferSamples controls the internal buffer size used for vector operations.
InSettings controls the delay line lengths.
```

<a id="sym-1552822"></a>

## Audio::FFeedbackDelayNetwork::~FFeedbackDelayNetwork

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 54 · prototype

```
Audio::FFeedbackDelayNetwork::~FFeedbackDelayNetwork()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551002)

<a id="sym-1552823"></a>

## Audio::FFeedbackDelayNetwork::SetCoefficients

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 57 · prototype

```
void Audio::FFeedbackDelayNetwork::SetCoefficients(const FFDNCoefficients & InCoefficients)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551003)

Комментарий исходника

```
Sets the coefficient values of the all pass filters, low pass filters, input scalers and feedback scalers.
```

<a id="sym-1552824"></a>

## Audio::FFeedbackDelayNetwork::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 60 · prototype

```
void Audio::FFeedbackDelayNetwork::ProcessAudio(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551004)

Комментарий исходника

```
Generates artificial reverberation for InSamples and places results in OutSamples.
```

<a id="sym-1552825"></a>

## Audio::FFeedbackDelayNetwork::FlushAudio

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 63 · prototype

```
void Audio::FFeedbackDelayNetwork::FlushAudio()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551007)

Комментарий исходника

```
Sets internal audio samples to silence.
```

<a id="sym-1552826"></a>

## Audio::FFeedbackDelayNetwork::GetNumInternalBufferSamples

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 66 · prototype

```
int32 Audio::FFeedbackDelayNetwork::GetNumInternalBufferSamples() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551005)

Комментарий исходника

```
Returns the actual number of samples in an internal buffer.
```

<a id="sym-1552827"></a>

## Audio::FFeedbackDelayNetwork::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Public/DSP/FeedbackDelayNetwork.h, строка 72 · prototype

```
void Audio::FFeedbackDelayNetwork::ProcessAudioBuffer(const float * InSampleData,const int32 InNum,float * OutSampleData)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551006)

Комментарий исходника

```
Process single internal buffer of audio.
```

<a id="sym-1552828"></a>

## Audio::FAudioFileWriter::FAudioFileWriter

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 16 · prototype

```
Audio::FAudioFileWriter::FAudioFileWriter(const FString & InPath,const FSoundQualityInfo & InInfo)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551008)

Комментарий исходника

```
Constructor. Takes an absolute file path and metadata about the audio in question.
Immediately allocates all data necessary.
```

<a id="sym-1552829"></a>

## Audio::FAudioFileWriter::~FAudioFileWriter

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 19 · prototype

```
Audio::FAudioFileWriter::~FAudioFileWriter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551009)

Комментарий исходника

```
Calling the destructor on this class finalizes and closes out the file.
```

<a id="sym-1552830"></a>

## Audio::FAudioFileWriter::GetFileInfo

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 22 · prototype

```
void Audio::FAudioFileWriter::GetFileInfo(FSoundQualityInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551010)

Комментарий исходника

```
Returns file information.
```

<a id="sym-1552831"></a>

## Audio::FAudioFileWriter::PushAudio

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 27 · prototype

```
bool Audio::FAudioFileWriter::PushAudio(const float * InAudio,int32 NumSamples,bool bEncodeIfPossible=true)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551011)

Комментарий исходника

```
Use this to push audio to the file writer.
If you'd like to move encoding and file writing to a separate thread from PushAudio,
Call this with bEncodeIfPossible = false.
```

<a id="sym-1552832"></a>

## Audio::FAudioFileWriter::EncodeIfPossible

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 30 · prototype

```
bool Audio::FAudioFileWriter::EncodeIfPossible()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551012)

Комментарий исходника

```
If PushAudio is called with bEncodeIfPossible set to false, this will need to be called.
```

<a id="sym-1552833"></a>

## Audio::FAudioFileWriter::FAudioFileWriter

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 33 · prototype

```
Audio::FAudioFileWriter::FAudioFileWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1552834"></a>

## Audio::FAudioFileWriter::GetNewEncoderForFile

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 44 · prototype

```
IAudioEncoder * Audio::FAudioFileWriter::GetNewEncoderForFile(const FString & InPath)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551013)

<a id="sym-1552835"></a>

## Audio::FAudioFileWriter::GetExtensionForFile

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 45 · prototype

```
FString Audio::FAudioFileWriter::GetExtensionForFile(const FString & InPath)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551014)

<a id="sym-1552836"></a>

## Audio::FAudioFileWriter::FlushEncoderToFile

Source/Runtime/SignalProcessing/Public/DSP/FileEncoder.h, строка 46 · prototype

```
void Audio::FAudioFileWriter::FlushEncoderToFile(int32 DataBufferSize=4096)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551015)

<a id="sym-1552837"></a>

## Audio::FBiquadFilter::FBiquadFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 36 · prototype

```
Audio::FBiquadFilter::FBiquadFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551020)

Комментарий исходника

```
Constructor
```

<a id="sym-1552838"></a>

## Audio::FBiquadFilter::~FBiquadFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 38 · prototype

```
Audio::FBiquadFilter::~FBiquadFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551021)

Комментарий исходника

```
Destructor
```

<a id="sym-1552839"></a>

## Audio::FBiquadFilter::Init

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 41 · prototype

```
void Audio::FBiquadFilter::Init(const float InSampleRate,const int32 InNumChannels,const EBiquadFilter::Type InType,const float InCutoffFrequency=20000.0f,const float InBandwidth=2.0f,const float InGain=0.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551022)

Комментарий исходника

```
Initialize the filter
```

<a id="sym-1552840"></a>

## Audio::FBiquadFilter::GetNumChannels

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 44 · prototype

```
int32 Audio::FBiquadFilter::GetNumChannels() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551023)

Комментарий исходника

```
Returns number of channels initialized with
```

<a id="sym-1552841"></a>

## Audio::FBiquadFilter::Reset

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 47 · prototype

```
void Audio::FBiquadFilter::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551027)

Комментарий исходника

```
Resets the filter state
```

<a id="sym-1552842"></a>

## Audio::FBiquadFilter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 50 · prototype

```
void Audio::FBiquadFilter::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551024)

Комментарий исходника

```
Processes a single frame of audio
```

<a id="sym-1552843"></a>

## Audio::FBiquadFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 53 · prototype

```
void Audio::FBiquadFilter::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551025)

Комментарий исходника

```
Process a mono buffer or an interleaved buffer of multichannel audio
```

<a id="sym-1552844"></a>

## Audio::FBiquadFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 56 · prototype

```
void Audio::FBiquadFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551026)

Комментарий исходника

```
Process a non-interleaved buffer of multichannel audio
```

<a id="sym-1552845"></a>

## Audio::FBiquadFilter::SetParams

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 59 · prototype

```
void Audio::FBiquadFilter::SetParams(const EBiquadFilter::Type InFilterType,const float InCutoffFrequency,const float InBandwidth,const float InGainDB)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551028)

Комментарий исходника

```
Sets all filter parameters with one function
```

<a id="sym-1552846"></a>

## Audio::FBiquadFilter::SetType

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 62 · prototype

```
void Audio::FBiquadFilter::SetType(const EBiquadFilter::Type InType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551029)

Комментарий исходника

```
Sets the type of the filter to use
```

<a id="sym-1552847"></a>

## Audio::FBiquadFilter::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 65 · prototype

```
void Audio::FBiquadFilter::SetFrequency(const float InCutoffFrequency)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551030)

Комментарий исходника

```
Sets the filter frequency
```

<a id="sym-1552848"></a>

## Audio::FBiquadFilter::SetBandwidth

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 68 · prototype

```
void Audio::FBiquadFilter::SetBandwidth(const float InBandwidth)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551031)

Комментарий исходника

```
Sets the bandwidth (octaves) of the filter
```

<a id="sym-1552849"></a>

## Audio::FBiquadFilter::SetGainDB

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 71 · prototype

```
void Audio::FBiquadFilter::SetGainDB(const float InGainDB)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551032)

Комментарий исходника

```
Sets the gain of the filter in decibels
```

<a id="sym-1552850"></a>

## Audio::FBiquadFilter::SetEnabled

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 74 · prototype

```
void Audio::FBiquadFilter::SetEnabled(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551033)

Комментарий исходника

```
Sets whether or no this filter is enabled (if disabled audio is passed through)
```

<a id="sym-1552851"></a>

## Audio::FBiquadFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 77 · prototype

```
void Audio::FBiquadFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551034)

Комментарий исходника

```
Apply the filter transfer function to each z-domain value in the given array (complex numbers given as interleaved floats). Passing in z-domain values on the complex unit circle will give the frequency response.
```

<a id="sym-1552852"></a>

## Audio::FBiquadFilter::CalculateBiquadCoefficients

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 83 · prototype

```
void Audio::FBiquadFilter::CalculateBiquadCoefficients()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551035)

Комментарий исходника

```
Function computes biquad coefficients based on current filter settings
```

<a id="sym-1552853"></a>

## Audio::FBiquadFilter::ClampCutoffFrequency

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 86 · prototype

```
float Audio::FBiquadFilter::ClampCutoffFrequency(float InCutoffFrequency)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551019)

Комментарий исходника

```
Function used to clamp the cutoff frequency.
```

<a id="sym-1552854"></a>

## Audio::IFilter::IFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 132 · prototype

```
Audio::IFilter::IFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551036)

<a id="sym-1552855"></a>

## Audio::IFilter::IFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 133 · prototype

```
Audio::IFilter::IFilter(const IFilter &)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551037)

<a id="sym-1552856"></a>

## Audio::IFilter::~IFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 134 · prototype

```
Audio::IFilter::~IFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551038)

<a id="sym-1552857"></a>

## Audio::IFilter::Init

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 137 · prototype

```
void Audio::IFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId,FModulationMatrix * InModMatrix=nullptr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551039)

Комментарий исходника

```
Initialize the filter
```

<a id="sym-1552858"></a>

## Audio::IFilter::SetFrequency

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 140 · prototype

```
void Audio::IFilter::SetFrequency(const float InCutoffFrequency)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551041)

Комментарий исходника

```
Sets the cutoff frequency of the filter.
```

<a id="sym-1552859"></a>

## Audio::IFilter::SetFrequencyMod

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 143 · prototype

```
void Audio::IFilter::SetFrequencyMod(const float InModFrequency)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551042)

Комментарий исходника

```
Sets an external modulated frequency
```

<a id="sym-1552860"></a>

## Audio::IFilter::SetQ

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 146 · prototype

```
void Audio::IFilter::SetQ(const float InQ)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551043)

Комментарий исходника

```
Sets the quality/resonance of the filter
```

<a id="sym-1552861"></a>

## Audio::IFilter::SetQMod

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 149 · prototype

```
void Audio::IFilter::SetQMod(const float InModQ)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551044)

Комментарий исходника

```
Sets an external modulated quality/resonance of the filter
```

<a id="sym-1552862"></a>

## Audio::IFilter::SetSaturation

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 152 · function

```
void Audio::IFilter::SetSaturation(const float InSaturation)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1552863"></a>

## Audio::IFilter::SetBandStopControl

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 155 · function

```
void Audio::IFilter::SetBandStopControl(const float InBandStop)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1552864"></a>

## Audio::IFilter::SetPassBandGainCompensation

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 158 · function

```
void Audio::IFilter::SetPassBandGainCompensation(const float InPassBandGainCompensation)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1552865"></a>

## Audio::IFilter::SetFilterType

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 161 · prototype

```
void Audio::IFilter::SetFilterType(const EFilter::Type InFilterType)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551045)

Комментарий исходника

```
Sets the filter type
```

<a id="sym-1552866"></a>

## Audio::IFilter::Reset

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 164 · prototype

```
void Audio::IFilter::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551040)

Комментарий исходника

```
Reset the filter
```

<a id="sym-1552867"></a>

## Audio::IFilter::Update

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 167 · prototype

```
void Audio::IFilter::Update()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551046)

Комментарий исходника

```
Updates the filter
```

<a id="sym-1552868"></a>

## Audio::IFilter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 170 · function

```
void Audio::IFilter::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

Передаёт управление ProcessAudio с аргументами InFrame, NumChannels, OutFrame. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает ProcessAudio(InFrame, NumChannels, OutFrame)
```

<a id="sym-1552869"></a>

## Audio::IFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 176 · prototype

```
void Audio::IFilter::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552870"></a>

## Audio::IFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 179 · prototype

```
void Audio::IFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1552871"></a>

## Audio::IFilter::GetModDestCutoffFrequency

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 182 · function

```
FPatchDestination Audio::IFilter::GetModDestCutoffFrequency() const
```

AST · строки 182–182

```
182 Возвращает ModCutoffFrequencyDest
```

<a id="sym-1552872"></a>

## Audio::IFilter::GetModDestQ

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 183 · function

```
FPatchDestination Audio::IFilter::GetModDestQ() const
```

AST · строки 183–183

```
183 Возвращает ModQDest
```

<a id="sym-1552873"></a>

## Audio::IFilter::GetGCoefficient

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 187 · function

```
float Audio::IFilter::GetGCoefficient() const
```

AST · строки 187–193

```
189 Объявляет — const float OmegaDigital = 2.0f * PI * Frequency;
190 Объявляет — const float OmegaAnalog = 2.0f * SampleRate * Audio::FastTan(0.5f * OmegaDigital / SampleRate);
191 Объявляет — const float G = 0.5f * OmegaAnalog / SampleRate;
192 Возвращает G
```

<a id="sym-1552874"></a>

## Audio::FOnePoleFilter::FOnePoleFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 245 · prototype

```
Audio::FOnePoleFilter::FOnePoleFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551047)

<a id="sym-1552875"></a>

## Audio::FOnePoleFilter::~FOnePoleFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 246 · prototype

```
Audio::FOnePoleFilter::~FOnePoleFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551048)

<a id="sym-1552876"></a>

## Audio::FOnePoleFilter::Init

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 248 · prototype

```
void Audio::FOnePoleFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId=0,FModulationMatrix * InModMatrix=nullptr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551049)

<a id="sym-1552877"></a>

## Audio::FOnePoleFilter::Reset

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 249 · prototype

```
void Audio::FOnePoleFilter::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551050)

<a id="sym-1552878"></a>

## Audio::FOnePoleFilter::Update

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 250 · prototype

```
void Audio::FOnePoleFilter::Update()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551051)

<a id="sym-1552879"></a>

## Audio::FOnePoleFilter::ProcessAudioFrame

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 251 · prototype

```
void Audio::FOnePoleFilter::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551052)

<a id="sym-1552880"></a>

## Audio::FOnePoleFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 253 · prototype

```
void Audio::FOnePoleFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551053)

Комментарий исходника

```
Process a mono buffer or an interleaved buffer of multichannel audio
```

<a id="sym-1552881"></a>

## Audio::FOnePoleFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 255 · prototype

```
void Audio::FOnePoleFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551054)

Комментарий исходника

```
Process a non-interleaved buffer of multichannel audio
```

<a id="sym-1552882"></a>

## Audio::FOnePoleFilter::SetCoefficient

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 257 · function

```
void Audio::FOnePoleFilter::SetCoefficient(const float InCoefficient)
```

Выполняет присваивание A0 из InCoefficient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–257

```
257 Записывает в A0 значение InCoefficient
```

<a id="sym-1552883"></a>

## Audio::FOnePoleFilter::GetCoefficient

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 258 · function

```
float Audio::FOnePoleFilter::GetCoefficient() const
```

AST · строки 258–258

```
258 Возвращает A0
```

<a id="sym-1552884"></a>

## Audio::FOnePoleFilter::GetState

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 260 · function

```
float Audio::FOnePoleFilter::GetState(const int32 InChannel) const
```

Возвращает результат индексирования Z1 значением InChannel. Проверка допустимости индекса внутри оператора [] зависит от типа Z1.

AST · строки 260–260

```
260 Возвращает Z1[InChannel]
```

<a id="sym-1552885"></a>

## Audio::FOnePoleFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 263 · prototype

```
void Audio::FOnePoleFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551055)

Комментарий исходника

```
Apply the filter transfer function to each z-domain value in the given array (complex numbers given as interleaved floats). Passing in z-domain values on the complex unit circle will give the frequency response.
```

<a id="sym-1552886"></a>

## Audio::FStateVariableFilter::FStateVariableFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 273 · prototype

```
Audio::FStateVariableFilter::FStateVariableFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551056)

<a id="sym-1552887"></a>

## Audio::FStateVariableFilter::~FStateVariableFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 274 · prototype

```
Audio::FStateVariableFilter::~FStateVariableFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551057)

<a id="sym-1552888"></a>

## Audio::FStateVariableFilter::Init

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 276 · prototype

```
void Audio::FStateVariableFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId=0,FModulationMatrix * InModMatrix=nullptr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551058)

<a id="sym-1552889"></a>

## Audio::FStateVariableFilter::SetBandStopControl

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 277 · prototype

```
void Audio::FStateVariableFilter::SetBandStopControl(const float InBandStop)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551059)

<a id="sym-1552890"></a>

## Audio::FStateVariableFilter::Reset

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 278 · prototype

```
void Audio::FStateVariableFilter::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551060)

<a id="sym-1552891"></a>

## Audio::FStateVariableFilter::Update

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 279 · prototype

```
void Audio::FStateVariableFilter::Update()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551061)

<a id="sym-1552892"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 281 · prototype

```
void Audio::FStateVariableFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551062)

Комментарий исходника

```
Process a mono buffer or an interleaved buffer of multichannel audio
```

<a id="sym-1552893"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 283 · prototype

```
void Audio::FStateVariableFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551063)

Комментарий исходника

```
Process a non-interleaved buffer of multichannel audio
```

<a id="sym-1552894"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 286 · prototype

```
void Audio::FStateVariableFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * LpfOutput,float * HpfOutput,float * BpfOutput,float * BsfOutput)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551064)

Комментарий исходника

```
Process a mono buffer or an interleaved buffer of multichannel audio
```

<a id="sym-1552895"></a>

## Audio::FStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 289 · prototype

```
void Audio::FStateVariableFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * LpfOutBuffers,float * const * HpfOutBuffers,float * const * BpfOutBuffers,float * const * BsfOutBuffers)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551065)

Комментарий исходника

```
Process a non-interleaved buffer of multichannel audio
```

<a id="sym-1552896"></a>

## Audio::FStateVariableFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 294 · prototype

```
void Audio::FStateVariableFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551066)

Комментарий исходника

```
Apply the filter transfer function to each z-domain value in the given array (complex numbers given as interleaved floats). Passing in z-domain values on the complex unit circle will give the frequency response.
The transfer function utilized here represents the behavior of the filter if the non-linearity were removed.
```

<a id="sym-1552897"></a>

## Audio::FStateVariableFilter::FFilterState::FFilterState

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 307 · function

```
Audio::FStateVariableFilter::FFilterState::FFilterState()
```

AST · строки 307–310

```
308 Инициализирует — : Z1_1(0.0f) , Z1_2(0.0f)
310 Пустое тело функции.
```

<a id="sym-1552898"></a>

## Audio::FLadderFilter::FLadderFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 319 · prototype

```
Audio::FLadderFilter::FLadderFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551067)

<a id="sym-1552899"></a>

## Audio::FLadderFilter::~FLadderFilter

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 320 · prototype

```
Audio::FLadderFilter::~FLadderFilter()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551068)

<a id="sym-1552900"></a>

## Audio::FLadderFilter::Init

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 322 · prototype

```
void Audio::FLadderFilter::Init(const float InSampleRate,const int32 InNumChannels,const int32 InVoiceId=0,FModulationMatrix * InModMatrix=nullptr)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551069)

<a id="sym-1552901"></a>

## Audio::FLadderFilter::Reset

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 323 · prototype

```
void Audio::FLadderFilter::Reset()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551070)

<a id="sym-1552902"></a>

## Audio::FLadderFilter::Update

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 324 · prototype

```
void Audio::FLadderFilter::Update()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551071)

<a id="sym-1552903"></a>

## Audio::FLadderFilter::SetQ

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 325 · prototype

```
void Audio::FLadderFilter::SetQ(const float InQ)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551072)

<a id="sym-1552904"></a>

## Audio::FLadderFilter::SetPassBandGainCompensation

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 326 · prototype

```
void Audio::FLadderFilter::SetPassBandGainCompensation(const float InPassBandGainCompensation)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551073)

<a id="sym-1552905"></a>

## Audio::FLadderFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 329 · prototype

```
void Audio::FLadderFilter::ProcessAudio(const float * InSamples,const int32 InNumSamples,float * OutSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551074)

Комментарий исходника

```
Process a mono buffer or an interleaved buffer of multichannel audio
```

<a id="sym-1552906"></a>

## Audio::FLadderFilter::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 332 · prototype

```
void Audio::FLadderFilter::ProcessAudio(const float * const * InBuffers,const int32 InNumSamples,float * const * OutBuffers)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551075)

Комментарий исходника

```
Process a non-interleaved buffer of multichannel audio
```

<a id="sym-1552907"></a>

## Audio::FLadderFilter::ArrayCalculateResponseInPlace

Source/Runtime/SignalProcessing/Public/DSP/Filter.h, строка 336 · prototype

```
void Audio::FLadderFilter::ArrayCalculateResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551076)

Комментарий исходника

```
Apply the filter transfer function to each z-domain value in the given array (complex numbers given as interleaved floats). Passing in z-domain values on the complex unit circle will give the frequency response.
The transfer function utilized here represents the behavior of the filter if the non-linearity were removed.
```

<a id="sym-1552908"></a>

## Audio::FFlanger::FFlanger

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 14 · prototype

```
Audio::FFlanger::FFlanger()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551077)

<a id="sym-1552909"></a>

## Audio::FFlanger::~FFlanger

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 15 · prototype

```
Audio::FFlanger::~FFlanger()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551078)

<a id="sym-1552910"></a>

## Audio::FFlanger::Init

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 17 · prototype

```
void Audio::FFlanger::Init(const float InSampleRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551079)

<a id="sym-1552911"></a>

## Audio::FFlanger::SetModulationRate

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 19 · prototype

```
void Audio::FFlanger::SetModulationRate(const float InModulationRate)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551080)

<a id="sym-1552912"></a>

## Audio::FFlanger::SetModulationDepth

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 20 · prototype

```
void Audio::FFlanger::SetModulationDepth(const float InModulationDepth)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551081)

<a id="sym-1552913"></a>

## Audio::FFlanger::SetCenterDelay

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 21 · prototype

```
void Audio::FFlanger::SetCenterDelay(const float InCenterDelay)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551082)

<a id="sym-1552914"></a>

## Audio::FFlanger::SetMixLevel

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 22 · prototype

```
void Audio::FFlanger::SetMixLevel(const float InMixLevel)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551083)

<a id="sym-1552915"></a>

## Audio::FFlanger::ProcessAudio

Source/Runtime/SignalProcessing/Public/DSP/Flanger.h, строка 24 · prototype

```
void Audio::FFlanger::ProcessAudio(const FAlignedFloatBuffer & InBuffer,const int32 InNumSamples,FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551084)

<a id="sym-1552916"></a>

## Audio::ArraySum

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 11 · prototype

```
void Audio::ArraySum(TArrayView<const float> InValues,float & OutSum)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551086)

Комментарий исходника

```
Sum all values in an array.
```

<a id="sym-1552917"></a>

## Audio::ArraySum

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 14 · prototype

```
void Audio::ArraySum(TArrayView<const float> InFloatBuffer1,TArrayView<const float> InFloatBuffer2,TArrayView<float> OutputBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551087)

Комментарий исходника

```
Sums two buffers together and places the result in the resulting buffer.
```

<a id="sym-1552918"></a>

## Audio::ArrayCumulativeSum

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 21 · prototype

```
void Audio::ArrayCumulativeSum(TArrayView<const float> InView,TArray<float> & OutData)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551088)

Комментарий исходника

```
Cumulative sum of array.

 InView contains data to be cumulatively summed.
 OutData contains sum and is same size as InView.
```

<a id="sym-1552919"></a>

## Audio::ArrayMean

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 28 · prototype

```
void Audio::ArrayMean(TArrayView<const float> InView,float & OutMean)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551089)

Комментарий исходника

```
Mean of array. Equivalent to Sum(InView) / InView.Num()

 InView contains data to be analyzed.
 OutMean contains the result.
```

<a id="sym-1552920"></a>

## Audio::ArrayMeanSquared

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 35 · prototype

```
void Audio::ArrayMeanSquared(TArrayView<const float> InView,float & OutMean)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551090)

Комментарий исходника

```
Mean Squared of array. Equivalent to Sum(InView * InView) / InView.Num()

 InArray contains data to be analyzed.
 OutMean contains the result.
```

<a id="sym-1552921"></a>

## Audio::ArrayGetMagnitude

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 38 · prototype

```
float Audio::ArrayGetMagnitude(TArrayView<const float> Buffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551091)

Комментарий исходника

```
Takes an audio buffer and returns the magnitude across that buffer.
```

<a id="sym-1552922"></a>

## Audio::ArrayGetAverageValue

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 41 · prototype

```
float Audio::ArrayGetAverageValue(TArrayView<const float> Buffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551092)

Комментарий исходника

```
Takes an audio buffer and gets the average amplitude across that buffer.
```

<a id="sym-1552923"></a>

## Audio::ArrayGetAverageAbsValue

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 44 · prototype

```
float Audio::ArrayGetAverageAbsValue(TArrayView<const float> Buffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551093)

Комментарий исходника

```
Takes an audio buffer and gets the average absolute amplitude across that buffer.
```

<a id="sym-1552924"></a>

## Audio::ArrayMeanFilter

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 56 · prototype

```
void Audio::ArrayMeanFilter(TArrayView<const float> InView,int32 WindowSize,int32 WindowOrigin,TArray<float> & OutData)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551094)

Комментарий исходника

```
Mean filter of array.

 Note: Uses standard biased mean estimator of Sum(x) / Count(x).
 Note: At array boundaries, this algorithm truncates windows where no valid array data exists. Values calculated with truncated windows have corresponding increased variances. 

 InView contains data to be filtered.
 WindowSize determines the number of samples from InView analyzed to produce a value in OutData.
 WindowOrigin describes the offset from the windows first sample to the index of OutData. For example, if WindowOrigin = WindowSize/4, then OutData[i] = Mean(InView[i - Window/4 : i + 3 * Window / 4]).
 OutData contains the produceds data.
```

<a id="sym-1552925"></a>

## Audio::ArrayMaxFilter

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 67 · prototype

```
void Audio::ArrayMaxFilter(TArrayView<const float> InView,int32 WindowSize,int32 WindowOrigin,TArray<float> & OutData)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551095)

Комментарий исходника

```
Max filter of array.

 Note: At array boundaries, this algorithm truncates windows where no valid array data exists. 

 InView contains data to be filtered.
 WindowSize determines the number of samples from InView analyzed to produce a value in OutData.
 WindowOrigin describes the offset from the windows first sample to the index of OutData. For example, if WindowOrigin = WindowSize/4, then OutData[i] = Max(InView[i - Window/4 : i + 3 * Window / 4]).
 OutData contains the produceds data.
```

<a id="sym-1552926"></a>

## Audio::ArrayGetEuclideanNorm

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 70 · prototype

```
void Audio::ArrayGetEuclideanNorm(TArrayView<const float> InView,float & OutEuclideanNorm)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551096)

Комментарий исходника

```
Computes the EuclideanNorm of the InView. Same as calculating the energy in window.
```

<a id="sym-1552927"></a>

## Audio::ArrayAbs

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 73 · prototype

```
void Audio::ArrayAbs(TArrayView<const float> InBuffer,TArrayView<float> OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551097)

Комментарий исходника

```
Absolute value of array elements
```

<a id="sym-1552928"></a>

## Audio::ArrayAbsInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 79 · prototype

```
void Audio::ArrayAbsInPlace(TArrayView<float> InBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551098)

Комментарий исходника

```
Absolute value of array elements in place.

 InBuffer contains the data to be manipulated.
```

<a id="sym-1552929"></a>

## Audio::ArrayClampMinInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 86 · prototype

```
void Audio::ArrayClampMinInPlace(TArrayView<float> InView,float InMin)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551099)

Комментарий исходника

```
Clamp minimum value of array in place.

 InView contains data to be clamped.
 InMin contains the minimum value allowable in InView.
```

<a id="sym-1552930"></a>

## Audio::ArrayClampMaxInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 93 · prototype

```
void Audio::ArrayClampMaxInPlace(TArrayView<float> InView,float InMax)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551100)

Комментарий исходника

```
Clamp maximum value of array in place.

 InView contains data to be clamped.
 InMax contains the maximum value allowable in InView.
```

<a id="sym-1552931"></a>

## Audio::ArrayClampInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 101 · prototype

```
void Audio::ArrayClampInPlace(TArrayView<float> InView,float InMin,float InMax)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551101)

Комментарий исходника

```
Clamp values in an array.

 InView is a view of a float array to be clamped.
 InMin is the minimum value allowable in the array.
 InMax is the maximum value allowable in the array.
```

<a id="sym-1552932"></a>

## Audio::ArrayMinMaxNormalize

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 108 · prototype

```
void Audio::ArrayMinMaxNormalize(TArrayView<const float> InView,TArray<float> & OutArray)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551102)

Комментарий исходника

```
Scale an array so the minimum is 0 and the maximum is 1

 InView is the view of a float array with the input data.
 OutArray is an array which will hold the normalized data.
```

<a id="sym-1552933"></a>

## Audio::ArrayMax

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 112 · prototype

```
void Audio::ArrayMax(const TArrayView<const float> & InView1,const TArrayView<const float> & InView2,const TArrayView<float> & OutView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551103)

Комментарий исходника

```
Element-wise Max
```

<a id="sym-1552934"></a>

## Audio::ArrayMaxAbsValue

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 117 · prototype

```
float Audio::ArrayMaxAbsValue(const TArrayView<const float> InView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551104)

Комментарий исходника

```
Returns the largest value of an array irrespective of sign (ex. {-3, 2, 1} would return 3).
 InView is a view of a float array to get the largest absolute value from.
```

<a id="sym-1552935"></a>

## Audio::ArrayMultiply

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 120 · prototype

```
void Audio::ArrayMultiply(TArrayView<const float> InFloatBufferA,TArrayView<const float> InFloatBufferB,TArrayView<float> OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551105)

Комментарий исходника

```
Multiply the second buffer by the first buffer.
```

<a id="sym-1552936"></a>

## Audio::ArrayMultiplyInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 123 · prototype

```
void Audio::ArrayMultiplyInPlace(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToMultiply)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551106)

Комментарий исходника

```
Multiply the second buffer in place by the first buffer.
```

<a id="sym-1552937"></a>

## Audio::ArrayComplexMultiplyInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 129 · prototype

```
void Audio::ArrayComplexMultiplyInPlace(TArrayView<const float> InValues1,TArrayView<float> InValues2)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551107)

Комментарий исходника

```
Multiplies two complex valued arrays element-wise. 
This assumes elements are in interleaved format [real_0, imag_0, ..., real_N, imag_N]
Stores result in InValues2
```

<a id="sym-1552938"></a>

## Audio::ArrayComplexMultiplyAdd

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 135 · prototype

```
void Audio::ArrayComplexMultiplyAdd(TArrayView<const float> InValues1,TArrayView<const float> InValues2,TArrayView<float> OutArray)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551108)

Комментарий исходника

```
Multiplies two complex valued arrays element-wise.
This assumes elements are in interleaved format [real_0, imag_0, ..., real_N, imag_N]
Adds result to OutArray
```

<a id="sym-1552939"></a>

## Audio::ArrayMultiplyByConstant

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 138 · prototype

```
void Audio::ArrayMultiplyByConstant(TArrayView<const float> InFloatBuffer,float InValue,TArrayView<float> OutFloatBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551109)

Комментарий исходника

```
Multiplies the input float buffer with the given value.
```

<a id="sym-1552940"></a>

## Audio::ArrayMultiplyByConstantInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 141 · prototype

```
void Audio::ArrayMultiplyByConstantInPlace(TArrayView<float> InOutBuffer,float InGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551110)

Комментарий исходника

```
Similar to ArrayMultiplyByConstant, but performs the multiply in place.
```

<a id="sym-1552941"></a>

## Audio::ArrayAddInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 148 · prototype

```
void Audio::ArrayAddInPlace(TArrayView<const float> InValues,TArrayView<float> InAccumulateValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551111)

Комментарий исходника

```
Add arrays element-wise in place. InAccumulateValues[i] += InValues[i]

 InValues is the array to add.
 InAccumulateValues is the array which holds the sum.
```

<a id="sym-1552942"></a>

## Audio::ArrayAddConstantInplace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 151 · prototype

```
void Audio::ArrayAddConstantInplace(TArrayView<float> InOutBuffer,float InConstant)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551112)

Комментарий исходника

```
Adds a constant to a buffer (useful for DC offset removal)
```

<a id="sym-1552943"></a>

## Audio::ArrayMultiplyAddInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 159 · prototype

```
void Audio::ArrayMultiplyAddInPlace(TArrayView<const float> InValues,float InMultiplier,TArrayView<float> InAccumulateValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551113)

Комментарий исходника

```
Multiply Add arrays element-wise in place. InAccumulateValues[i] += InMultiplier * InValues[i]

 @param InValues - The array to add.
 @param InMultiplier - The value to multiply against InValues
 @param InAccumulateValues - The array which holds the sum.
```

<a id="sym-1552944"></a>

## Audio::ArrayLerpAddInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 169 · prototype

```
void Audio::ArrayLerpAddInPlace(TArrayView<const float> InValues,float InStartMultiplier,float InEndMultiplier,TArrayView<float> InAccumulateValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551114)

Комментарий исходника

```
Linearly Interpolate Add arrays element-wise in place. InAccumulateValues[i] += ((1 - alpha) * InStartMultiplier + alpha * InEndMultipler) * InValues[i]
Interpolation is performed over the length of the array.

 @param InValues - The array to add.
 @param InStartMultiplier - The beginning value to multiply against InValues
 @param InEndMultiplier - The ending value to multiply against InValues
 @param InAccumulateValues - The array which holds the sum.
```

<a id="sym-1552945"></a>

## Audio::ArraySubtract

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 177 · prototype

```
void Audio::ArraySubtract(TArrayView<const float> InMinuend,TArrayView<const float> InSubtrahend,TArrayView<float> OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551115)

Комментарий исходника

```
Subract arrays element-wise. OutArray = InMinuend - InSubtrahend

 InMinuend is the array of data to be subtracted from.
 InSubtrahend is the array of data to subtract.
 OutBuffer is the array which holds the result.
```

<a id="sym-1552946"></a>

## Audio::ArraySubtractInPlace1

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 180 · prototype

```
void Audio::ArraySubtractInPlace1(TArrayView<const float> InMinuend,TArrayView<float> InOutSubtrahend)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551116)

Комментарий исходника

```
Performs element-wise in-place subtraction placing the result in the subtrahend. InOutSubtrahend = InMinuend - InOutSubtrahend
```

<a id="sym-1552947"></a>

## Audio::ArraySubtractInPlace2

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 183 · prototype

```
void Audio::ArraySubtractInPlace2(TArrayView<float> InOutMinuend,TArrayView<const float> InSubtrahend)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551117)

Комментарий исходника

```
Performs element-wise in-place subtraction placing the result in the minuend. InOutMinuend = InOutMinuend - InSubtrahend
```

<a id="sym-1552948"></a>

## Audio::ArraySubtractByConstantInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 186 · prototype

```
void Audio::ArraySubtractByConstantInPlace(TArrayView<float> InValues,float InSubtrahend)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551118)

Комментарий исходника

```
Subtract value from each element in InValues
```

<a id="sym-1552949"></a>

## Audio::ArraySquare

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 189 · prototype

```
void Audio::ArraySquare(TArrayView<const float> InValues,TArrayView<float> OutValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551119)

Комментарий исходника

```
Square values
```

<a id="sym-1552950"></a>

## Audio::ArraySquareInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 192 · prototype

```
void Audio::ArraySquareInPlace(TArrayView<float> InValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551120)

Комментарий исходника

```
Square values in place.
```

<a id="sym-1552951"></a>

## Audio::ArraySqrtInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 195 · prototype

```
void Audio::ArraySqrtInPlace(TArrayView<float> InValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551121)

Комментарий исходника

```
Take Square Root of values in place.
```

<a id="sym-1552952"></a>

## Audio::ArrayComplexConjugate

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 198 · prototype

```
void Audio::ArrayComplexConjugate(TArrayView<const float> InValues,TArrayView<float> OutValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551122)

Комментарий исходника

```
Perform complex conjugate of array.  Assumes complex numbers are interlaves [real_0, imag_0, real_1, image_1, ..., real_N, imag_N].
```

<a id="sym-1552953"></a>

## Audio::ArrayComplexConjugateInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 200 · prototype

```
void Audio::ArrayComplexConjugateInPlace(TArrayView<float> InValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551123)

<a id="sym-1552954"></a>

## Audio::ArrayMagnitudeToDecibelInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 203 · prototype

```
void Audio::ArrayMagnitudeToDecibelInPlace(TArrayView<float> InValues,float InMinimumDb)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551124)

Комментарий исходника

```
Convert magnitude values to decibel values in place. db = 20 * log10(val)
```

<a id="sym-1552955"></a>

## Audio::ArrayPowerToDecibelInPlace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 206 · prototype

```
void Audio::ArrayPowerToDecibelInPlace(TArrayView<float> InValues,float InMinimumDb)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551125)

Комментарий исходника

```
Convert power values to decibel values in place. db = 10 * log10(val)
```

<a id="sym-1552956"></a>

## Audio::ArrayComplexToPower

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 209 · prototype

```
void Audio::ArrayComplexToPower(TArrayView<const float> InComplexSamples,TArrayView<float> OutPowerSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551126)

Комментарий исходника

```
Compute power of complex data. Out[i] = Complex[2 * i] * Complex[2 * i] + Complex[2 * i + 1] * Complex[2 * i + 1]
```

<a id="sym-1552957"></a>

## Audio::ArrayComplexToPower

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 212 · prototype

```
void Audio::ArrayComplexToPower(TArrayView<const float> InRealSamples,TArrayView<const float> InImaginarySamples,TArrayView<float> OutPowerSamples)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551127)

Комментарий исходника

```
Compute power of complex data. Out[i] = Real[i] * Real[i] + Imaginary[i] * Imaginary[i]
```

<a id="sym-1552958"></a>

## Audio::ArrayUnderflowClamp

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 216 · prototype

```
void Audio::ArrayUnderflowClamp(TArrayView<float> InOutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551128)

Комментарий исходника

```
Sets a values to zero if value is denormal. Denormal numbers significantly slow down floating point operations.
```

<a id="sym-1552959"></a>

## Audio::ArrayRangeClamp

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 219 · prototype

```
void Audio::ArrayRangeClamp(TArrayView<float> InOutBuffer,float InMinValue,float InMaxValue)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551129)

Комментарий исходника

```
Clamps the values in a buffer between a min and max value.
```

<a id="sym-1552960"></a>

## Audio::ArraySetToConstantInplace

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 222 · prototype

```
void Audio::ArraySetToConstantInplace(TArrayView<float> InOutBuffer,float InConstant)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551130)

Комментарий исходника

```
Sets a constant to a buffer (useful for DC offset application)
```

<a id="sym-1552961"></a>

## Audio::ArrayWeightedSum

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 225 · prototype

```
void Audio::ArrayWeightedSum(TArrayView<const float> InBuffer1,float InGain1,TArrayView<const float> InBuffer2,float InGain2,TArrayView<float> OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551131)

Комментарий исходника

```
Performs an element-wise weighted sum OutputBuffer = (InBuffer1 x InGain1) + (InBuffer2 x InGain2)
```

<a id="sym-1552962"></a>

## Audio::ArrayWeightedSum

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 228 · prototype

```
void Audio::ArrayWeightedSum(TArrayView<const float> InBuffer1,float InGain1,TArrayView<const float> InBuffer2,TArrayView<float> OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551132)

Комментарий исходника

```
Performs an element-wise weighted sum OutputBuffer = (InBuffer1 x InGain1) + InBuffer2
```

<a id="sym-1552963"></a>

## Audio::ArrayFade

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 233 · prototype

```
void Audio::ArrayFade(TArrayView<float> InOutBuffer,const float StartValue,const float EndValue)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551133)

Комментарий исходника

```
if the buffer needs to fade all channels uniformly.
```

<a id="sym-1552964"></a>

## Audio::ArrayFade

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 234 · prototype

```
void Audio::ArrayFade(TArrayView<const float> InBuffer,const float InStartValue,const float InEndValue,TArrayView<float> OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551134)

<a id="sym-1552965"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 237 · prototype

```
void Audio::ArrayMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo,const float Gain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551135)

Комментарий исходника

```
Takes buffer InFloatBuffer, optionally multiplies it by Gain, and adds it to BufferToSumTo.
```

<a id="sym-1552966"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 238 · prototype

```
void Audio::ArrayMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551136)

<a id="sym-1552967"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 241 · prototype

```
void Audio::ArrayMixIn(TArrayView<const int16> InPcm16Buffer,TArrayView<float> BufferToSumTo,const float Gain=1.0f)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551138)

Комментарий исходника

```
Takes buffer InPcm16Buffer, converts it to float and optionally multiplies it by Gain, and adds it to BufferToSumTo.
```

<a id="sym-1552968"></a>

## Audio::ArrayMixIn

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 244 · prototype

```
void Audio::ArrayMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo,const float StartGain,const float EndGain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551137)

Комментарий исходника

```
This version of ArrayMixIn will fade from StartGain to EndGain.
```

<a id="sym-1552969"></a>

## Audio::ArrayFilterAndMixIn

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 248 · prototype

```
void Audio::ArrayFilterAndMixIn(TArrayView<const float> InFloatBuffer,TArrayView<float> BufferToSumTo,const float Gain,const int32 InNumChannels,bool bEnableLPF,float InLpfCutoff,bool bEnableHPF,float InHpfCutoff,FInterpolatedLPF & InLpf,FInterpolatedHPF & InHpf,FAlignedFloatBuffer & ScratchBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551139)

<a id="sym-1552970"></a>

## Audio::ArrayFloatToPcm16

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 250 · prototype

```
void Audio::ArrayFloatToPcm16(TArrayView<const float> InView,TArrayView<int16> OutView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551140)

<a id="sym-1552971"></a>

## Audio::ArrayPcm16ToFloat

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 251 · prototype

```
void Audio::ArrayPcm16ToFloat(TArrayView<const int16> InView,TArrayView<float> OutView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551141)

<a id="sym-1552972"></a>

## Audio::ArrayFloatToPcm24

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 254 · prototype

```
void Audio::ArrayFloatToPcm24(TArrayView<const float> InView,TArrayView<int8> OutView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551143)

Комментарий исходника

```
Converts float PCM data to 24 bit integer PCM data
```

<a id="sym-1552973"></a>

## Audio::AssignPcm24Value

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 256 · prototype

```
void Audio::AssignPcm24Value(int8 * OutPtr,const int32 InValue,const bool bIsOutputLittleEndian)
```

Комментарий исходника

```
Copies 24 bits of a 32 bit integer (assumes data has been clamped to 24-bits)
```

<a id="sym-1552974"></a>

## Audio::ArrayFloatToPcm32

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 258 · prototype

```
void Audio::ArrayFloatToPcm32(TArrayView<const float> InView,TArrayView<int32> OutView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551144)

Комментарий исходника

```
Converts float PCM data to 32 bit integer PCM data
```

<a id="sym-1552975"></a>

## Audio::ArrayFloatToPcmDouble

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 260 · prototype

```
void Audio::ArrayFloatToPcmDouble(TArrayView<const float> InView,TArrayView<double> OutView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551145)

Комментарий исходника

```
Converts float PCM data to double PCM data
```

<a id="sym-1552976"></a>

## Audio::ArrayInterleave

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 263 · prototype

```
void Audio::ArrayInterleave(const TArray<FAlignedFloatBuffer> & InBuffers,FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551146)

Комментарий исходника

```
Interleaves samples from an array of input buffers
```

<a id="sym-1552977"></a>

## Audio::ArrayInterleave

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 266 · prototype

```
void Audio::ArrayInterleave(const float * const * RESTRICT InBuffers,float * RESTRICT OutBuffer,const int32 InFrames,const int32 InChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551147)

Комментарий исходника

```
Interleaves samples from an array of input buffers
```

<a id="sym-1552978"></a>

## Audio::ArrayDeinterleave

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 269 · prototype

```
void Audio::ArrayDeinterleave(const FAlignedFloatBuffer & InBuffer,TArray<FAlignedFloatBuffer> & OutBuffers,const int32 InChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551148)

Комментарий исходника

```
Interleaves samples from an array of input buffers
```

<a id="sym-1552979"></a>

## Audio::ArrayDeinterleave

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 272 · prototype

```
void Audio::ArrayDeinterleave(const TArrayView<const float> InView,TArray<FAlignedFloatBuffer> & OutBuffers,const int32 InChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551149)

Комментарий исходника

```
Interleaves samples from an array of input buffers
```

<a id="sym-1552980"></a>

## Audio::ArrayDeinterleave

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 275 · prototype

```
void Audio::ArrayDeinterleave(const float * RESTRICT InBuffer,float * const * RESTRICT OutBuffers,const int32 InFrames,const int32 InChannels)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551150)

Комментарий исходника

```
Interleaves samples from an array of input buffers
```

<a id="sym-1552981"></a>

## Audio::ArrayInterpolate

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 278 · prototype

```
void Audio::ArrayInterpolate(const float * RESTRICT InBuffer,float * RESTRICT OutBuffer,const int32 NumInSamples,const int32 NumOutSamples)
```

Комментарий исходника

```
Interpolates a Mono audio buffer.
```

<a id="sym-1552982"></a>

## Audio::ArrayInt16SwapBytes

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 281 · prototype

```
void Audio::ArrayInt16SwapBytes(TArrayView<int16> InView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551152)

Комментарий исходника

```
Vectorized 16-bit integer byte swapping.
```

<a id="sym-1552983"></a>

## Audio::ArrayInt24SwapBytes

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 284 · prototype

```
void Audio::ArrayInt24SwapBytes(TArrayView<int8> InView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551153)

Комментарий исходника

```
Vectorized 24-bit integer byte swapping.
```

<a id="sym-1552984"></a>

## Audio::ArrayInt32SwapBytes

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 287 · prototype

```
void Audio::ArrayInt32SwapBytes(TArrayView<int32> InView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551154)

Комментарий исходника

```
Vectorized 32-bit integer byte swapping.
```

<a id="sym-1552985"></a>

## Audio::ArrayFloatSwapBytes

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 290 · prototype

```
void Audio::ArrayFloatSwapBytes(TArrayView<float> InView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551155)

Комментарий исходника

```
Vectorized 32-bit float byte swapping.
```

<a id="sym-1552986"></a>

## Audio::ArrayDoubleSwapBytes

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 293 · prototype

```
void Audio::ArrayDoubleSwapBytes(TArrayView<double> InView)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551156)

Комментарий исходника

```
Vectorized 64-bit float byte swapping.
```

<a id="sym-1552987"></a>

## Audio::IsHostLittleEndian

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 297 · function

```
bool Audio::IsHostLittleEndian()
```

AST · строки 297–304

```
299 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
300   Возвращает true
301   Ветка препроцессора — #else
302     Возвращает false
```

<a id="sym-1552988"></a>

## Audio::ArrayAPFLongDelayProcess

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 307 · prototype

```
void Audio::ArrayAPFLongDelayProcess(const float * InSamples,const float * InDelaySamples,const int32 InNum,float * OutSamples,float * OutDelaySamples,const float Gain)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551157)

Комментарий исходника

```
All Pass Filter with a long delay.
```

<a id="sym-1552989"></a>

## Audio::ArrayLerpFractionalDelay

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 310 · prototype

```
void Audio::ArrayLerpFractionalDelay(const float * InSamples,const float * InDelays,const float * DelayData,const int * IntegerDelays,int * UpperDelayPos,int * LowerDelayPos,const int32 InNum,float * OutSamples,const float MaxDelay)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551158)

Комментарий исходника

```
Fractional delay using linear interpolation.
```

<a id="sym-1552990"></a>

## Audio::ArrayScaledComplexConjugate

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 313 · prototype

```
void Audio::ArrayScaledComplexConjugate(const float * RESTRICT InValues,const int32 Num,float * RESTRICT OutValues,const float Scale)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551159)

Комментарий исходника

```
Perform complex conjugate as well as scale.
```

<a id="sym-1552991"></a>

## Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 335 · prototype

```
Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform(const FContiguousSparse2DKernelTransform &)
```

Явное объявление · строки 335–335

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1552992"></a>

## Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 336 · prototype

```
Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform(const FContiguousSparse2DKernelTransform &&)
```

Явное объявление · строки 336–336

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1552993"></a>

## Audio::FContiguousSparse2DKernelTransform::operator =

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 337 · prototype

```
FContiguousSparse2DKernelTransform & Audio::FContiguousSparse2DKernelTransform::operator =(const FContiguousSparse2DKernelTransform &)
```

Явное объявление · строки 337–337

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1552994"></a>

## Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 343 · prototype

```
Audio::FContiguousSparse2DKernelTransform::FContiguousSparse2DKernelTransform(const int32 NumInElements,const int32 NumOutElements)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551160)

Комментарий исходника

```
NumInElements sets the expected number of input array elements as well as the number of elements in a row.
NumOutElements sets the number of output array elements as well as the number or rows.
```

<a id="sym-1552995"></a>

## Audio::FContiguousSparse2DKernelTransform::~FContiguousSparse2DKernelTransform

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 344 · prototype

```
Audio::FContiguousSparse2DKernelTransform::~FContiguousSparse2DKernelTransform()
```

[Разбор связанной реализации](symbols-1552.md#sym-1551161)

<a id="sym-1552996"></a>

## Audio::FContiguousSparse2DKernelTransform::GetNumInElements

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 347 · prototype

```
int32 Audio::FContiguousSparse2DKernelTransform::GetNumInElements() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551162)

Комментарий исходника

```
Returns the required size of the input array
```

<a id="sym-1552997"></a>

## Audio::FContiguousSparse2DKernelTransform::GetNumOutElements

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 350 · prototype

```
int32 Audio::FContiguousSparse2DKernelTransform::GetNumOutElements() const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551163)

Комментарий исходника

```
Returns the size of the output array
```

<a id="sym-1552998"></a>

## Audio::FContiguousSparse2DKernelTransform::SetRow

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 358 · prototype

```
void Audio::FContiguousSparse2DKernelTransform::SetRow(const int32 RowIndex,const int32 StartIndex,TArrayView<const float> OffsetValues)
```

[Разбор связанной реализации](symbols-1552.md#sym-1551164)

Комментарий исходника

```
Set the kernel values for an individual row.

 RowIndex determines which row is being set.
 StartIndex denotes the offset into the row where the OffsetValues will be inserted.
 OffsetValues contains the contiguous chunk of values which represent all the nonzero elements in the row.
```

<a id="sym-1552999"></a>

## Audio::FContiguousSparse2DKernelTransform::TransformArray

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 365 · prototype

```
void Audio::FContiguousSparse2DKernelTransform::TransformArray(TArrayView<const float> InView,TArray<float> & OutArray) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551165)

Комментарий исходника

```
Transforms the input array given the kernel.

 InView is the array to be transformed. It must have `NumInElements` number of elements.
 OutArray is the transformed array. It will have `NumOutElements` number of elements.
```

<a id="sym-1553000"></a>

## Audio::FContiguousSparse2DKernelTransform::TransformArray

Source/Runtime/SignalProcessing/Public/DSP/FloatArrayMath.h, строка 372 · prototype

```
void Audio::FContiguousSparse2DKernelTransform::TransformArray(TArrayView<const float> InView,FAlignedFloatBuffer & OutArray) const
```

[Разбор связанной реализации](symbols-1552.md#sym-1551166)

Комментарий исходника

```
Transforms the input array given the kernel.

 InView is the array to be transformed. It must have `NumInElements` number of elements.
 OutArray is the transformed array. It will have `NumOutElements` number of elements.
```

