# Записи 773001–774000

[По модулям](README.md) · [Предыдущий том](symbols-0773.md) · [Следующий том](symbols-0775.md)

<a id="sym-773001"></a>

## HdResampleNeighbors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 53 · prototype

```
HD_API VtValue HdResampleNeighbors(float alpha,const VtValue & v0,const VtValue & v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-773002"></a>

## HdResampleRawTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 60 · function

```
T HdResampleRawTimeSamples(float u,size_t numSamples,const float * us,const T * vs)
```

AST · строки 60–98

```
66 Если (numSamples == 0)
67   Вызывает TF_CODING_ERROR("HdResampleRawTimeSamples: Zero samples provided")
68   Возвращает T()
71 Объявляет — size_t i=0;
72 Цикл — for (; i < numSamples; ++i)
73   Если (us[i] == u)
75     Возвращает vs[i]
77   Если (us[i] > u)
78     Выходит из ближайшего цикла или switch — break;
81 Если (i == 0)
83   Возвращает vs[0]
84 Иначе
84   Если (i == numSamples)
86     Возвращает vs[numSamples-1]
87   Иначе
87     Если (us[i] == us[i-1])
90       Вызывает TF_WARN("HdResampleRawTimeSamples: overlapping samples at %f; " "using first sample", us[i])
92       Возвращает vs[i-1]
93     Иначе
95       Объявляет — float alpha = (u-us[i-1]) / (us[i]-us[i-1]);
96       Возвращает HdResampleNeighbors(alpha, vs[i-1], vs[i])
```

<a id="sym-773003"></a>

## HdResampleRawTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 105 · function

```
std::pair<T,VtIntArray> HdResampleRawTimeSamples(float u,size_t numSamples,const float * us,const T * vs,const VtIntArray * is)
```

AST · строки 105–147

```
112 Если (numSamples == 0)
113   Вызывает TF_CODING_ERROR("HdResampleRawTimeSamples: Zero samples provided")
114   Возвращает std::pair<T, VtIntArray>(T(), VtIntArray(0))
117 Объявляет — size_t i=0;
118 Цикл — for (; i < numSamples; ++i)
119   Если (us[i] == u)
121     Возвращает std::pair<T, VtIntArray>(vs[i], is[i])
123   Если (us[i] > u)
124     Выходит из ближайшего цикла или switch — break;
127 Если (i == 0)
129   Возвращает std::pair<T, VtIntArray>(vs[0], is[0])
130 Иначе
130   Если (i == numSamples)
132     Возвращает std::pair<T, VtIntArray>(vs[numSamples-1], is[numSamples-1])
133   Иначе
133     Если (us[i] == us[i-1])
136       Вызывает TF_WARN("HdResampleRawTimeSamples: overlapping samples at %f; " "using first sample", us[i])
138       Возвращает std::pair<T, VtIntArray>(vs[i-1], is[i-1])
139     Иначе
142       Объявляет — float alpha = (us[i]-u) / (us[i]-us[i-1]);
143       Возвращает std::pair<T, VtIntArray>( HdResampleNeighbors(alpha, vs[i-1], vs[i]), is[i-1])
```

<a id="sym-773004"></a>

## HdGetContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 157 · prototype

```
bool HdGetContributingSampleTimesForInterval(size_t count,const float * sampleTimes,float startTime,float endTime,std::vector<float> * outSampleTimes)
```

Реализация для этой записи пока не установлена.

<a id="sym-773005"></a>

## HdTimeSampleArray::HdTimeSampleArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 172 · function

```
HdTimeSampleArray::HdTimeSampleArray()
```

AST · строки 172–176

```
173 Вызывает times.resize(CAPACITY)
174 Вызывает values.resize(CAPACITY)
175 Записывает в count значение 0
```

<a id="sym-773006"></a>

## HdTimeSampleArray::HdTimeSampleArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 178 · function

```
HdTimeSampleArray::HdTimeSampleArray(const HdTimeSampleArray & rhs)
```

AST · строки 178–182

```
179 Записывает в times значение rhs.times
180 Записывает в values значение rhs.values
181 Записывает в count значение rhs.count
```

<a id="sym-773007"></a>

## HdTimeSampleArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 184 · function

```
HdTimeSampleArray & HdTimeSampleArray::operator =(const HdTimeSampleArray & rhs)
```

Границы Ctags · строки 184–189

```
185 Записывает в times значение rhs.times
186 Записывает в values значение rhs.values
187 Записывает в count значение rhs.count
188 Возвращает *this
```

<a id="sym-773008"></a>

## HdTimeSampleArray::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 192 · function

```
void HdTimeSampleArray::Resize(unsigned int newSize)
```

AST · строки 192–196

```
193 Вызывает times.resize(newSize)
194 Вызывает values.resize(newSize)
195 Записывает в count значение newSize
```

<a id="sym-773009"></a>

## HdTimeSampleArray::Resample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 200 · function

```
TYPE HdTimeSampleArray::Resample(float u) const
```

AST · строки 200–202

```
201 Возвращает HdResampleRawTimeSamples(u, count, times.data(), values.data())
```

<a id="sym-773010"></a>

## HdTimeSampleArray::UnboxFrom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 208 · function

```
bool HdTimeSampleArray::UnboxFrom(HdTimeSampleArray<VtValue,CAPACITY> const & box)
```

AST · строки 208–222

```
209 Объявляет — bool ret = true;
210 Вызывает Resize(box.count)
211 Записывает в times значение box.times
212 Цикл — for (size_t i=0; i < box.count; ++i)
213   Если (box.values[i].template IsHolding<TYPE>() && box.values[i].GetArraySize() > 0)
215     Записывает в values[i] значение box.values[i].template Get<TYPE>()
216   Иначе
217     Записывает в values[i] значение TYPE()
218     Записывает в ret значение false
221 Возвращает ret
```

<a id="sym-773011"></a>

## HdTimeSampleArray::GetContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 225 · function

```
bool HdTimeSampleArray::GetContributingSampleTimesForInterval(const float startTime,const float endTime,std::vector<float> * const outSampleTimes) const
```

AST · строки 225–231

```
229 Возвращает HdGetContributingSampleTimesForInterval( count, times.data(), startTime, endTime, outSampleTimes)
```

<a id="sym-773012"></a>

## HdIndexedTimeSampleArray::HdIndexedTimeSampleArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 243 · function

```
HdIndexedTimeSampleArray::HdIndexedTimeSampleArray()
```

AST · строки 243–245

```
243 Инициализирует — : HdTimeSampleArray<TYPE, CAPACITY>()
244 Вызывает indices.resize(CAPACITY)
```

<a id="sym-773013"></a>

## HdIndexedTimeSampleArray::HdIndexedTimeSampleArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 247 · function

```
HdIndexedTimeSampleArray::HdIndexedTimeSampleArray(const HdIndexedTimeSampleArray & rhs)
```

AST · строки 247–250

```
247 Инициализирует — : HdTimeSampleArray<TYPE, CAPACITY>(rhs)
249 Записывает в indices значение rhs.indices
```

<a id="sym-773014"></a>

## HdIndexedTimeSampleArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 253 · function

```
HdIndexedTimeSampleArray & HdIndexedTimeSampleArray::operator =(const HdIndexedTimeSampleArray & rhs)
```

AST · строки 253–259

```
254 Записывает в this->times значение rhs.times
255 Записывает в this->values значение rhs.values
256 Записывает в this->count значение rhs.count
257 Записывает в indices значение rhs.indices
258 Возвращает *this
```

<a id="sym-773015"></a>

## HdIndexedTimeSampleArray::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 262 · function

```
void HdIndexedTimeSampleArray::Resize(unsigned int newSize)
```

AST · строки 262–265

```
263 Вызывает HdTimeSampleArray<TYPE, CAPACITY>::Resize(newSize)
264 Вызывает indices.resize(newSize)
```

<a id="sym-773016"></a>

## HdIndexedTimeSampleArray::ResampleIndexed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 269 · function

```
std::pair<TYPE,VtIntArray> HdIndexedTimeSampleArray::ResampleIndexed(float u) const
```

AST · строки 269–272

```
270 Возвращает HdResampleRawTimeSamples(u, this->count, this->times.data(), this->values.data(), indices.data())
```

<a id="sym-773017"></a>

## HdIndexedTimeSampleArray::UnboxFrom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/timeSampleArray.h, строка 278 · function

```
bool HdIndexedTimeSampleArray::UnboxFrom(HdIndexedTimeSampleArray<VtValue,CAPACITY> const & box)
```

AST · строки 278–293

```
279 Объявляет — bool ret = true;
280 Вызывает Resize(box.count)
281 Записывает в this->times значение box.times
282 Записывает в indices значение box.indices
283 Цикл — for (size_t i=0; i < box.count; ++i)
284   Если (box.values[i].template IsHolding<TYPE>() && box.values[i].GetArraySize() > 0)
286     Записывает в this->values[i] значение box.values[i].template Get<TYPE>()
287   Иначе
288     Записывает в this->values[i] значение TYPE()
289     Записывает в ret значение false
292 Возвращает ret
```

<a id="sym-773018"></a>

## HdPrimTypeIsGprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 338 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE HD_API bool HdPrimTypeIsGprim(TfToken const & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773019"></a>

## HdPrimTypeIsLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 341 · prototype

```
HD_API bool HdPrimTypeIsLight(TfToken const & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773020"></a>

## HdPrimTypeSupportsGeomSubsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 344 · prototype

```
HD_API bool HdPrimTypeSupportsGeomSubsets(const TfToken & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773021"></a>

## HdLightPrimTypeTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 347 · prototype

```
HD_API const TfTokenVector & HdLightPrimTypeTokens()
```

Реализация для этой записи пока не установлена.

<a id="sym-773022"></a>

## HdAovTokensMakePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 428 · prototype

```
HD_API TfToken HdAovTokensMakePrimvar(TfToken const & primvar)
```

Реализация для этой записи пока не установлена.

<a id="sym-773023"></a>

## HdAovTokensMakeLpe

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 431 · prototype

```
HD_API TfToken HdAovTokensMakeLpe(TfToken const & lpe)
```

Реализация для этой записи пока не установлена.

<a id="sym-773024"></a>

## HdAovTokensMakeShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 434 · prototype

```
HD_API TfToken HdAovTokensMakeShader(TfToken const & shader)
```

Реализация для этой записи пока не установлена.

<a id="sym-773025"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 532 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdTokens,HD_API,HD_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773026"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 533 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdInstancerTokens,HD_API,HD_INSTANCER_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773027"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 534 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdReprTokens,HD_API,HD_REPR_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773028"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 535 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdCullStyleTokens,HD_API,HD_CULLSTYLE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773029"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 536 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdModelDrawModeTokens,HD_API,HD_MODEL_DRAWMODE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773030"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 538 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdPerfTokens,HD_API,HD_PERF_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773031"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 539 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdShaderTokens,HD_API,HD_SHADER_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773032"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 540 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdMaterialTagTokens,HD_API,HD_MATERIALTAG_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773033"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 541 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdMaterialTerminalTokens,HD_API,HD_MATERIAL_TERMINAL_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773034"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 543 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdRenderTagTokens,HD_API,HD_RENDERTAG_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773035"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 544 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdRenderContextTokens,HD_API,HD_RENDER_CONTEXT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773036"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 545 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdOptionTokens,HD_API,HD_OPTION_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773037"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 546 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdLightTypeTokens,HD_API,HD_LIGHT_TYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773038"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 547 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdLightFilterTypeTokens,HD_API,HD_LIGHT_FILTER_TYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773039"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 549 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdRprimTypeTokens,HD_API,HD_RPRIMTYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773040"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 550 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdSprimTypeTokens,HD_API,HD_SPRIMTYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773041"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 551 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdBprimTypeTokens,HD_API,HD_BPRIMTYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773042"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 552 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdPrimTypeTokens,HD_API,HD_PRIMTYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773043"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 553 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdPrimvarRoleTokens,HD_API,HD_PRIMVAR_ROLE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773044"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 554 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdAovTokens,HD_API,HD_AOV_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773045"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 555 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdRenderSettingsTokens,HD_API,HD_RENDER_SETTINGS_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773046"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 556 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdRenderSettingsPrimTokens,HD_API,HD_RENDER_SETTINGS_PRIM_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773047"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 558 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdAspectRatioConformPolicyTokens,HD_API,HD_ASPECT_RATIO_CONFORM_POLICY)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773048"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 560 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdResourceTypeTokens,HD_API,HD_RESOURCE_TYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773049"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 561 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdSceneIndexEmulationTokens,HD_API,HD_SCENE_INDEX_EMULATION_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773050"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 563 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdCollectionEmulationTokens,HD_API,HD_COLLECTION_EMULATION_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773051"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 565 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdSkinningInputTokens,HD_API,HD_SKINNING_INPUT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773052"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/tokens.h, строка 567 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdSkinningSkelInputTokens,HD_API,HD_SKINNING_SKEL_INPUT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773053"></a>

## HdTopology::HdTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/topology.h, строка 23 · function

```
HdTopology::HdTopology()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-773054"></a>

## HdTopology::~HdTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/topology.h, строка 24 · function

```
HdTopology::~HdTopology()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-773055"></a>

## HdTopology::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/topology.h, строка 27 · prototype

```
ID HdTopology::ComputeHash() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773056"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/topology.h, строка 31 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,HdTopology const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-773057"></a>

## HdSamplerParameters::HdSamplerParameters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 123 · prototype

```
HD_API HdSamplerParameters::HdSamplerParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-773058"></a>

## HdSamplerParameters::HdSamplerParameters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 126 · prototype

```
HD_API HdSamplerParameters::HdSamplerParameters(HdWrap wrapS,HdWrap wrapT,HdWrap wrapR,HdMinFilter minFilter,HdMagFilter magFilter,HdBorderColor borderColor=HdBorderColorTransparentBlack,bool enableCompare=false,HdCompareFunction compareFunction=HdCmpFuncNever,uint32_t maxAnisotropy=16)
```

Реализация для этой записи пока не установлена.

<a id="sym-773059"></a>

## HdSamplerParameters::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 134 · prototype

```
HD_API bool HdSamplerParameters::operator ==(const HdSamplerParameters & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773060"></a>

## HdSamplerParameters::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 137 · prototype

```
HD_API bool HdSamplerParameters::operator !=(const HdSamplerParameters & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773061"></a>

## HdConvertFloatToFixed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 146 · function

```
int HdConvertFloatToFixed(float v,int b)
```

AST · строки 146–151

```
148 Возвращает int( std::round( std::min(std::max(v, -1.0f), 1.0f) * (float(1 << (b-1)) - 1.0f)))
```

<a id="sym-773062"></a>

## HdConvertFixedToFloat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 154 · function

```
float HdConvertFixedToFloat(int v,int b)
```

AST · строки 154–159

```
156 Возвращает float( std::max(-1.0f, (v / (float(1 << (b-1)) - 1.0f))))
```

<a id="sym-773063"></a>

## HdVec4f_2_10_10_10_REV::HdVec4f_2_10_10_10_REV

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 170 · function

```
HdVec4f_2_10_10_10_REV::HdVec4f_2_10_10_10_REV()
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-773064"></a>

## HdVec4f_2_10_10_10_REV::HdVec4f_2_10_10_10_REV

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 173 · function

```
HdVec4f_2_10_10_10_REV::HdVec4f_2_10_10_10_REV(Vec3Type const & value)
```

AST · строки 173–178

```
174 Записывает в x значение HdConvertFloatToFixed(value[0], 10)
175 Записывает в y значение HdConvertFloatToFixed(value[1], 10)
176 Записывает в z значение HdConvertFloatToFixed(value[2], 10)
177 Записывает в w значение 0
```

<a id="sym-773065"></a>

## HdVec4f_2_10_10_10_REV::HdVec4f_2_10_10_10_REV

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 180 · function

```
HdVec4f_2_10_10_10_REV::HdVec4f_2_10_10_10_REV(int const value)
```

AST · строки 180–187

```
181 Объявляет — HdVec4f_2_10_10_10_REV const* other = reinterpret_cast<HdVec4f_2_10_10_10_REV const*>(&value);
183 Записывает в x значение other->x
184 Записывает в y значение other->y
185 Записывает в z значение other->z
186 Записывает в w значение other->w
```

<a id="sym-773066"></a>

## HdVec4f_2_10_10_10_REV::GetAsVec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 190 · function

```
Vec3Type HdVec4f_2_10_10_10_REV::GetAsVec() const
```

AST · строки 190–194

```
191 Возвращает Vec3Type(HdConvertFixedToFloat(x, 10), HdConvertFixedToFloat(y, 10), HdConvertFixedToFloat(z, 10))
```

<a id="sym-773067"></a>

## HdVec4f_2_10_10_10_REV::GetAsInt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 196 · function

```
int HdVec4f_2_10_10_10_REV::GetAsInt() const
```

AST · строки 196–199

```
197 Объявляет — int const* asInt = reinterpret_cast<int const*>(this);
198 Возвращает *asInt
```

<a id="sym-773068"></a>

## HdVec4f_2_10_10_10_REV::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 201 · function

```
bool HdVec4f_2_10_10_10_REV::operator ==(const HdVec4f_2_10_10_10_REV & other) const
```

AST · строки 201–206

```
202 Возвращает (other.w == w && other.z == z && other.y == y && other.x == x)
```

<a id="sym-773069"></a>

## HdVec4f_2_10_10_10_REV::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 207 · function

```
bool HdVec4f_2_10_10_10_REV::operator !=(const HdVec4f_2_10_10_10_REV & other) const
```

AST · строки 207–209

```
208 Возвращает !(*this == other)
```

<a id="sym-773070"></a>

## HdTupleType::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 347 · function

```
bool HdTupleType::operator <(HdTupleType const & rhs) const
```

AST · строки 347–349

```
348 Возвращает (type < rhs.type) || (type == rhs.type && count < rhs.count)
```

<a id="sym-773071"></a>

## HdTupleType::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 350 · function

```
bool HdTupleType::operator ==(HdTupleType const & rhs) const
```

AST · строки 350–352

```
351 Возвращает type == rhs.type && count == rhs.count
```

<a id="sym-773072"></a>

## HdTupleType::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 353 · function

```
bool HdTupleType::operator !=(HdTupleType const & rhs) const
```

AST · строки 353–355

```
354 Возвращает !(*this == rhs)
```

<a id="sym-773073"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 361 · function

```
void TfHashAppend(HashState & h,HdTupleType const & tt)
```

Передаёт управление h.Append с аргументами tt.type, tt.count. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает h.Append(tt.type, tt.count)
```

<a id="sym-773074"></a>

## HdGetValueData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 369 · prototype

```
HD_API const void * HdGetValueData(const VtValue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-773075"></a>

## HdGetValueTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 375 · prototype

```
HD_API HdTupleType HdGetValueTupleType(const VtValue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-773076"></a>

## HdGetComponentType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 382 · prototype

```
HD_API HdType HdGetComponentType(HdType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773077"></a>

## HdGetComponentCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 387 · prototype

```
HD_API size_t HdGetComponentCount(HdType t)
```

Реализация для этой записи пока не установлена.

<a id="sym-773078"></a>

## HdDataSizeOfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 391 · prototype

```
HD_API size_t HdDataSizeOfType(HdType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773079"></a>

## HdDataSizeOfTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 395 · prototype

```
HD_API size_t HdDataSizeOfTupleType(HdTupleType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773080"></a>

## HdGetComponentFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 464 · prototype

```
HD_API HdFormat HdGetComponentFormat(HdFormat f)
```

Реализация для этой записи пока не установлена.

<a id="sym-773081"></a>

## HdGetComponentCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 468 · prototype

```
HD_API size_t HdGetComponentCount(HdFormat f)
```

Реализация для этой записи пока не установлена.

<a id="sym-773082"></a>

## HdDataSizeOfFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/types.h, строка 473 · prototype

```
HD_API size_t HdDataSizeOfFormat(HdFormat f)
```

Реализация для этой записи пока не установлена.

<a id="sym-773083"></a>

## HdUnitTestDelegate::HdUnitTestDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 39 · prototype

```
HD_API HdUnitTestDelegate::HdUnitTestDelegate(HdRenderIndex * parentIndex,SdfPath const & delegateID)
```

Реализация для этой записи пока не установлена.

<a id="sym-773084"></a>

## HdUnitTestDelegate::SetUseInstancePrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 42 · function

```
void HdUnitTestDelegate::SetUseInstancePrimvars(bool v)
```

Выполняет присваивание _hasInstancePrimvars из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в _hasInstancePrimvars значение v
```

<a id="sym-773085"></a>

## HdUnitTestDelegate::SetRefineLevel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 45 · prototype

```
HD_API void HdUnitTestDelegate::SetRefineLevel(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-773086"></a>

## HdUnitTestDelegate::SetVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 48 · prototype

```
HD_API void HdUnitTestDelegate::SetVisibility(bool vis)
```

Реализация для этой записи пока не установлена.

<a id="sym-773087"></a>

## HdUnitTestDelegate::AddMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 53 · prototype

```
HD_API void HdUnitTestDelegate::AddMesh(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773088"></a>

## HdUnitTestDelegate::AddMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 56 · prototype

```
HD_API void HdUnitTestDelegate::AddMesh(SdfPath const & id,GfMatrix4f const & transform,VtVec3fArray const & points,VtIntArray const & numVerts,VtIntArray const & verts,bool guide=false,SdfPath const & instancerId=SdfPath (),TfToken const & scheme=PxOsdOpenSubdivTokens->catmullClark,TfToken const & orientation=HdTokens->rightHanded,bool doubleSided=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-773089"></a>

## HdUnitTestDelegate::AddMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 68 · prototype

```
HD_API void HdUnitTestDelegate::AddMesh(SdfPath const & id,GfMatrix4f const & transform,VtVec3fArray const & points,VtIntArray const & numVerts,VtIntArray const & verts,VtIntArray const & holes,PxOsdSubdivTags const & subdivTags,VtValue const & color,HdInterpolation colorInterpolation,VtValue const & opacity,HdInterpolation opacityInterpolation,bool guide=false,SdfPath const & instancerId=SdfPath (),TfToken const & scheme=PxOsdOpenSubdivTokens->catmullClark,TfToken const & orientation=HdTokens->rightHanded,bool doubleSided=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-773090"></a>

## HdUnitTestDelegate::AddMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 86 · prototype

```
HD_API void HdUnitTestDelegate::AddMesh(SdfPath const & id,GfMatrix4f const & transform,VtVec3fArray const & points,VtIntArray const & numVerts,VtIntArray const & verts,VtIntArray const & holes,PxOsdSubdivTags const & subdivTags,VtValue const & color,VtIntArray const & colorIndices,HdInterpolation colorInterpolation,VtValue const & opacity,VtIntArray const & opacityIndices,HdInterpolation opacityInterpolation,bool guide=false,SdfPath const & instancerId=SdfPath (),TfToken const & scheme=PxOsdOpenSubdivTokens->catmullClark,TfToken const & orientation=HdTokens->rightHanded,bool doubleSided=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-773091"></a>

## HdUnitTestDelegate::SetMeshCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 106 · prototype

```
HD_API void HdUnitTestDelegate::SetMeshCullStyle(SdfPath const & id,HdCullStyle const & cullstyle)
```

Реализация для этой записи пока не установлена.

<a id="sym-773092"></a>

## HdUnitTestDelegate::AddCube

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 110 · prototype

```
HD_API void HdUnitTestDelegate::AddCube(SdfPath const & id,GfMatrix4f const & transform,bool guide=false,SdfPath const & instancerId=SdfPath (),TfToken const & scheme=PxOsdOpenSubdivTokens->catmullClark)
```

Реализация для этой записи пока не установлена.

<a id="sym-773093"></a>

## HdUnitTestDelegate::AddCube

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 115 · prototype

```
HD_API void HdUnitTestDelegate::AddCube(SdfPath const & id,GfMatrix4f const & transform,bool guide,SdfPath const & instancerId,TfToken const & scheme,VtValue const & color,HdInterpolation colorInterpolation,VtValue const & opacity,HdInterpolation opacityInterpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-773094"></a>

## HdUnitTestDelegate::AddGrid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 122 · prototype

```
HD_API void HdUnitTestDelegate::AddGrid(SdfPath const & id,int x,int y,GfMatrix4f const & transform,bool rightHanded=true,bool doubleSided=false,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773095"></a>

## HdUnitTestDelegate::AddGridWithFaceColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 128 · prototype

```
HD_API void HdUnitTestDelegate::AddGridWithFaceColor(SdfPath const & id,int x,int y,GfMatrix4f const & transform,bool rightHanded=true,bool doubleSided=false,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773096"></a>

## HdUnitTestDelegate::AddGridWithVertexColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 135 · prototype

```
HD_API void HdUnitTestDelegate::AddGridWithVertexColor(SdfPath const & id,int x,int y,GfMatrix4f const & transform,bool rightHanded=true,bool doubleSided=false,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773097"></a>

## HdUnitTestDelegate::AddGridWithFaceVaryingColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 142 · prototype

```
HD_API void HdUnitTestDelegate::AddGridWithFaceVaryingColor(SdfPath const & id,int x,int y,GfMatrix4f const & transform,bool rightHanded=true,bool doubleSided=false,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773098"></a>

## HdUnitTestDelegate::AddGridWithCustomColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 149 · prototype

```
HD_API void HdUnitTestDelegate::AddGridWithCustomColor(SdfPath const & id,int nx,int ny,GfMatrix4f const & transform,VtValue const & color,HdInterpolation colorInterpolation,bool rightHanded=true,bool doubleSided=false,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773099"></a>

## HdUnitTestDelegate::AddPolygons

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 158 · prototype

```
HD_API void HdUnitTestDelegate::AddPolygons(SdfPath const & id,GfMatrix4f const & transform,HdInterpolation colorInterp,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773100"></a>

## HdUnitTestDelegate::AddFaceVaryingPolygons

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 165 · prototype

```
HD_API void HdUnitTestDelegate::AddFaceVaryingPolygons(SdfPath const & id,GfMatrix4f const & transform,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773101"></a>

## HdUnitTestDelegate::AddSubdiv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 171 · prototype

```
HD_API void HdUnitTestDelegate::AddSubdiv(SdfPath const & id,GfMatrix4f const & transform,SdfPath const & insatancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773102"></a>

## HdUnitTestDelegate::AddBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 177 · prototype

```
HD_API void HdUnitTestDelegate::AddBasisCurves(SdfPath const & id,VtVec3fArray const & points,VtIntArray const & curveVertexCounts,VtIntArray const & curveIndices,VtVec3fArray const & normals,TfToken const & type,TfToken const & basis,VtValue const & color,HdInterpolation colorInterpolation,VtValue const & opacity,HdInterpolation opacityInterpolation,VtValue const & width,HdInterpolation widthInterpolation,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773103"></a>

## HdUnitTestDelegate::AddCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 194 · prototype

```
HD_API void HdUnitTestDelegate::AddCurves(SdfPath const & id,TfToken const & type,TfToken const & basis,GfMatrix4f const & transform,HdInterpolation colorInterp=HdInterpolationConstant,HdInterpolation widthInterp=HdInterpolationConstant,bool authoredNormals=false,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773104"></a>

## HdUnitTestDelegate::SetCurveWrapMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 202 · prototype

```
HD_API void HdUnitTestDelegate::SetCurveWrapMode(SdfPath const & id,TfToken const & wrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-773105"></a>

## HdUnitTestDelegate::AddPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 205 · prototype

```
HD_API void HdUnitTestDelegate::AddPoints(SdfPath const & id,VtVec3fArray const & points,VtValue const & color,HdInterpolation colorInterpolation,VtValue const & opacity,HdInterpolation opacityInterpolation,VtValue const & width,HdInterpolation widthInterpolation,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773106"></a>

## HdUnitTestDelegate::AddPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 217 · prototype

```
HD_API void HdUnitTestDelegate::AddPoints(SdfPath const & id,GfMatrix4f const & transform,HdInterpolation colorInterp=HdInterpolationConstant,HdInterpolation widthInterp=HdInterpolationConstant,SdfPath const & instancerId=SdfPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773107"></a>

## HdUnitTestDelegate::AddInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 225 · prototype

```
HD_API void HdUnitTestDelegate::AddInstancer(SdfPath const & id,SdfPath const & parentId=SdfPath (),GfMatrix4f const & rootTransform=GfMatrix4f (1))
```

Реализация для этой записи пока не установлена.

<a id="sym-773108"></a>

## HdUnitTestDelegate::SetInstancerProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 230 · prototype

```
HD_API void HdUnitTestDelegate::SetInstancerProperties(SdfPath const & id,VtIntArray const & prototypeIndex,VtVec3fArray const & scale,VtVec4fArray const & rotate,VtVec3fArray const & translate)
```

Реализация для этой записи пока не установлена.

<a id="sym-773109"></a>

## HdUnitTestDelegate::UpdateInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 237 · prototype

```
HD_API void HdUnitTestDelegate::UpdateInstancer(SdfPath const & rprimId,SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773110"></a>

## HdUnitTestDelegate::AddPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 241 · prototype

```
HD_API void HdUnitTestDelegate::AddPrimvar(SdfPath const & id,TfToken const & name,VtValue const & value,HdInterpolation const & interp,TfToken const & role,VtIntArray const & indices=VtIntArray (0))
```

Реализация для этой записи пока не установлена.

<a id="sym-773111"></a>

## HdUnitTestDelegate::UpdatePrimvarValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 249 · prototype

```
HD_API void HdUnitTestDelegate::UpdatePrimvarValue(SdfPath const & id,TfToken const & name,VtValue const & value,VtIntArray const & indices=VtIntArray (0))
```

Реализация для этой записи пока не установлена.

<a id="sym-773112"></a>

## HdUnitTestDelegate::RemovePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 255 · prototype

```
HD_API void HdUnitTestDelegate::RemovePrimvar(SdfPath const & id,TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-773113"></a>

## HdUnitTestDelegate::UpdateTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 259 · prototype

```
HD_API void HdUnitTestDelegate::UpdateTransform(SdfPath const & id,GfMatrix4f const & mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-773114"></a>

## HdUnitTestDelegate::AddMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 263 · prototype

```
HD_API void HdUnitTestDelegate::AddMaterialResource(SdfPath const & id,VtValue materialResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-773115"></a>

## HdUnitTestDelegate::UpdateMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 268 · prototype

```
HD_API void HdUnitTestDelegate::UpdateMaterialResource(SdfPath const & materialId,VtValue materialResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-773116"></a>

## HdUnitTestDelegate::BindMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 272 · prototype

```
HD_API void HdUnitTestDelegate::BindMaterial(SdfPath const & rprimId,SdfPath const & materialId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773117"></a>

## HdUnitTestDelegate::RebindMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 276 · prototype

```
HD_API void HdUnitTestDelegate::RebindMaterial(SdfPath const & rprimId,SdfPath const & materialId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773118"></a>

## HdUnitTestDelegate::SetUseSceneMaterials

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 279 · prototype

```
HD_API void HdUnitTestDelegate::SetUseSceneMaterials(bool useSceneMaterials)
```

Реализация для этой записи пока не установлена.

<a id="sym-773119"></a>

## HdUnitTestDelegate::AddRenderBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 283 · prototype

```
HD_API void HdUnitTestDelegate::AddRenderBuffer(SdfPath const & id,HdRenderBufferDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-773120"></a>

## HdUnitTestDelegate::UpdateRenderBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 286 · prototype

```
HD_API void HdUnitTestDelegate::UpdateRenderBuffer(SdfPath const & id,HdRenderBufferDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-773121"></a>

## HdUnitTestDelegate::AddCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 291 · prototype

```
HD_API void HdUnitTestDelegate::AddCamera(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773122"></a>

## HdUnitTestDelegate::UpdateCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 293 · prototype

```
HD_API void HdUnitTestDelegate::UpdateCamera(SdfPath const & id,TfToken const & key,VtValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-773123"></a>

## HdUnitTestDelegate::AddTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 297 · function

```
void HdUnitTestDelegate::AddTask(SdfPath const & id)
```

AST · строки 297–300

```
298 Вызывает GetRenderIndex().InsertTask<T>(this, id)
299 Записывает в _tasks[id] значение _Task()
```

<a id="sym-773124"></a>

## HdUnitTestDelegate::UpdateTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 302 · prototype

```
HD_API void HdUnitTestDelegate::UpdateTask(SdfPath const & id,TfToken const & key,VtValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-773125"></a>

## HdUnitTestDelegate::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 306 · prototype

```
HD_API void HdUnitTestDelegate::Remove(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773126"></a>

## HdUnitTestDelegate::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 310 · prototype

```
HD_API void HdUnitTestDelegate::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-773127"></a>

## HdUnitTestDelegate::HideRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 314 · prototype

```
HD_API void HdUnitTestDelegate::HideRprim(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773128"></a>

## HdUnitTestDelegate::UnhideRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 318 · prototype

```
HD_API void HdUnitTestDelegate::UnhideRprim(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773129"></a>

## HdUnitTestDelegate::SetReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 322 · prototype

```
HD_API void HdUnitTestDelegate::SetReprSelector(SdfPath const & id,HdReprSelector const & reprSelector)
```

Реализация для этой записи пока не установлена.

<a id="sym-773130"></a>

## HdUnitTestDelegate::SetRefineLevel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 326 · prototype

```
HD_API void HdUnitTestDelegate::SetRefineLevel(SdfPath const & id,int refineLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-773131"></a>

## HdUnitTestDelegate::SetVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 330 · prototype

```
HD_API void HdUnitTestDelegate::SetVisibility(SdfPath const & id,bool vis)
```

Реализация для этой записи пока не установлена.

<a id="sym-773132"></a>

## HdUnitTestDelegate::MarkRprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 334 · prototype

```
HD_API void HdUnitTestDelegate::MarkRprimDirty(SdfPath path,HdDirtyBits flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-773133"></a>

## HdUnitTestDelegate::UpdatePositions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 337 · prototype

```
HD_API void HdUnitTestDelegate::UpdatePositions(SdfPath const & id,float time)
```

Реализация для этой записи пока не установлена.

<a id="sym-773134"></a>

## HdUnitTestDelegate::UpdateRprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 339 · prototype

```
HD_API void HdUnitTestDelegate::UpdateRprims(float time)
```

Реализация для этой записи пока не установлена.

<a id="sym-773135"></a>

## HdUnitTestDelegate::UpdateInstancerPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 341 · prototype

```
HD_API void HdUnitTestDelegate::UpdateInstancerPrimvars(float time)
```

Реализация для этой записи пока не установлена.

<a id="sym-773136"></a>

## HdUnitTestDelegate::UpdateInstancerPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 343 · prototype

```
HD_API void HdUnitTestDelegate::UpdateInstancerPrototypes(float time)
```

Реализация для этой записи пока не установлена.

<a id="sym-773137"></a>

## HdUnitTestDelegate::UpdateCurvePrimvarsInterpMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 345 · prototype

```
HD_API void HdUnitTestDelegate::UpdateCurvePrimvarsInterpMode(float time)
```

Реализация для этой записи пока не установлена.

<a id="sym-773138"></a>

## HdUnitTestDelegate::PopulateBasicTestSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 351 · prototype

```
HD_API GfVec3f HdUnitTestDelegate::PopulateBasicTestSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-773139"></a>

## HdUnitTestDelegate::PopulateInvalidPrimsSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 353 · prototype

```
HD_API GfVec3f HdUnitTestDelegate::PopulateInvalidPrimsSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-773140"></a>

## HdUnitTestDelegate::GetMeshTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 359 · prototype

```
HD_API HdMeshTopology HdUnitTestDelegate::GetMeshTopology(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773141"></a>

## HdUnitTestDelegate::GetBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 361 · prototype

```
HD_API HdBasisCurvesTopology HdUnitTestDelegate::GetBasisCurvesTopology(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773142"></a>

## HdUnitTestDelegate::GetRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 364 · prototype

```
HD_API TfToken HdUnitTestDelegate::GetRenderTag(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773143"></a>

## HdUnitTestDelegate::GetTaskRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 366 · prototype

```
HD_API TfTokenVector HdUnitTestDelegate::GetTaskRenderTags(SdfPath const & taskId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773144"></a>

## HdUnitTestDelegate::GetSubdivTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 368 · prototype

```
HD_API PxOsdSubdivTags HdUnitTestDelegate::GetSubdivTags(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773145"></a>

## HdUnitTestDelegate::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 370 · prototype

```
HD_API GfRange3d HdUnitTestDelegate::GetExtent(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773146"></a>

## HdUnitTestDelegate::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 372 · prototype

```
HD_API GfMatrix4d HdUnitTestDelegate::GetTransform(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773147"></a>

## HdUnitTestDelegate::GetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 374 · prototype

```
HD_API bool HdUnitTestDelegate::GetVisible(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773148"></a>

## HdUnitTestDelegate::GetDoubleSided

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 376 · prototype

```
HD_API bool HdUnitTestDelegate::GetDoubleSided(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773149"></a>

## HdUnitTestDelegate::GetDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 378 · prototype

```
HD_API HdDisplayStyle HdUnitTestDelegate::GetDisplayStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773150"></a>

## HdUnitTestDelegate::GetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 380 · prototype

```
HD_API HdCullStyle HdUnitTestDelegate::GetCullStyle(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773151"></a>

## HdUnitTestDelegate::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 382 · prototype

```
HD_API VtValue HdUnitTestDelegate::Get(SdfPath const & id,TfToken const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-773152"></a>

## HdUnitTestDelegate::GetIndexedPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 384 · prototype

```
HD_API VtValue HdUnitTestDelegate::GetIndexedPrimvar(SdfPath const & id,TfToken const & key,VtIntArray * outIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-773153"></a>

## HdUnitTestDelegate::GetReprSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 387 · prototype

```
HD_API HdReprSelector HdUnitTestDelegate::GetReprSelector(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773154"></a>

## HdUnitTestDelegate::GetPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 390 · prototype

```
HD_API HdPrimvarDescriptorVector HdUnitTestDelegate::GetPrimvarDescriptors(SdfPath const & id,HdInterpolation interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-773155"></a>

## HdUnitTestDelegate::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 394 · prototype

```
HD_API VtIntArray HdUnitTestDelegate::GetInstanceIndices(SdfPath const & instancerId,SdfPath const & prototypeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773156"></a>

## HdUnitTestDelegate::GetInstancerPrototypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 398 · prototype

```
HD_API SdfPathVector HdUnitTestDelegate::GetInstancerPrototypes(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773157"></a>

## HdUnitTestDelegate::GetInstancerTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 402 · prototype

```
HD_API GfMatrix4d HdUnitTestDelegate::GetInstancerTransform(SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773158"></a>

## HdUnitTestDelegate::GetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 406 · prototype

```
HD_API SdfPath HdUnitTestDelegate::GetMaterialId(SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773159"></a>

## HdUnitTestDelegate::GetInstancerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 409 · prototype

```
HD_API SdfPath HdUnitTestDelegate::GetInstancerId(SdfPath const & primId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773160"></a>

## HdUnitTestDelegate::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 412 · prototype

```
HD_API VtValue HdUnitTestDelegate::GetMaterialResource(SdfPath const & materialId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773161"></a>

## HdUnitTestDelegate::GetCameraParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 415 · prototype

```
HD_API VtValue HdUnitTestDelegate::GetCameraParamValue(SdfPath const & cameraId,TfToken const & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773162"></a>

## HdUnitTestDelegate::GetRenderBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 419 · prototype

```
HD_API HdRenderBufferDescriptor HdUnitTestDelegate::GetRenderBufferDescriptor(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773163"></a>

## HdUnitTestDelegate::_GetPrimvarValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 426 · prototype

```
VtValue HdUnitTestDelegate::_GetPrimvarValue(SdfPath const & id,TfToken const & name)
```

Комментарий исходника

```
---------------------------------------------------------------------- //
private utility methods
---------------------------------------------------------------------- //
```

<a id="sym-773164"></a>

## HdUnitTestDelegate::_Mesh::_Mesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 432 · function

```
HdUnitTestDelegate::_Mesh::_Mesh()
```

AST · строки 432–432

```
432 Пустое тело функции.
```

<a id="sym-773165"></a>

## HdUnitTestDelegate::_Mesh::_Mesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 433 · function

```
HdUnitTestDelegate::_Mesh::_Mesh(TfToken const & scheme,TfToken const & orientation,GfMatrix4f const & transform,VtVec3fArray const & points,VtIntArray const & numVerts,VtIntArray const & verts,VtIntArray const & holes,PxOsdSubdivTags const & subdivTags,bool guide,bool doubleSided)
```

AST · строки 433–447

```
442 Инициализирует — : scheme(scheme), orientation(orientation), transform(transform), points(points), numVerts(numVerts), verts(verts), holes(holes), subdivTags(subdivTags), guide(guide), doubleSided(doubleSided), cullStyle(HdCullStyleDontCare)
447 Пустое тело функции.
```

<a id="sym-773166"></a>

## HdUnitTestDelegate::_Curves::_Curves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 463 · function

```
HdUnitTestDelegate::_Curves::_Curves()
```

AST · строки 463–463

```
463 Пустое тело функции.
```

<a id="sym-773167"></a>

## HdUnitTestDelegate::_Curves::_Curves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 464 · function

```
HdUnitTestDelegate::_Curves::_Curves(VtVec3fArray const & points,VtIntArray const & curveVertexCounts,VtIntArray const & curveIndices,TfToken const & type,TfToken const & basis,TfToken const & wrap=HdTokens->nonperiodic)
```

AST · строки 464–471

```
469 Инициализирует — : points(points), curveVertexCounts(curveVertexCounts), curveIndices(curveIndices), type(type), basis(basis), wrap(wrap)
471 Пустое тело функции.
```

<a id="sym-773168"></a>

## HdUnitTestDelegate::_Points::_Points

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 481 · function

```
HdUnitTestDelegate::_Points::_Points()
```

AST · строки 481–481

```
481 Пустое тело функции.
```

<a id="sym-773169"></a>

## HdUnitTestDelegate::_Points::_Points

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 482 · function

```
HdUnitTestDelegate::_Points::_Points(VtVec3fArray const & points)
```

AST · строки 482–482

```
482 Инициализирует — : points(points)
482 Пустое тело функции.
```

<a id="sym-773170"></a>

## HdUnitTestDelegate::_Instancer::_Instancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 487 · function

```
HdUnitTestDelegate::_Instancer::_Instancer()
```

AST · строки 487–487

```
487 Пустое тело функции.
```

<a id="sym-773171"></a>

## HdUnitTestDelegate::_Instancer::_Instancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 488 · function

```
HdUnitTestDelegate::_Instancer::_Instancer(VtVec3fArray const & scale,VtVec4fArray const & rotate,VtVec3fArray const & translate,GfMatrix4f const & rootTransform)
```

AST · строки 488–494

```
491 Инициализирует — : scale(scale), rotate(rotate), translate(translate), rootTransform(rootTransform)
493 Пустое тело функции.
```

<a id="sym-773172"></a>

## HdUnitTestDelegate::_Primvar::_Primvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 504 · function

```
HdUnitTestDelegate::_Primvar::_Primvar()
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-773173"></a>

## HdUnitTestDelegate::_Primvar::_Primvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 505 · function

```
HdUnitTestDelegate::_Primvar::_Primvar(TfToken const & _name,VtValue const & _value,HdInterpolation const & _interp,TfToken const & _role,VtIntArray const & _indices=VtIntArray (0))
```

AST · строки 505–514

```
509 Инициализирует — : name(_name), value(_value), interp(_interp), role(_role), indices(_indices)
514 Пустое тело функции.
```

<a id="sym-773174"></a>

## HdUnitTestDelegate::_FindPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 525 · prototype

```
bool HdUnitTestDelegate::_FindPrimvar(SdfPath const & id,TfToken const & name,_Primvars::iterator * pvIt)
```

Комментарий исходника

```
Given an rprim id and primvar name, looks up the primvars map (see below)
and returns true with the iterator to the entry if it was found.
```

<a id="sym-773175"></a>

## HdUnitTestDelegate::_RenderBuffer::_RenderBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 540 · function

```
HdUnitTestDelegate::_RenderBuffer::_RenderBuffer()
```

AST · строки 540–540

```
540 Пустое тело функции.
```

<a id="sym-773176"></a>

## HdUnitTestDelegate::_RenderBuffer::_RenderBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestDelegate.h, строка 541 · function

```
HdUnitTestDelegate::_RenderBuffer::_RenderBuffer(GfVec3i const & d,HdFormat f,bool ms)
```

AST · строки 541–542

```
542 Инициализирует — : dims(d), format(f), multiSampled(ms)
542 Пустое тело функции.
```

<a id="sym-773177"></a>

## Hd_TestDriver::Hd_TestDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 38 · prototype

```
HD_API Hd_TestDriver::Hd_TestDriver()
```

Реализация для этой записи пока не установлена.

<a id="sym-773178"></a>

## Hd_TestDriver::Hd_TestDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 40 · prototype

```
HD_API Hd_TestDriver::Hd_TestDriver(HdReprSelector const & reprToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-773179"></a>

## Hd_TestDriver::~Hd_TestDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 42 · prototype

```
HD_API Hd_TestDriver::~Hd_TestDriver()
```

Реализация для этой записи пока не установлена.

<a id="sym-773180"></a>

## Hd_TestDriver::Draw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 46 · prototype

```
HD_API void Hd_TestDriver::Draw(bool withGuides=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-773181"></a>

## Hd_TestDriver::Draw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 50 · prototype

```
HD_API void Hd_TestDriver::Draw(HdRenderPassSharedPtr const & renderPass,bool withGuides)
```

Реализация для этой записи пока не установлена.

<a id="sym-773182"></a>

## Hd_TestDriver::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 54 · prototype

```
HD_API void Hd_TestDriver::SetCamera(GfMatrix4d const & viewMatrix,GfMatrix4d const & projectionMatrix,CameraUtilFraming const & framing)
```

Реализация для этой записи пока не установлена.

<a id="sym-773183"></a>

## Hd_TestDriver::SetCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 60 · prototype

```
HD_API void Hd_TestDriver::SetCullStyle(HdCullStyle cullStyle)
```

Реализация для этой записи пока не установлена.

<a id="sym-773184"></a>

## Hd_TestDriver::GetRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 64 · prototype

```
HD_API HdRenderPassSharedPtr const & Hd_TestDriver::GetRenderPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-773185"></a>

## Hd_TestDriver::GetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 67 · function

```
HdRenderPassStateSharedPtr const & Hd_TestDriver::GetRenderPassState() const
```

Границы Ctags · строки 67–69

```
68 Возвращает _renderPassState
```

<a id="sym-773186"></a>

## Hd_TestDriver::GetDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 72 · function

```
HdUnitTestDelegate & Hd_TestDriver::GetDelegate()
```

Границы Ctags · строки 72–72

```
72 Возвращает *_sceneDelegate
```

<a id="sym-773187"></a>

## Hd_TestDriver::SetRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 76 · prototype

```
HD_API void Hd_TestDriver::SetRepr(HdReprSelector const & reprSelector)
```

Реализация для этой записи пока не установлена.

<a id="sym-773188"></a>

## Hd_TestDriver::_Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestHelper.h, строка 80 · prototype

```
void Hd_TestDriver::_Init(HdReprSelector const & reprSelector)
```

Реализация для этой записи пока не установлена.

<a id="sym-773189"></a>

## Hd_UnitTestNullRenderDelegate::Hd_UnitTestNullRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 19 · prototype

```
Hd_UnitTestNullRenderDelegate::Hd_UnitTestNullRenderDelegate()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-773190"></a>

## Hd_UnitTestNullRenderDelegate::~Hd_UnitTestNullRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 20 · prototype

```
Hd_UnitTestNullRenderDelegate::~Hd_UnitTestNullRenderDelegate()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-773191"></a>

## Hd_UnitTestNullRenderDelegate::GetSupportedRprimTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 23 · prototype

```
HD_API const TfTokenVector & Hd_UnitTestNullRenderDelegate::GetSupportedRprimTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773192"></a>

## Hd_UnitTestNullRenderDelegate::GetSupportedSprimTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 25 · prototype

```
HD_API const TfTokenVector & Hd_UnitTestNullRenderDelegate::GetSupportedSprimTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773193"></a>

## Hd_UnitTestNullRenderDelegate::GetSupportedBprimTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 27 · prototype

```
HD_API const TfTokenVector & Hd_UnitTestNullRenderDelegate::GetSupportedBprimTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773194"></a>

## Hd_UnitTestNullRenderDelegate::GetRenderParam

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 29 · prototype

```
HD_API HdRenderParam * Hd_UnitTestNullRenderDelegate::GetRenderParam() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773195"></a>

## Hd_UnitTestNullRenderDelegate::GetResourceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 31 · prototype

```
HD_API HdResourceRegistrySharedPtr Hd_UnitTestNullRenderDelegate::GetResourceRegistry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773196"></a>

## Hd_UnitTestNullRenderDelegate::CreateRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 40 · prototype

```
HD_API HdRenderPassSharedPtr Hd_UnitTestNullRenderDelegate::CreateRenderPass(HdRenderIndex * index,HdRprimCollection const & collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-773197"></a>

## Hd_UnitTestNullRenderDelegate::CreateInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 50 · prototype

```
HD_API HdInstancer * Hd_UnitTestNullRenderDelegate::CreateInstancer(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773198"></a>

## Hd_UnitTestNullRenderDelegate::DestroyInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 54 · prototype

```
HD_API void Hd_UnitTestNullRenderDelegate::DestroyInstancer(HdInstancer * instancer)
```

Реализация для этой записи пока не установлена.

<a id="sym-773199"></a>

## Hd_UnitTestNullRenderDelegate::CreateRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 63 · prototype

```
HD_API HdRprim * Hd_UnitTestNullRenderDelegate::CreateRprim(TfToken const & typeId,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773200"></a>

## Hd_UnitTestNullRenderDelegate::DestroyRprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 67 · prototype

```
HD_API void Hd_UnitTestNullRenderDelegate::DestroyRprim(HdRprim * rPrim)
```

Реализация для этой записи пока не установлена.

<a id="sym-773201"></a>

## Hd_UnitTestNullRenderDelegate::CreateSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 70 · prototype

```
HD_API HdSprim * Hd_UnitTestNullRenderDelegate::CreateSprim(TfToken const & typeId,SdfPath const & sprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773202"></a>

## Hd_UnitTestNullRenderDelegate::CreateFallbackSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 74 · prototype

```
HD_API HdSprim * Hd_UnitTestNullRenderDelegate::CreateFallbackSprim(TfToken const & typeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773203"></a>

## Hd_UnitTestNullRenderDelegate::DestroySprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 76 · prototype

```
HD_API void Hd_UnitTestNullRenderDelegate::DestroySprim(HdSprim * sprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-773204"></a>

## Hd_UnitTestNullRenderDelegate::CreateBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 79 · prototype

```
HD_API HdBprim * Hd_UnitTestNullRenderDelegate::CreateBprim(TfToken const & typeId,SdfPath const & bprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773205"></a>

## Hd_UnitTestNullRenderDelegate::CreateFallbackBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 83 · prototype

```
HD_API HdBprim * Hd_UnitTestNullRenderDelegate::CreateFallbackBprim(TfToken const & typeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773206"></a>

## Hd_UnitTestNullRenderDelegate::DestroyBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 86 · prototype

```
HD_API void Hd_UnitTestNullRenderDelegate::DestroyBprim(HdBprim * bprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-773207"></a>

## Hd_UnitTestNullRenderDelegate::CommitResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 95 · prototype

```
HD_API void Hd_UnitTestNullRenderDelegate::CommitResources(HdChangeTracker * tracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-773208"></a>

## Hd_UnitTestNullRenderDelegate::GetCommandDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 105 · prototype

```
HD_API HdCommandDescriptors Hd_UnitTestNullRenderDelegate::GetCommandDescriptors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773209"></a>

## Hd_UnitTestNullRenderDelegate::InvokeCommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 108 · prototype

```
HD_API bool Hd_UnitTestNullRenderDelegate::InvokeCommand(const TfToken & command,const HdCommandArgs & args=HdCommandArgs ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773210"></a>

## Hd_UnitTestNullRenderDelegate::Hd_UnitTestNullRenderDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 117 · prototype

```
Hd_UnitTestNullRenderDelegate::Hd_UnitTestNullRenderDelegate(const Hd_UnitTestNullRenderDelegate &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773211"></a>

## Hd_UnitTestNullRenderDelegate::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderDelegate.h, строка 119 · prototype

```
Hd_UnitTestNullRenderDelegate & Hd_UnitTestNullRenderDelegate::operator =(const Hd_UnitTestNullRenderDelegate &)
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773212"></a>

## Hd_UnitTestNullRenderPass::Hd_UnitTestNullRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderPass.h, строка 25 · function

```
Hd_UnitTestNullRenderPass::Hd_UnitTestNullRenderPass(HdRenderIndex * index,HdRprimCollection const & collection)
```

AST · строки 25–28

```
27 Инициализирует — : HdRenderPass(index, collection)
28 Пустое тело функции.
```

<a id="sym-773213"></a>

## Hd_UnitTestNullRenderPass::~Hd_UnitTestNullRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderPass.h, строка 29 · function

```
Hd_UnitTestNullRenderPass::~Hd_UnitTestNullRenderPass()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-773214"></a>

## Hd_UnitTestNullRenderPass::_Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/unitTestNullRenderPass.h, строка 31 · function

```
void Hd_UnitTestNullRenderPass::_Execute(HdRenderPassStateSharedPtr const & renderPassState,TfTokenVector const & renderTags)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-773215"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 27 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(HdSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-773216"></a>

## HdUtils::RenderInstanceTracker::RegisterInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 67 · function

```
void HdUtils::RenderInstanceTracker::RegisterInstance(std::string const & renderInstanceId,TSharedPtr const & sp)
```

AST · строки 67–89

```
71 Если (!sp)
72   Завершает вызов без значения
75 Объявляет — auto res = idInstanceMap.insert({renderInstanceId, sp});
76 Если (!res.second)
77   Объявляет — TWeakPtr &wp = res.first->second;
78   Если (auto handle = wp.lock())
82     Вызывает TF_WARN( "An instance with renderInstanceId %s was already " "registered previously.", renderInstanceId.c_str())
85     Завершает вызов без значения
87   Записывает в res.first->second значение sp
```

<a id="sym-773217"></a>

## HdUtils::RenderInstanceTracker::UnregisterInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 91 · function

```
void HdUtils::RenderInstanceTracker::UnregisterInstance(std::string const & renderInstanceId)
```

Передаёт управление idInstanceMap.erase с аргументами renderInstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 91–95

```
94 Вызывает idInstanceMap.erase(renderInstanceId)
```

<a id="sym-773218"></a>

## HdUtils::RenderInstanceTracker::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 97 · function

```
TSharedPtr HdUtils::RenderInstanceTracker::GetInstance(std::string const & id)
```

AST · строки 97–107

```
100 Объявляет — const auto it = idInstanceMap.find(id);
101 Если (it != idInstanceMap.end())
102   Если (TSharedPtr sp = it->second.lock())
103     Возвращает sp
106 Возвращает nullptr
```

<a id="sym-773219"></a>

## HdUtils::HasActiveRenderSettingsPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 121 · prototype

```
HD_API bool HdUtils::HasActiveRenderSettingsPrim(const HdSceneIndexBaseRefPtr & si,SdfPath * primPath=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-773220"></a>

## HdUtils::HasActiveRenderPassPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 131 · prototype

```
HD_API bool HdUtils::HasActiveRenderPassPrim(const HdSceneIndexBaseRefPtr & si,SdfPath * primPath=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-773221"></a>

## HdUtils::GetCurrentFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 141 · prototype

```
HD_API bool HdUtils::GetCurrentFrame(const HdSceneIndexBaseRefPtr & si,double * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-773222"></a>

## HdUtils::ToConformWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 148 · prototype

```
HD_API CameraUtilConformWindowPolicy HdUtils::ToConformWindowPolicy(const TfToken & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-773223"></a>

## HdUtils::PrintSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 155 · prototype

```
HD_API void HdUtils::PrintSceneIndex(std::ostream & out,const HdSceneIndexBaseRefPtr & si,const SdfPath & rootPath=SdfPath::AbsoluteRootPath ())
```

Реализация для этой записи пока не установлена.

<a id="sym-773224"></a>

## HdUtils::ConvertHdMaterialNetworkToHdMaterialNetworkSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 165 · prototype

```
HD_API HdContainerDataSourceHandle HdUtils::ConvertHdMaterialNetworkToHdMaterialNetworkSchema(const HdMaterialNetworkMap & hdNetworkMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-773225"></a>

## HdUtils::ConvertHdMaterialNetworkToHdMaterialSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 173 · prototype

```
HD_API HdContainerDataSourceHandle HdUtils::ConvertHdMaterialNetworkToHdMaterialSchema(const HdMaterialNetworkMap & hdNetworkMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-773226"></a>

## HdUtils::ConvertVtDictionaryToContainerDS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/utils.h, строка 178 · prototype

```
HD_API HdContainerDataSourceHandle HdUtils::ConvertVtDictionaryToContainerDS(const VtDictionary & dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-773227"></a>

## HdVectorSchema::HdVectorSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 24 · function

```
HdVectorSchema::HdVectorSchema(HdVectorDataSourceHandle const & vector)
```

AST · строки 24–25

```
25 Инициализирует — : _vector(vector)
25 Пустое тело функции.
```

<a id="sym-773228"></a>

## HdVectorSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 29 · prototype

```
HD_API HdVectorDataSourceHandle HdVectorSchema::BuildRetained(size_t count,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-773229"></a>

## HdVectorSchema::GetVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 35 · prototype

```
HD_API HdVectorDataSourceHandle HdVectorSchema::GetVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-773230"></a>

## HdVectorSchema::IsDefined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 37 · prototype

```
HD_API bool HdVectorSchema::IsDefined() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773231"></a>

## HdVectorSchema::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 41 · function

```
HdVectorSchema::operator bool() const
```

Возвращает результат IsDefined без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает IsDefined()
```

<a id="sym-773232"></a>

## HdVectorSchema::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 45 · prototype

```
HD_API size_t HdVectorSchema::GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773233"></a>

## HdVectorSchema::_GetTyped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 51 · function

```
T::Handle HdVectorSchema::_GetTyped(const size_t element) const
```

AST · строки 51–56

```
52 Возвращает _vector ? T::Cast(_vector->GetElement(element)) : nullptr
```

<a id="sym-773234"></a>

## HdVectorOfTypedSampledDataSourcesSchema::HdVectorOfTypedSampledDataSourcesSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 68 · function

```
HdVectorOfTypedSampledDataSourcesSchema::HdVectorOfTypedSampledDataSourcesSchema(HdVectorDataSourceHandle const & vector)
```

AST · строки 68–69

```
69 Инициализирует — : HdVectorSchema(vector)
69 Пустое тело функции.
```

<a id="sym-773235"></a>

## HdVectorOfTypedSampledDataSourcesSchema::GetElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 71 · function

```
T::Handle HdVectorOfTypedSampledDataSourcesSchema::GetElement(const size_t element) const
```

AST · строки 71–73

```
72 Возвращает _GetTyped<T>(element)
```

<a id="sym-773236"></a>

## HdVectorOfSchemasSchema::HdVectorOfSchemasSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 87 · function

```
HdVectorOfSchemasSchema::HdVectorOfSchemasSchema(HdVectorDataSourceHandle const & vector)
```

AST · строки 87–88

```
88 Инициализирует — : HdVectorSchema(vector)
88 Пустое тело функции.
```

<a id="sym-773237"></a>

## HdVectorOfSchemasSchema::GetElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vectorSchema.h, строка 90 · function

```
Schema HdVectorOfSchemasSchema::GetElement(const size_t element) const
```

AST · строки 90–93

```
91 Операция — using DataSource = typename Schema::UnderlyingDataSource;
92 Возвращает Schema(_GetTyped<DataSource>(element))
```

<a id="sym-773238"></a>

## Hd_VertexAdjacency::Hd_VertexAdjacency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vertexAdjacency.h, строка 62 · prototype

```
HD_API Hd_VertexAdjacency::Hd_VertexAdjacency()
```

Реализация для этой записи пока не установлена.

<a id="sym-773239"></a>

## Hd_VertexAdjacency::~Hd_VertexAdjacency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vertexAdjacency.h, строка 65 · prototype

```
HD_API Hd_VertexAdjacency::~Hd_VertexAdjacency()
```

Реализация для этой записи пока не установлена.

<a id="sym-773240"></a>

## Hd_VertexAdjacency::BuildAdjacencyTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vertexAdjacency.h, строка 71 · prototype

```
HD_API void Hd_VertexAdjacency::BuildAdjacencyTable(HdMeshTopology const * topology)
```

Реализация для этой записи пока не установлена.

<a id="sym-773241"></a>

## Hd_VertexAdjacency::GetNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vertexAdjacency.h, строка 74 · function

```
int Hd_VertexAdjacency::GetNumPoints() const
```

AST · строки 74–76

```
75 Возвращает _numPoints
```

<a id="sym-773242"></a>

## Hd_VertexAdjacency::GetAdjacencyTable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vertexAdjacency.h, строка 79 · function

```
VtIntArray const & Hd_VertexAdjacency::GetAdjacencyTable() const
```

Границы Ctags · строки 79–81

```
80 Возвращает _adjacencyTable
```

<a id="sym-773243"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdVisibilitySchemaTokens,HD_API,HD_VISIBILITY_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773244"></a>

## HdVisibilitySchema::HdVisibilitySchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 52 · function

```
HdVisibilitySchema::HdVisibilitySchema(HdContainerDataSourceHandle container)
```

AST · строки 52–53

```
53 Инициализирует — : HdSchema(container)
53 Пустое тело функции.
```

<a id="sym-773245"></a>

## HdVisibilitySchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 61 · prototype

```
HD_API HdVisibilitySchema HdVisibilitySchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-773246"></a>

## HdVisibilitySchema::GetVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 73 · prototype

```
HD_API HdBoolDataSourceHandle HdVisibilitySchema::GetVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773247"></a>

## HdVisibilitySchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 83 · prototype

```
HD_API const TfToken & HdVisibilitySchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-773248"></a>

## HdVisibilitySchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 88 · prototype

```
HD_API const HdDataSourceLocator & HdVisibilitySchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-773249"></a>

## HdVisibilitySchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 104 · prototype

```
HD_API HdContainerDataSourceHandle HdVisibilitySchema::BuildRetained(const HdBoolDataSourceHandle & visibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-773250"></a>

## HdVisibilitySchema::Builder::SetVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 118 · prototype

```
HD_API Builder & HdVisibilitySchema::Builder::SetVisibility(const HdBoolDataSourceHandle & visibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-773251"></a>

## HdVisibilitySchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/visibilitySchema.h, строка 123 · prototype

```
HD_API HdContainerDataSourceHandle HdVisibilitySchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-773252"></a>

## HdVolume::HdVolume

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volume.h, строка 29 · prototype

```
HD_API HdVolume::HdVolume(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773253"></a>

## HdVolume::~HdVolume

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volume.h, строка 32 · prototype

```
HD_API HdVolume::~HdVolume()
```

Реализация для этой записи пока не установлена.

<a id="sym-773254"></a>

## HdVolume::GetBuiltinPrimvarNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volume.h, строка 35 · prototype

```
HD_API TfTokenVector const & HdVolume::GetBuiltinPrimvarNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773255"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdVolumeFieldBindingSchemaTokens,HD_API,HD_VOLUME_FIELD_BINDING_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773256"></a>

## HdVolumeFieldBindingSchema::HdVolumeFieldBindingSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 52 · function

```
HdVolumeFieldBindingSchema::HdVolumeFieldBindingSchema(HdContainerDataSourceHandle container)
```

AST · строки 52–53

```
53 Инициализирует — : HdSchema(container)
53 Пустое тело функции.
```

<a id="sym-773257"></a>

## HdVolumeFieldBindingSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 61 · prototype

```
HD_API HdVolumeFieldBindingSchema HdVolumeFieldBindingSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-773258"></a>

## HdVolumeFieldBindingSchema::GetVolumeFieldBindingNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 73 · prototype

```
HD_API TfTokenVector HdVolumeFieldBindingSchema::GetVolumeFieldBindingNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773259"></a>

## HdVolumeFieldBindingSchema::GetVolumeFieldBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 76 · prototype

```
HD_API HdPathDataSourceHandle HdVolumeFieldBindingSchema::GetVolumeFieldBinding(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773260"></a>

## HdVolumeFieldBindingSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 86 · prototype

```
HD_API const TfToken & HdVolumeFieldBindingSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-773261"></a>

## HdVolumeFieldBindingSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 91 · prototype

```
HD_API const HdDataSourceLocator & HdVolumeFieldBindingSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-773262"></a>

## HdVolumeFieldBindingSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldBindingSchema.h, строка 99 · prototype

```
HD_API HdContainerDataSourceHandle HdVolumeFieldBindingSchema::BuildRetained(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-773263"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 43 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdVolumeFieldSchemaTokens,HD_API,HD_VOLUME_FIELD_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773264"></a>

## HdVolumeFieldSchema::HdVolumeFieldSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 57 · function

```
HdVolumeFieldSchema::HdVolumeFieldSchema(HdContainerDataSourceHandle container)
```

AST · строки 57–58

```
58 Инициализирует — : HdSchema(container)
58 Пустое тело функции.
```

<a id="sym-773265"></a>

## HdVolumeFieldSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 66 · prototype

```
HD_API HdVolumeFieldSchema HdVolumeFieldSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-773266"></a>

## HdVolumeFieldSchema::GetFilePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 78 · prototype

```
HD_API HdAssetPathDataSourceHandle HdVolumeFieldSchema::GetFilePath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773267"></a>

## HdVolumeFieldSchema::GetFieldName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 81 · prototype

```
HD_API HdTokenDataSourceHandle HdVolumeFieldSchema::GetFieldName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773268"></a>

## HdVolumeFieldSchema::GetFieldIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 84 · prototype

```
HD_API HdIntDataSourceHandle HdVolumeFieldSchema::GetFieldIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773269"></a>

## HdVolumeFieldSchema::GetFieldDataType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 87 · prototype

```
HD_API HdTokenDataSourceHandle HdVolumeFieldSchema::GetFieldDataType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773270"></a>

## HdVolumeFieldSchema::GetVectorDataRoleHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 90 · prototype

```
HD_API HdTokenDataSourceHandle HdVolumeFieldSchema::GetVectorDataRoleHint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773271"></a>

## HdVolumeFieldSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 100 · prototype

```
HD_API const TfToken & HdVolumeFieldSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-773272"></a>

## HdVolumeFieldSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 105 · prototype

```
HD_API const HdDataSourceLocator & HdVolumeFieldSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-773273"></a>

## HdVolumeFieldSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 121 · prototype

```
HD_API HdContainerDataSourceHandle HdVolumeFieldSchema::BuildRetained(const HdAssetPathDataSourceHandle & filePath,const HdTokenDataSourceHandle & fieldName,const HdIntDataSourceHandle & fieldIndex,const HdTokenDataSourceHandle & fieldDataType,const HdTokenDataSourceHandle & vectorDataRoleHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-773274"></a>

## HdVolumeFieldSchema::Builder::SetFilePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 139 · prototype

```
HD_API Builder & HdVolumeFieldSchema::Builder::SetFilePath(const HdAssetPathDataSourceHandle & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-773275"></a>

## HdVolumeFieldSchema::Builder::SetFieldName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 142 · prototype

```
HD_API Builder & HdVolumeFieldSchema::Builder::SetFieldName(const HdTokenDataSourceHandle & fieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773276"></a>

## HdVolumeFieldSchema::Builder::SetFieldIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 145 · prototype

```
HD_API Builder & HdVolumeFieldSchema::Builder::SetFieldIndex(const HdIntDataSourceHandle & fieldIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-773277"></a>

## HdVolumeFieldSchema::Builder::SetFieldDataType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 148 · prototype

```
HD_API Builder & HdVolumeFieldSchema::Builder::SetFieldDataType(const HdTokenDataSourceHandle & fieldDataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773278"></a>

## HdVolumeFieldSchema::Builder::SetVectorDataRoleHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 151 · prototype

```
HD_API Builder & HdVolumeFieldSchema::Builder::SetVectorDataRoleHint(const HdTokenDataSourceHandle & vectorDataRoleHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-773279"></a>

## HdVolumeFieldSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/volumeFieldSchema.h, строка 156 · prototype

```
HD_API HdContainerDataSourceHandle HdVolumeFieldSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-773280"></a>

## HdVtBufferSource::HdVtBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 41 · prototype

```
HD_API HdVtBufferSource::HdVtBufferSource(TfToken const & name,VtValue const & value,int arraySize=1,bool allowDoubles=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-773281"></a>

## HdVtBufferSource::HdVtBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 53 · prototype

```
HD_API HdVtBufferSource::HdVtBufferSource(TfToken const & name,GfMatrix4d const & matrix,bool allowDoubles=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-773282"></a>

## HdVtBufferSource::HdVtBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 66 · prototype

```
HD_API HdVtBufferSource::HdVtBufferSource(TfToken const & name,VtArray<GfMatrix4d> const & matrices,int arraySize=1,bool allowDoubles=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-773283"></a>

## HdVtBufferSource::GetDefaultMatrixType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 73 · prototype

```
HD_API HdType HdVtBufferSource::GetDefaultMatrixType()
```

Реализация для этой записи пока не установлена.

<a id="sym-773284"></a>

## HdVtBufferSource::~HdVtBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 77 · prototype

```
HD_API HdVtBufferSource::~HdVtBufferSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-773285"></a>

## HdVtBufferSource::Truncate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 84 · prototype

```
HD_API void HdVtBufferSource::Truncate(size_t numElements)
```

Реализация для этой записи пока не установлена.

<a id="sym-773286"></a>

## HdVtBufferSource::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 87 · function

```
TfToken const & HdVtBufferSource::GetName() const
```

Границы Ctags · строки 87–89

```
88 Возвращает _name
```

<a id="sym-773287"></a>

## HdVtBufferSource::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 92 · function

```
void const * HdVtBufferSource::GetData() const
```

Возвращает результат HdGetValueData с аргументами _value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает HdGetValueData(_value)
```

<a id="sym-773288"></a>

## HdVtBufferSource::GetTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 97 · function

```
HdTupleType HdVtBufferSource::GetTupleType() const
```

AST · строки 97–99

```
98 Возвращает _tupleType
```

<a id="sym-773289"></a>

## HdVtBufferSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 104 · prototype

```
HD_API size_t HdVtBufferSource::GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773290"></a>

## HdVtBufferSource::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 107 · function

```
void HdVtBufferSource::GetBufferSpecs(HdBufferSpecVector * specs) const
```

AST · строки 107–109

```
108 Вызывает specs->push_back(HdBufferSpec(_name, _tupleType))
```

<a id="sym-773291"></a>

## HdVtBufferSource::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 112 · function

```
bool HdVtBufferSource::Resolve()
```

AST · строки 112–118

```
113 Если (!_TryLock())
113   Возвращает false
116 Вызывает _SetResolved()
117 Возвращает true
```

<a id="sym-773292"></a>

## HdVtBufferSource::_CheckValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 122 · prototype

```
HD_API bool HdVtBufferSource::_CheckValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773293"></a>

## HdVtBufferSource::_SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 126 · prototype

```
void HdVtBufferSource::_SetValue(const VtValue & v,int arraySize,bool allowDoubles)
```

Комментарий исходника

```
Constructor helper.
```

<a id="sym-773294"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/vtBufferSource.h, строка 144 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,const HdVtBufferSource & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-773295"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdXformSchemaTokens,HD_API,HD_XFORM_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773296"></a>

## HdXformSchema::HdXformSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 54 · function

```
HdXformSchema::HdXformSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-773297"></a>

## HdXformSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 63 · prototype

```
HD_API HdXformSchema HdXformSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-773298"></a>

## HdXformSchema::GetMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 75 · prototype

```
HD_API HdMatrixDataSourceHandle HdXformSchema::GetMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773299"></a>

## HdXformSchema::GetResetXformStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 80 · prototype

```
HD_API HdBoolDataSourceHandle HdXformSchema::GetResetXformStack() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773300"></a>

## HdXformSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 90 · prototype

```
HD_API const TfToken & HdXformSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-773301"></a>

## HdXformSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 95 · prototype

```
HD_API const HdDataSourceLocator & HdXformSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-773302"></a>

## HdXformSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 111 · prototype

```
HD_API HdContainerDataSourceHandle HdXformSchema::BuildRetained(const HdMatrixDataSourceHandle & matrix,const HdBoolDataSourceHandle & resetXformStack)
```

Реализация для этой записи пока не установлена.

<a id="sym-773303"></a>

## HdXformSchema::Builder::SetMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 126 · prototype

```
HD_API Builder & HdXformSchema::Builder::SetMatrix(const HdMatrixDataSourceHandle & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-773304"></a>

## HdXformSchema::Builder::SetResetXformStack

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 129 · prototype

```
HD_API Builder & HdXformSchema::Builder::SetResetXformStack(const HdBoolDataSourceHandle & resetXformStack)
```

Реализация для этой записи пока не установлена.

<a id="sym-773305"></a>

## HdXformSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/xformSchema.h, строка 134 · prototype

```
HD_API HdContainerDataSourceHandle HdXformSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-773306"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdGpGenerativeProceduralTokens,HDGP_API,HDGPGENERATIVEPROCEDURAL_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773307"></a>

## HdGpGenerativeProcedural::HdGpGenerativeProcedural

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 40 · prototype

```
HDGP_API HdGpGenerativeProcedural::HdGpGenerativeProcedural(const SdfPath & proceduralPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-773308"></a>

## HdGpGenerativeProcedural::~HdGpGenerativeProcedural

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 43 · prototype

```
HDGP_API HdGpGenerativeProcedural::~HdGpGenerativeProcedural()
```

Реализация для этой записи пока не установлена.

<a id="sym-773309"></a>

## HdGpGenerativeProcedural::UpdateDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 59 · prototype

```
HDGP_API DependencyMap HdGpGenerativeProcedural::UpdateDependencies(const HdSceneIndexBaseRefPtr & inputScene)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773310"></a>

## HdGpGenerativeProcedural::Update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 100 · prototype

```
HDGP_API ChildPrimTypeMap HdGpGenerativeProcedural::Update(const HdSceneIndexBaseRefPtr & inputScene,const ChildPrimTypeMap & previousResult,const DependencyMap & dirtiedDependencies,HdSceneIndexObserver::DirtiedPrimEntries * outputDirtiedPrims)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773311"></a>

## HdGpGenerativeProcedural::GetChildPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 111 · prototype

```
HDGP_API HdSceneIndexPrim HdGpGenerativeProcedural::GetChildPrim(const HdSceneIndexBaseRefPtr & inputScene,const SdfPath & childPrimPath)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773312"></a>

## HdGpGenerativeProcedural::GetChildNamesDependencyKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 118 · prototype

```
HDGP_API const HdDataSourceLocator & HdGpGenerativeProcedural::GetChildNamesDependencyKey()
```

Реализация для этой записи пока не установлена.

<a id="sym-773313"></a>

## HdGpGenerativeProcedural::AsyncBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 138 · prototype

```
HDGP_API bool HdGpGenerativeProcedural::AsyncBegin(bool asyncEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-773314"></a>

## HdGpGenerativeProcedural::AsyncUpdate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 177 · prototype

```
HDGP_API AsyncState HdGpGenerativeProcedural::AsyncUpdate(const ChildPrimTypeMap & previousResult,ChildPrimTypeMap * outputPrimTypes,HdSceneIndexObserver::DirtiedPrimEntries * outputDirtiedPrims)
```

Реализация для этой записи пока не установлена.

<a id="sym-773315"></a>

## HdGpGenerativeProcedural::_GetProceduralPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProcedural.h, строка 184 · prototype

```
HDGP_API const SdfPath & HdGpGenerativeProcedural::_GetProceduralPrimPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-773316"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 21 · prototype

```
TF_DECLARE_REF_PTRS(HdGpGenerativeProceduralFilteringSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-773317"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 44 · function

```
HdGpGenerativeProceduralFilteringSceneIndexRefPtr HdGpGenerativeProceduralFilteringSceneIndex::New(const HdSceneIndexBaseRefPtr & inputScene,const TfTokenVector & allowedProceduralTypes)
```

AST · строки 44–50

```
47 Возвращает TfCreateRefPtr( new HdGpGenerativeProceduralFilteringSceneIndex( inputScene, allowedProceduralTypes))
```

<a id="sym-773318"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 65 · function

```
HdGpGenerativeProceduralFilteringSceneIndexRefPtr HdGpGenerativeProceduralFilteringSceneIndex::New(const HdSceneIndexBaseRefPtr & inputScene,const TfTokenVector & allowedProceduralTypes,const std::optional<TfToken> & targetPrimTypeName,const std::optional<TfToken> & allowedPrimTypeName,const std::optional<TfToken> & skippedPrimTypeName)
```

AST · строки 65–75

```
71 Возвращает TfCreateRefPtr( new HdGpGenerativeProceduralFilteringSceneIndex( inputScene, allowedProceduralTypes, targetPrimTypeName, allowedPrimTypeName, skippedPrimTypeName))
```

<a id="sym-773319"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 78 · prototype

```
HDGP_API HdSceneIndexPrim HdGpGenerativeProceduralFilteringSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773320"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 81 · prototype

```
HDGP_API SdfPathVector HdGpGenerativeProceduralFilteringSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773321"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::HdGpGenerativeProceduralFilteringSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 84 · prototype

```
HdGpGenerativeProceduralFilteringSceneIndex::HdGpGenerativeProceduralFilteringSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const TfTokenVector & allowedProceduralTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-773322"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::HdGpGenerativeProceduralFilteringSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 87 · prototype

```
HdGpGenerativeProceduralFilteringSceneIndex::HdGpGenerativeProceduralFilteringSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const TfTokenVector & allowedProceduralTypes,const std::optional<TfToken> & targetPrimTypeName,const std::optional<TfToken> & allowedPrimTypeName,const std::optional<TfToken> & skippedPrimTypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773323"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 94 · prototype

```
void HdGpGenerativeProceduralFilteringSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-773324"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 97 · prototype

```
void HdGpGenerativeProceduralFilteringSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-773325"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 100 · prototype

```
void HdGpGenerativeProceduralFilteringSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-773326"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::_GetProceduralType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 104 · prototype

```
TfToken HdGpGenerativeProceduralFilteringSceneIndex::_GetProceduralType(HdSceneIndexPrim const & prim) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773327"></a>

## HdGpGenerativeProceduralFilteringSceneIndex::_ShouldSkipPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralFilteringSceneIndex.h, строка 111 · prototype

```
_ShouldSkipResult HdGpGenerativeProceduralFilteringSceneIndex::_ShouldSkipPrim(HdSceneIndexPrim const & prim) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773328"></a>

## HdGpGenerativeProceduralPlugin::Construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPlugin.h, строка 29 · prototype

```
HDGP_API HdGpGenerativeProcedural * HdGpGenerativeProceduralPlugin::Construct(const SdfPath & proceduralPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-773329"></a>

## HdGpGenerativeProceduralPlugin::HdGpGenerativeProceduralPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPlugin.h, строка 35 · prototype

```
HDGP_API HdGpGenerativeProceduralPlugin::HdGpGenerativeProceduralPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-773330"></a>

## HdGpGenerativeProceduralPlugin::~HdGpGenerativeProceduralPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPlugin.h, строка 38 · prototype

```
HDGP_API HdGpGenerativeProceduralPlugin::~HdGpGenerativeProceduralPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-773331"></a>

## HdGpGenerativeProceduralPluginRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPluginRegistry.h, строка 25 · prototype

```
HDGP_API HdGpGenerativeProceduralPluginRegistry & HdGpGenerativeProceduralPluginRegistry::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-773332"></a>

## HdGpGenerativeProceduralPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPluginRegistry.h, строка 31 · prototype

```
void HdGpGenerativeProceduralPluginRegistry::Define()
```

[Разбор связанной реализации](symbols-0774.md#sym-773335)

Комментарий исходника

```

Entry point for defining an HdSceneIndexPlugin plugin.
```

<a id="sym-773333"></a>

## HdGpGenerativeProceduralPluginRegistry::ConstructProcedural

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPluginRegistry.h, строка 34 · prototype

```
HDGP_API HdGpGenerativeProcedural * HdGpGenerativeProceduralPluginRegistry::ConstructProcedural(const TfToken & proceduralTypeName,const SdfPath & proceduralPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-773334"></a>

## HdGpGenerativeProceduralPluginRegistry::HdGpGenerativeProceduralPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPluginRegistry.h, строка 42 · prototype

```
HdGpGenerativeProceduralPluginRegistry::HdGpGenerativeProceduralPluginRegistry()
```

Комментарий исходника

```
Singleton gets private constructed
```

<a id="sym-773335"></a>

## HdGpGenerativeProceduralPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralPluginRegistry.h, строка 49 · function

```
void HdGpGenerativeProceduralPluginRegistry::Define()
```

AST · строки 49–52

```
51 Вызывает HfPluginRegistry::Define<T, HdGpGenerativeProceduralPlugin, Bases...>()
```

<a id="sym-773336"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 45 · prototype

```
TF_DECLARE_REF_PTRS(HdGpGenerativeProceduralResolvingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-773337"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 51 · function

```
HdGpGenerativeProceduralResolvingSceneIndexRefPtr HdGpGenerativeProceduralResolvingSceneIndex::New(const HdSceneIndexBaseRefPtr & inputScene)
```

AST · строки 51–55

```
53 Возвращает TfCreateRefPtr( new HdGpGenerativeProceduralResolvingSceneIndex(inputScene))
```

<a id="sym-773338"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 57 · function

```
HdGpGenerativeProceduralResolvingSceneIndexRefPtr HdGpGenerativeProceduralResolvingSceneIndex::New(const HdSceneIndexBaseRefPtr & inputScene,const TfToken & targetPrimTypeName)
```

AST · строки 57–63

```
60 Возвращает TfCreateRefPtr( new HdGpGenerativeProceduralResolvingSceneIndex( inputScene, targetPrimTypeName))
```

<a id="sym-773339"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 68 · prototype

```
HDGP_API HdSceneIndexPrim HdGpGenerativeProceduralResolvingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773340"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 71 · prototype

```
HDGP_API SdfPathVector HdGpGenerativeProceduralResolvingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773341"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::HdGpGenerativeProceduralResolvingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 76 · prototype

```
HDGP_API HdGpGenerativeProceduralResolvingSceneIndex::HdGpGenerativeProceduralResolvingSceneIndex(const HdSceneIndexBaseRefPtr & inputScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-773342"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::HdGpGenerativeProceduralResolvingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 80 · prototype

```
HDGP_API HdGpGenerativeProceduralResolvingSceneIndex::HdGpGenerativeProceduralResolvingSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const TfToken & targetPrimTypeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773343"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 86 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-773344"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 90 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-773345"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 94 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-773346"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_SystemMessage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 100 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_SystemMessage(const TfToken & messageType,const HdDataSourceBaseHandle & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-773347"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_ConstructProcedural

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 106 · prototype

```
HdGpGenerativeProcedural * HdGpGenerativeProceduralResolvingSceneIndex::_ConstructProcedural(const TfToken & typeName,const SdfPath & proceduralPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-773348"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_CombinePathArrays

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 114 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_CombinePathArrays(const _DensePathSet & s,SdfPathVector * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-773349"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_ProcEntry::_ProcEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 139 · function

```
HdGpGenerativeProceduralResolvingSceneIndex::_ProcEntry::_ProcEntry()
```

AST · строки 139–141

```
140 Инициализирует — : state(StateUncooked)
141 Пустое тело функции.
```

<a id="sym-773350"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_ProcEntry::_ProcEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 143 · function

```
HdGpGenerativeProceduralResolvingSceneIndex::_ProcEntry::_ProcEntry(const _ProcEntry & rhs)
```

AST · строки 143–151

```
145 Вызывает state.store(rhs.state.load())
146 Записывает в proc значение rhs.proc
147 Записывает в typeName значение rhs.typeName
148 Записывает в childTypes значение rhs.childTypes
149 Записывает в dependencies значение rhs.dependencies
150 Записывает в childHierarchy значение rhs.childHierarchy
```

<a id="sym-773351"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 154 · prototype

```
HdGpGenerativeProceduralResolvingSceneIndex::TF_DECLARE_WEAK_PTRS(_ProcEntry)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-773352"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_GeneratedPrimEntry::_GeneratedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 158 · function

```
HdGpGenerativeProceduralResolvingSceneIndex::_GeneratedPrimEntry::_GeneratedPrimEntry()
```

AST · строки 158–160

```
159 Инициализирует — : responsibleProc(nullptr)
160 Пустое тело функции.
```

<a id="sym-773353"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_GeneratedPrimEntry::_GeneratedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 162 · function

```
HdGpGenerativeProceduralResolvingSceneIndex::_GeneratedPrimEntry::_GeneratedPrimEntry(_ProcEntry * p)
```

AST · строки 162–164

```
163 Инициализирует — : responsibleProc(p)
164 Пустое тело функции.
```

<a id="sym-773354"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_GeneratedPrimEntry::_GeneratedPrimEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 166 · function

```
HdGpGenerativeProceduralResolvingSceneIndex::_GeneratedPrimEntry::_GeneratedPrimEntry(const _GeneratedPrimEntry & rhs)
```

AST · строки 166–169

```
168 Вызывает responsibleProc.store(rhs.responsibleProc.load())
```

<a id="sym-773355"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_UpdateProceduralDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 196 · prototype

```
_ProcEntry * HdGpGenerativeProceduralResolvingSceneIndex::_UpdateProceduralDependencies(const SdfPath & proceduralPrimPath,_Notices * outputNotices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773356"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_UpdateProcedural

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 200 · prototype

```
_ProcEntry * HdGpGenerativeProceduralResolvingSceneIndex::_UpdateProcedural(const SdfPath & proceduralPrimPath,bool forceUpdate,_Notices * outputNotices,const HdGpGenerativeProcedural::DependencyMap * dirtiedDependencies=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773357"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_UpdateProceduralResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 209 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_UpdateProceduralResult(_ProcEntry * procEntry,const SdfPath & proceduralPrimPath,const HdGpGenerativeProcedural::ChildPrimTypeMap & newChildTypes,_Notices * outputNotices) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773358"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_RemoveProcedural

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 216 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_RemoveProcedural(const SdfPath & proceduralPrimPath,_Notices * outputNotices=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773359"></a>

## HdGpGenerativeProceduralResolvingSceneIndex::_GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/generativeProceduralResolvingSceneIndex.h, строка 224 · prototype

```
void HdGpGenerativeProceduralResolvingSceneIndex::_GarbageCollect()
```

Комментарий исходника

```
XXX Does thread-unsafe deletion.
Removes deleted entries from _generatedPrims.
This is private for now but intended for future use by a discussed formal
method on HdSceneIndexBase itself.
```

<a id="sym-773360"></a>

## HdGpSceneIndexPlugin::GetInsertionPhase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/sceneIndexPlugin.h, строка 31 · function

```
const HdSceneIndexPluginRegistry::InsertionPhase HdGpSceneIndexPlugin::GetInsertionPhase()
```

AST · строки 31–37

```
36 Возвращает 2
```

<a id="sym-773361"></a>

## HdGpSceneIndexPlugin::HdGpSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/sceneIndexPlugin.h, строка 40 · prototype

```
HDGP_API HdGpSceneIndexPlugin::HdGpSceneIndexPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-773362"></a>

## HdGpSceneIndexPlugin::_AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdGp/sceneIndexPlugin.h, строка 43 · prototype

```
HdSceneIndexBaseRefPtr HdGpSceneIndexPlugin::_AppendSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-773363"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/debugCodes.h, строка 15 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(HDMTLX_DOCUMENT,HDMTLX_VERSION_UPGRADE,HDMTLX_WRITE_DOCUMENT,HDMTLX_WRITE_DOCUMENT_WITHOUT_INCLUDES)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-773364"></a>

## HdMtlxSearchPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 39 · prototype

```
HDMTLX_API const MaterialX::FileSearchPath & HdMtlxSearchPaths()
```

Реализация для этой записи пока не установлена.

<a id="sym-773365"></a>

## HdMtlxStdLibraries

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 45 · prototype

```
HDMTLX_API const MaterialX::DocumentPtr & HdMtlxStdLibraries()
```

Реализация для этой записи пока не установлена.

<a id="sym-773366"></a>

## HdMtlxConvertToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 50 · prototype

```
HDMTLX_API std::string HdMtlxConvertToString(VtValue const & hdParameterValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-773367"></a>

## HdMtlxTexturePrimvarData::HdMtlxTexturePrimvarData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 54 · prototype

```
HdMtlxTexturePrimvarData::HdMtlxTexturePrimvarData()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-773368"></a>

## HdMtlxCreateNameFromPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 63 · prototype

```
HDMTLX_API std::string HdMtlxCreateNameFromPath(SdfPath const & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-773369"></a>

## HdMtlxGetNodeDef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 72 · prototype

```
HDMTLX_API MaterialX::NodeDefPtr HdMtlxGetNodeDef(TfToken const & hdNodeType,MaterialX::DocumentPtr const & mxDoc=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-773370"></a>

## HdMtlxGetNodeDefName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 80 · prototype

```
HDMTLX_API std::string HdMtlxGetNodeDefName(std::string const & prevMxNodeDefName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773371"></a>

## HdMtlxGetMxTerminalName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 86 · prototype

```
HDMTLX_API std::string HdMtlxGetMxTerminalName(HdMaterialNetworkInterface * netInterface,TfToken const & hdTerminalNodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773372"></a>

## HdMtlxGetMxTerminalName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 94 · prototype

```
HDMTLX_API std::string HdMtlxGetMxTerminalName(std::string const & mxTerminalType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773373"></a>

## HdMtlxCreateMtlxDocumentFromHdNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 101 · prototype

```
HDMTLX_API MaterialX::DocumentPtr HdMtlxCreateMtlxDocumentFromHdNetwork(HdMaterialNetwork2 const & hdNetwork,HdMaterialNode2 const & hdMaterialXNode,SdfPath const & hdMaterialXNodePath,SdfPath const & materialPath,MaterialX::DocumentPtr const & libraries,HdMtlxTexturePrimvarData * mxHdData=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-773374"></a>

## HdMtlxCreateMtlxDocumentFromHdMaterialNetworkInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/hdMtlx.h, строка 112 · prototype

```
HDMTLX_API MaterialX::DocumentPtr HdMtlxCreateMtlxDocumentFromHdMaterialNetworkInterface(HdMaterialNetworkInterface * netInterface,TfToken const & terminalNodeName,TfTokenVector const & terminalNodeConnectionNames,MaterialX::DocumentPtr const & libraries,HdMtlxTexturePrimvarData * mxHdData=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-773375"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdMtlx/tokens.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdMtlxTokens,HDMTLX_API,HDMTLX_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773376"></a>

## HdStBasisCurves::HdStBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 60 · prototype

```
HDST_API HdStBasisCurves::HdStBasisCurves(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773377"></a>

## HdStBasisCurves::~HdStBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 63 · prototype

```
HDST_API HdStBasisCurves::~HdStBasisCurves()
```

Реализация для этой записи пока не установлена.

<a id="sym-773378"></a>

## HdStBasisCurves::UpdateRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 66 · prototype

```
HDST_API void HdStBasisCurves::UpdateRenderTag(HdSceneDelegate * delegate,HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773379"></a>

## HdStBasisCurves::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 70 · prototype

```
HDST_API void HdStBasisCurves::Sync(HdSceneDelegate * delegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits,TfToken const & reprToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-773380"></a>

## HdStBasisCurves::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 76 · prototype

```
HDST_API void HdStBasisCurves::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773381"></a>

## HdStBasisCurves::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 79 · prototype

```
HDST_API HdDirtyBits HdStBasisCurves::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773382"></a>

## HdStBasisCurves::GetBuiltinPrimvarNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 82 · prototype

```
HDST_API TfTokenVector const & HdStBasisCurves::GetBuiltinPrimvarNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773383"></a>

## HdStBasisCurves::_InitRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 86 · prototype

```
HDST_API void HdStBasisCurves::_InitRepr(TfToken const & reprToken,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773384"></a>

## HdStBasisCurves::_PropagateDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 89 · prototype

```
HDST_API HdDirtyBits HdStBasisCurves::_PropagateDirtyBits(HdDirtyBits bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773385"></a>

## HdStBasisCurves::_UpdateRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 91 · prototype

```
void HdStBasisCurves::_UpdateRepr(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,TfToken const & reprToken,HdDirtyBits * dirtyBitsState)
```

Реализация для этой записи пока не установлена.

<a id="sym-773386"></a>

## HdStBasisCurves::_PopulateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 96 · prototype

```
void HdStBasisCurves::_PopulateTopology(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits,const HdBasisCurvesReprDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-773387"></a>

## HdStBasisCurves::_PopulateVertexPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 102 · prototype

```
void HdStBasisCurves::_PopulateVertexPrimvars(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773388"></a>

## HdStBasisCurves::_PopulateVaryingPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 107 · prototype

```
void HdStBasisCurves::_PopulateVaryingPrimvars(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773389"></a>

## HdStBasisCurves::_PopulateElementPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 112 · prototype

```
void HdStBasisCurves::_PopulateElementPrimvars(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773390"></a>

## HdStBasisCurves::_SupportsRefinement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 138 · prototype

```
bool HdStBasisCurves::_SupportsRefinement(int refineLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-773391"></a>

## HdStBasisCurves::_SupportsUserWidths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 139 · prototype

```
bool HdStBasisCurves::_SupportsUserWidths(HdStDrawItem * drawItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-773392"></a>

## HdStBasisCurves::_SupportsUserNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 140 · prototype

```
bool HdStBasisCurves::_SupportsUserNormals(HdStDrawItem * drawItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-773393"></a>

## HdStBasisCurves::_UpdateDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 142 · prototype

```
void HdStBasisCurves::_UpdateDrawItem(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits,const HdBasisCurvesReprDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-773394"></a>

## HdStBasisCurves::_UpdateDrawItemGeometricShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 148 · prototype

```
void HdStBasisCurves::_UpdateDrawItemGeometricShader(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,const HdBasisCurvesReprDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-773395"></a>

## HdStBasisCurves::_UpdateShadersForAllReprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 153 · prototype

```
void HdStBasisCurves::_UpdateShadersForAllReprs(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,bool updateMaterialNetworkShader,bool updateGeometricShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-773396"></a>

## HdStBasisCurves::_UpdateMaterialTagsForAllReprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/basisCurves.h, строка 158 · prototype

```
void HdStBasisCurves::_UpdateMaterialTagsForAllReprs(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773397"></a>

## HdStBinding::HdStBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 83 · function

```
HdStBinding::HdStBinding()
```

AST · строки 83–83

```
83 Инициализирует — : _typeAndLocation(-1)
83 Пустое тело функции.
```

<a id="sym-773398"></a>

## HdStBinding::HdStBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 84 · function

```
HdStBinding::HdStBinding(Type type,int location,int textureUnit=0)
```

Передаёт управление Set с аргументами type, location, textureUnit. Сам вызов записан как отдельная инструкция.

AST · строки 84–86

```
85 Вызывает Set(type, location, textureUnit)
```

<a id="sym-773399"></a>

## HdStBinding::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 87 · function

```
void HdStBinding::Set(Type type,int location,int textureUnit)
```

AST · строки 87–89

```
88 Записывает в _typeAndLocation значение (textureUnit << 24)|(location << 8)|(int)(type)
```

<a id="sym-773400"></a>

## HdStBinding::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 90 · function

```
bool HdStBinding::IsValid() const
```

Результат определяет оператор >= для левого операнда _typeAndLocation и правого операнда 0.

AST · строки 90–90

```
90 Возвращает _typeAndLocation >= 0
```

<a id="sym-773401"></a>

## HdStBinding::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 91 · function

```
Type HdStBinding::GetType() const
```

AST · строки 91–91

```
91 Возвращает (Type)(_typeAndLocation & 0xff)
```

<a id="sym-773402"></a>

## HdStBinding::GetLocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 92 · function

```
int HdStBinding::GetLocation() const
```

AST · строки 92–92

```
92 Возвращает (_typeAndLocation >> 8) & 0xffff
```

<a id="sym-773403"></a>

## HdStBinding::GetTextureUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 93 · function

```
int HdStBinding::GetTextureUnit() const
```

AST · строки 93–93

```
93 Возвращает (_typeAndLocation >> 24) & 0xff
```

<a id="sym-773404"></a>

## HdStBinding::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 94 · function

```
int HdStBinding::GetValue() const
```

AST · строки 94–94

```
94 Возвращает _typeAndLocation
```

<a id="sym-773405"></a>

## HdStBinding::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 95 · function

```
bool HdStBinding::operator <(HdStBinding const & b) const
```

AST · строки 95–97

```
96 Возвращает (_typeAndLocation < b._typeAndLocation)
```

<a id="sym-773406"></a>

## HdStBindingRequest::HdStBindingRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 114 · prototype

```
HdStBindingRequest::HdStBindingRequest()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-773407"></a>

## HdStBindingRequest::HdStBindingRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 119 · function

```
HdStBindingRequest::HdStBindingRequest(HdStBinding::Type bindingType,TfToken const & name)
```

AST · строки 119–129

```
120 Инициализирует — : _bindingType(bindingType) , _dataType(HdTypeInvalid) , _name(name) , _resource(nullptr) , _bar(nullptr) , _isInterleaved(false) , _isWritable(false) , _arraySize(0) , _concatenateNames(false)
129 Пустое тело функции.
```

<a id="sym-773408"></a>

## HdStBindingRequest::HdStBindingRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 133 · function

```
HdStBindingRequest::HdStBindingRequest(HdStBinding::Type bindingType,TfToken const & name,HdType dataType)
```

AST · строки 133–144

```
135 Инициализирует — : _bindingType(bindingType) , _dataType(dataType) , _name(name) , _resource(nullptr) , _bar(nullptr) , _isInterleaved(false) , _isWritable(false) , _arraySize(0) , _concatenateNames(false)
144 Пустое тело функции.
```

<a id="sym-773409"></a>

## HdStBindingRequest::HdStBindingRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 148 · function

```
HdStBindingRequest::HdStBindingRequest(HdStBinding::Type bindingType,TfToken const & name,HdStBufferResourceSharedPtr const & resource)
```

AST · строки 148–159

```
150 Инициализирует — : _bindingType(bindingType) , _dataType(resource->GetTupleType().type) , _name(name) , _resource(resource) , _bar(nullptr) , _isInterleaved(false) , _isWritable(false) , _arraySize(0) , _concatenateNames(false)
159 Пустое тело функции.
```

<a id="sym-773410"></a>

## HdStBindingRequest::HdStBindingRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 166 · function

```
HdStBindingRequest::HdStBindingRequest(HdStBinding::Type type,TfToken const & name,HdBufferArrayRangeSharedPtr bar,bool interleave,bool writable=false,size_t arraySize=0,bool concatenateNames=false)
```

AST · строки 166–179

```
170 Инициализирует — : _bindingType(type) , _dataType(HdTypeInvalid) , _name(name) , _resource(nullptr) , _bar(bar) , _isInterleaved(interleave) , _isWritable(writable) , _arraySize(arraySize) , _concatenateNames(concatenateNames)
179 Пустое тело функции.
```

<a id="sym-773411"></a>

## HdStBindingRequest::IsResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 187 · function

```
bool HdStBindingRequest::IsResource() const
```

Возвращает результат bool с аргументами _resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает bool(_resource)
```

<a id="sym-773412"></a>

## HdStBindingRequest::IsBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 194 · function

```
bool HdStBindingRequest::IsBufferArray() const
```

AST · строки 194–196

```
195 Возвращает _bar && !_isInterleaved
```

<a id="sym-773413"></a>

## HdStBindingRequest::IsInterleavedBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 202 · function

```
bool HdStBindingRequest::IsInterleavedBufferArray() const
```

AST · строки 202–204

```
203 Возвращает _bar && _isInterleaved
```

<a id="sym-773414"></a>

## HdStBindingRequest::isWritable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 208 · function

```
bool HdStBindingRequest::isWritable() const
```

AST · строки 208–210

```
209 Возвращает _bar && _isWritable
```

<a id="sym-773415"></a>

## HdStBindingRequest::IsTypeless

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 214 · function

```
bool HdStBindingRequest::IsTypeless() const
```

AST · строки 214–216

```
215 Возвращает (!_bar) && (!_resource) && (_dataType == HdTypeInvalid)
```

<a id="sym-773416"></a>

## HdStBindingRequest::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 224 · function

```
TfToken const & HdStBindingRequest::GetName() const
```

Границы Ctags · строки 224–226

```
225 Возвращает _name
```

<a id="sym-773417"></a>

## HdStBindingRequest::GetBindingType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 228 · function

```
HdStBinding::Type HdStBindingRequest::GetBindingType() const
```

AST · строки 228–230

```
229 Возвращает _bindingType
```

<a id="sym-773418"></a>

## HdStBindingRequest::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 233 · function

```
HdStBufferResourceSharedPtr const & HdStBindingRequest::GetResource() const
```

Границы Ctags · строки 233–235

```
234 Возвращает _resource
```

<a id="sym-773419"></a>

## HdStBindingRequest::GetByteOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 237 · function

```
int HdStBindingRequest::GetByteOffset() const
```

AST · строки 237–245

```
239 Если (_resource)
239   Возвращает _resource->GetOffset()
243 Если (_bar)
243   Возвращает _bar->GetByteOffset(TfToken())
244 Возвращает 0
```

<a id="sym-773420"></a>

## HdStBindingRequest::GetBar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 248 · function

```
HdBufferArrayRangeSharedPtr const & HdStBindingRequest::GetBar() const
```

Границы Ctags · строки 248–250

```
249 Возвращает _bar
```

<a id="sym-773421"></a>

## HdStBindingRequest::GetDataType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 253 · function

```
HdType HdStBindingRequest::GetDataType() const
```

AST · строки 253–255

```
254 Возвращает _dataType
```

<a id="sym-773422"></a>

## HdStBindingRequest::GetArraySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 258 · function

```
size_t HdStBindingRequest::GetArraySize() const
```

AST · строки 258–260

```
259 Возвращает _arraySize
```

<a id="sym-773423"></a>

## HdStBindingRequest::ConcatenateNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 264 · function

```
bool HdStBindingRequest::ConcatenateNames() const
```

AST · строки 264–266

```
265 Возвращает _concatenateNames
```

<a id="sym-773424"></a>

## HdStBindingRequest::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 272 · prototype

```
HDST_API bool HdStBindingRequest::operator ==(HdStBindingRequest const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773425"></a>

## HdStBindingRequest::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 275 · prototype

```
HDST_API bool HdStBindingRequest::operator !=(HdStBindingRequest const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773426"></a>

## HdStBindingRequest::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 287 · prototype

```
HDST_API size_t HdStBindingRequest::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773427"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/binding.h, строка 291 · function

```
void TfHashAppend(HashState & h,HdStBindingRequest const & br)
```

Передаёт управление h.Append с аргументами br._name, br._bindingType, br._dataType, br._isInterleaved. Сам вызов записан как отдельная инструкция.

AST · строки 291–296

```
292 Вызывает h.Append(br._name, br._bindingType, br._dataType, br._isInterleaved)
```

<a id="sym-773428"></a>

## HdStBufferArrayRange::HdStBufferArrayRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 45 · prototype

```
HdStBufferArrayRange::HdStBufferArrayRange(HdStResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773429"></a>

## HdStBufferArrayRange::~HdStBufferArrayRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 53 · prototype

```
HDST_API HdStBufferArrayRange::~HdStBufferArrayRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-773430"></a>

## HdStBufferArrayRange::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 57 · prototype

```
HdStBufferResourceSharedPtr HdStBufferArrayRange::GetResource() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773431"></a>

## HdStBufferArrayRange::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 60 · prototype

```
HdStBufferResourceSharedPtr HdStBufferArrayRange::GetResource(TfToken const & name)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773432"></a>

## HdStBufferArrayRange::GetResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 63 · prototype

```
HdStBufferResourceNamedList const & HdStBufferArrayRange::GetResources() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773433"></a>

## HdStBufferArrayRange::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 67 · prototype

```
HDST_API void HdStBufferArrayRange::GetBufferSpecs(HdBufferSpecVector * bufferSpecs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773434"></a>

## HdStBufferArrayRange::GetElementStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 69 · function

```
int HdStBufferArrayRange::GetElementStride() const
```

AST · строки 69–71

```
70 Возвращает 0
```

<a id="sym-773435"></a>

## HdStBufferArrayRange::GetResourceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 74 · prototype

```
HdStResourceRegistry * HdStBufferArrayRange::GetResourceRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-773436"></a>

## HdStBufferArrayRange::GetResourceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 76 · prototype

```
HdStResourceRegistry * HdStBufferArrayRange::GetResourceRegistry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773437"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 83 · prototype

```
HDST_API std::ostream & operator <<(std::ostream & out,const HdStBufferArrayRange & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-773438"></a>

## HdStBufferArrayRangeContainer::HdStBufferArrayRangeContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 94 · function

```
HdStBufferArrayRangeContainer::HdStBufferArrayRangeContainer(int size)
```

AST · строки 94–94

```
94 Инициализирует — : _ranges(size)
94 Пустое тело функции.
```

<a id="sym-773439"></a>

## HdStBufferArrayRangeContainer::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 99 · prototype

```
HDST_API void HdStBufferArrayRangeContainer::Set(int index,HdStBufferArrayRangeSharedPtr const & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-773440"></a>

## HdStBufferArrayRangeContainer::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRange.h, строка 104 · prototype

```
HDST_API HdStBufferArrayRangeSharedPtr const & HdStBufferArrayRangeContainer::Get(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773441"></a>

## HdStBufferArrayRegistry::HdStBufferArrayRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 44 · prototype

```
HDST_API HdStBufferArrayRegistry::HdStBufferArrayRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-773442"></a>

## HdStBufferArrayRegistry::~HdStBufferArrayRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 45 · prototype

```
HdStBufferArrayRegistry::~HdStBufferArrayRegistry()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-773443"></a>

## HdStBufferArrayRegistry::AllocateRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 50 · prototype

```
HDST_API HdBufferArrayRangeSharedPtr HdStBufferArrayRegistry::AllocateRange(HdStAggregationStrategy * strategy,TfToken const & role,HdBufferSpecVector const & bufferSpecs,HdBufferArrayUsageHint usageHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-773444"></a>

## HdStBufferArrayRegistry::ReallocateAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 58 · prototype

```
HDST_API void HdStBufferArrayRegistry::ReallocateAll(HdStAggregationStrategy * strategy)
```

Реализация для этой записи пока не установлена.

<a id="sym-773445"></a>

## HdStBufferArrayRegistry::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 62 · prototype

```
HDST_API void HdStBufferArrayRegistry::GarbageCollect()
```

Реализация для этой записи пока не установлена.

<a id="sym-773446"></a>

## HdStBufferArrayRegistry::GetResourceAllocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 68 · prototype

```
HDST_API size_t HdStBufferArrayRegistry::GetResourceAllocation(HdStAggregationStrategy * strategy,VtDictionary & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773447"></a>

## HdStBufferArrayRegistry::HdStBufferArrayRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 78 · prototype

```
HdStBufferArrayRegistry::HdStBufferArrayRegistry(const HdStBufferArrayRegistry &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773448"></a>

## HdStBufferArrayRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 79 · prototype

```
HdStBufferArrayRegistry & HdStBufferArrayRegistry::operator =(const HdStBufferArrayRegistry &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-773449"></a>

## HdStBufferArrayRegistry::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 100 · function

```
HdStBufferArrayRegistry::_Entry::_Entry()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-773450"></a>

## HdStBufferArrayRegistry::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 101 · function

```
HdStBufferArrayRegistry::_Entry::_Entry(const _Entry & other)
```

AST · строки 101–101

```
101 Вызывает TF_VERIFY(bufferArrays.empty())
```

<a id="sym-773451"></a>

## HdStBufferArrayRegistry::_EntryIsNotEmpty::_EntryIsNotEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 111 · function

```
HdStBufferArrayRegistry::_EntryIsNotEmpty::_EntryIsNotEmpty(const _Entry & entry)
```

AST · строки 111–111

```
111 Инициализирует — : _entry(entry)
111 Пустое тело функции.
```

<a id="sym-773452"></a>

## HdStBufferArrayRegistry::_EntryIsNotEmpty::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 113 · function

```
bool HdStBufferArrayRegistry::_EntryIsNotEmpty::operator ()()
```

AST · строки 113–115

```
114 Возвращает (!(_entry.bufferArrays.empty()))
```

<a id="sym-773453"></a>

## HdStBufferArrayRegistry::_InsertNewBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferArrayRegistry.h, строка 132 · prototype

```
void HdStBufferArrayRegistry::_InsertNewBufferArray(_Entry & entry,const HdBufferArraySharedPtr & expectedTail,HdStAggregationStrategy * strategy,TfToken const & role,HdBufferSpecVector const & bufferSpecs,HdBufferArrayUsageHint usageHint)
```

Комментарий исходника

```
Concurrently adds a new buffer to an entry in the cache.
If expectedTail differs from the buffer at the end of the
entries list after locking, then this function fails and
does not add a new buffer (because another thread beat it
to it).
strategy is the factory class used to create the BufferArray.
role and bufferSpecs are parameters to the BufferArray creation.
```

<a id="sym-773454"></a>

## HdStBufferResource::HdStBufferResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 42 · prototype

```
HDST_API HdStBufferResource::HdStBufferResource(TfToken const & role,HdTupleType tupleType,int offset,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-773455"></a>

## HdStBufferResource::~HdStBufferResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 48 · prototype

```
HDST_API HdStBufferResource::~HdStBufferResource()
```

Реализация для этой записи пока не установлена.

<a id="sym-773456"></a>

## HdStBufferResource::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 51 · function

```
TfToken const & HdStBufferResource::GetRole() const
```

Границы Ctags · строки 51–51

```
51 Возвращает _role
```

<a id="sym-773457"></a>

## HdStBufferResource::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 54 · function

```
size_t HdStBufferResource::GetSize() const
```

AST · строки 54–54

```
54 Возвращает _size
```

<a id="sym-773458"></a>

## HdStBufferResource::GetTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 57 · function

```
HdTupleType HdStBufferResource::GetTupleType() const
```

AST · строки 57–57

```
57 Возвращает _tupleType
```

<a id="sym-773459"></a>

## HdStBufferResource::GetOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 60 · function

```
int HdStBufferResource::GetOffset() const
```

AST · строки 60–60

```
60 Возвращает _offset
```

<a id="sym-773460"></a>

## HdStBufferResource::GetStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 63 · function

```
int HdStBufferResource::GetStride() const
```

AST · строки 63–63

```
63 Возвращает _stride
```

<a id="sym-773461"></a>

## HdStBufferResource::SetAllocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 67 · prototype

```
HDST_API void HdStBufferResource::SetAllocation(HgiBufferHandle const & handle,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-773462"></a>

## HdStBufferResource::GetHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 70 · function

```
HgiBufferHandle & HdStBufferResource::GetHandle()
```

Границы Ctags · строки 70–70

```
70 Возвращает _handle
```

<a id="sym-773463"></a>

## HdStBufferResource::HdStBufferResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 73 · prototype

```
HdStBufferResource::HdStBufferResource(const HdStBufferResource &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773464"></a>

## HdStBufferResource::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferResource.h, строка 74 · prototype

```
HdStBufferResource & HdStBufferResource::operator =(const HdStBufferResource &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-773465"></a>

## HdStReadBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferUtils.h, строка 24 · prototype

```
HDST_API VtValue HdStReadBuffer(HgiBufferHandle const & buffer,HdTupleType tupleType,int offset,int stride,int numElements,int elementStride,HdStResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773466"></a>

## HdStBufferRelocator::HdStBufferRelocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferUtils.h, строка 38 · function

```
HdStBufferRelocator::HdStBufferRelocator(HgiBufferHandle const & srcBuffer,HgiBufferHandle const & dstBuffer)
```

AST · строки 38–40

```
39 Инициализирует — : _srcBuffer(srcBuffer), _dstBuffer(dstBuffer)
40 Пустое тело функции.
```

<a id="sym-773467"></a>

## HdStBufferRelocator::AddRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferUtils.h, строка 45 · prototype

```
HDST_API void HdStBufferRelocator::AddRange(ptrdiff_t readOffset,ptrdiff_t writeOffset,ptrdiff_t copySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-773468"></a>

## HdStBufferRelocator::Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferUtils.h, строка 51 · prototype

```
HDST_API void HdStBufferRelocator::Commit(class HgiBlitCmds * blitCmds)
```

Реализация для этой записи пока не установлена.

<a id="sym-773469"></a>

## HdStBufferRelocator::_CopyUnit::_CopyUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferUtils.h, строка 55 · function

```
HdStBufferRelocator::_CopyUnit::_CopyUnit(ptrdiff_t read,ptrdiff_t write,ptrdiff_t size)
```

AST · строки 55–56

```
56 Инициализирует — : readOffset(read), writeOffset(write), copySize(size)
56 Пустое тело функции.
```

<a id="sym-773470"></a>

## HdStBufferRelocator::_CopyUnit::Concat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/bufferUtils.h, строка 58 · function

```
bool HdStBufferRelocator::_CopyUnit::Concat(_CopyUnit const & next)
```

AST · строки 58–65

```
59 Если (readOffset + copySize == next.readOffset && writeOffset + copySize == next.writeOffset)
61   Обновляет copySize операцией += с next.copySize
62   Возвращает true
64 Возвращает false
```

<a id="sym-773471"></a>

## HdStCommandBuffer::HdStCommandBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 50 · prototype

```
HDST_API HdStCommandBuffer::HdStCommandBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-773472"></a>

## HdStCommandBuffer::~HdStCommandBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 52 · prototype

```
HDST_API HdStCommandBuffer::~HdStCommandBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-773473"></a>

## HdStCommandBuffer::PrepareDraw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 56 · prototype

```
HDST_API void HdStCommandBuffer::PrepareDraw(HgiGraphicsCmds * gfxCmds,HdStRenderPassStateSharedPtr const & renderPassState,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-773474"></a>

## HdStCommandBuffer::ExecuteDraw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 62 · prototype

```
HDST_API void HdStCommandBuffer::ExecuteDraw(HgiGraphicsCmds * gfxCmds,HdStRenderPassStateSharedPtr const & renderPassState,HdStResourceRegistrySharedPtr const & resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773475"></a>

## HdStCommandBuffer::SyncDrawItemVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 68 · prototype

```
HDST_API void HdStCommandBuffer::SyncDrawItemVisibility(unsigned visChangeCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-773476"></a>

## HdStCommandBuffer::SetDrawItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 74 · prototype

```
HDST_API void HdStCommandBuffer::SetDrawItems(HdDrawItemConstPtrVectorSharedPtr const & drawItems,unsigned currentBatchVersion,Hgi const * hgi)
```

Реализация для этой записи пока не установлена.

<a id="sym-773477"></a>

## HdStCommandBuffer::RebuildDrawBatchesIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 80 · prototype

```
HDST_API void HdStCommandBuffer::RebuildDrawBatchesIfNeeded(unsigned currentBatchVersion,Hgi const * hgi)
```

Реализация для этой записи пока не установлена.

<a id="sym-773478"></a>

## HdStCommandBuffer::GetTotalSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 84 · function

```
size_t HdStCommandBuffer::GetTotalSize() const
```

AST · строки 84–87

```
85 Если (_drawItems)
85   Возвращает _drawItems->size()
86 Возвращает 0
```

<a id="sym-773479"></a>

## HdStCommandBuffer::GetVisibleSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 90 · function

```
size_t HdStCommandBuffer::GetVisibleSize() const
```

AST · строки 90–90

```
90 Возвращает _visibleSize
```

<a id="sym-773480"></a>

## HdStCommandBuffer::GetCulledSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 93 · function

```
size_t HdStCommandBuffer::GetCulledSize() const
```

AST · строки 93–98

```
94 Если (_drawItems)
95   Возвращает _drawItems->size() - _visibleSize
97 Возвращает 0
```

<a id="sym-773481"></a>

## HdStCommandBuffer::SetEnableTinyPrimCulling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 101 · prototype

```
HDST_API void HdStCommandBuffer::SetEnableTinyPrimCulling(bool tinyPrimCulling)
```

Реализация для этой записи пока не установлена.

<a id="sym-773482"></a>

## HdStCommandBuffer::_RebuildDrawBatches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 104 · prototype

```
void HdStCommandBuffer::_RebuildDrawBatches(Hgi const * hgi)
```

Реализация для этой записи пока не установлена.

<a id="sym-773483"></a>

## HdStCommandBuffer::_FrustumCullCPU

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/commandBuffer.h, строка 107 · prototype

```
void HdStCommandBuffer::_FrustumCullCPU(GfMatrix4d const & cullMatrix)
```

Комментарий исходника

```
Cull drawItemInstances based on view frustum cull matrix
```

<a id="sym-773484"></a>

## HdStComputation::~HdStComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/computation.h, строка 39 · prototype

```
HDST_API HdStComputation::~HdStComputation()
```

Реализация для этой записи пока не установлена.

<a id="sym-773485"></a>

## HdStComputation::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/computation.h, строка 42 · prototype

```
void HdStComputation::Execute(HdBufferArrayRangeSharedPtr const & range,HdResourceRegistry * resourceRegistry)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773486"></a>

## HdStComputation::GetNumOutputElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/computation.h, строка 51 · prototype

```
int HdStComputation::GetNumOutputElements() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773487"></a>

## HdStComputation::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/computation.h, строка 56 · prototype

```
void HdStComputation::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773488"></a>

## HdStComputation::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/computation.h, строка 62 · function

```
bool HdStComputation::IsValid()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-773489"></a>

## HdStCopyComputationGPU::HdStCopyComputationGPU

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/copyComputation.h, строка 28 · prototype

```
HDST_API HdStCopyComputationGPU::HdStCopyComputationGPU(HdBufferArrayRangeSharedPtr const & src,TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-773490"></a>

## HdStCopyComputationGPU::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/copyComputation.h, строка 32 · prototype

```
HDST_API void HdStCopyComputationGPU::Execute(HdBufferArrayRangeSharedPtr const & range,HdResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773491"></a>

## HdStCopyComputationGPU::GetNumOutputElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/copyComputation.h, строка 36 · prototype

```
HDST_API int HdStCopyComputationGPU::GetNumOutputElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773492"></a>

## HdStCopyComputationGPU::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/copyComputation.h, строка 39 · prototype

```
HDST_API void HdStCopyComputationGPU::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773493"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/debugCodes.h, строка 17 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(HDST_DRAW,HDST_DRAW_BATCH,HDST_FORCE_DRAW_BATCH_REBUILD,HDST_DRAW_ITEM_GATHER,HDST_DRAWITEMS_CACHE,HDST_DISABLE_FRUSTUM_CULLING,HDST_DISABLE_MULTITHREADED_CULLING,HDST_DUMP_GLSLFX_CONFIG,HDST_DUMP_FAILING_SHADER_SOURCE,HDST_DUMP_FAILING_SHADER_SOURCEFILE,HDST_DUMP_SHADER_SOURCE,HDST_DUMP_SHADER_SOURCEFILE,HDST_LOG_COMPUTE_SHADER_PROGRAM_HITS,HDST_LOG_COMPUTE_SHADER_PROGRAM_MISSES,HDST_LOG_DRAWING_SHADER_PROGRAM_HITS,HDST_LOG_DRAWING_SHADER_PROGRAM_MISSES,HDST_LOG_TEXTURE_FALLBACKS,HDST_LOG_SKIPPED_PRIMVAR,HDST_MATERIAL_ADDED,HDST_MATERIAL_REMOVED,HDST_MTLX,HDST_MTLX_VALUES,HDST_MTLX_DISABLE_ANONYMIZE,HDST_MTLX_DUMP_SHADER_SOURCEFILE)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-773494"></a>

## HdSt_DependencyForwardingSceneIndexPlugin::HdSt_DependencyForwardingSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dependencyForwardingSceneIndexPlugin.h, строка 24 · prototype

```
HdSt_DependencyForwardingSceneIndexPlugin::HdSt_DependencyForwardingSceneIndexPlugin()
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается HdSt_DependencyForwardingSceneIndexPlugin(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-773495"></a>

## HdSt_DependencyForwardingSceneIndexPlugin::_AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dependencyForwardingSceneIndexPlugin.h, строка 27 · prototype

```
HdSceneIndexBaseRefPtr HdSt_DependencyForwardingSceneIndexPlugin::_AppendSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-773496"></a>

## HdSt_DependencySceneIndexPlugin::HdSt_DependencySceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dependencySceneIndexPlugin.h, строка 44 · prototype

```
HdSt_DependencySceneIndexPlugin::HdSt_DependencySceneIndexPlugin()
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается HdSt_DependencySceneIndexPlugin(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-773497"></a>

## HdSt_DependencySceneIndexPlugin::_AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dependencySceneIndexPlugin.h, строка 47 · prototype

```
HdSceneIndexBaseRefPtr HdSt_DependencySceneIndexPlugin::_AppendSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-773498"></a>

## HdStDispatchBuffer::HdStDispatchBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 79 · prototype

```
HDST_API HdStDispatchBuffer::HdStDispatchBuffer(HdStResourceRegistry * resourceRegistry,TfToken const & role,int count,unsigned int commandNumUints)
```

Реализация для этой записи пока не установлена.

<a id="sym-773499"></a>

## HdStDispatchBuffer::~HdStDispatchBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 86 · prototype

```
HDST_API HdStDispatchBuffer::~HdStDispatchBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-773500"></a>

## HdStDispatchBuffer::CopyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 90 · prototype

```
HDST_API void HdStDispatchBuffer::CopyData(std::vector<uint32_t> const & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-773501"></a>

## HdStDispatchBuffer::AddBufferResourceView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 94 · prototype

```
HDST_API void HdStDispatchBuffer::AddBufferResourceView(TfToken const & name,HdTupleType tupleType,int offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-773502"></a>

## HdStDispatchBuffer::GetCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 98 · function

```
int HdStDispatchBuffer::GetCount() const
```

AST · строки 98–98

```
98 Возвращает _count
```

<a id="sym-773503"></a>

## HdStDispatchBuffer::GetCommandNumUints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 101 · function

```
unsigned int HdStDispatchBuffer::GetCommandNumUints() const
```

AST · строки 101–101

```
101 Возвращает _commandNumUints
```

<a id="sym-773504"></a>

## HdStDispatchBuffer::GetBufferArrayRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 105 · function

```
HdStBufferArrayRangeSharedPtr HdStDispatchBuffer::GetBufferArrayRange() const
```

AST · строки 105–107

```
106 Возвращает _bar
```

<a id="sym-773505"></a>

## HdStDispatchBuffer::GetEntireResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 110 · function

```
HdStBufferResourceSharedPtr HdStDispatchBuffer::GetEntireResource() const
```

AST · строки 110–112

```
111 Возвращает _entireResource
```

<a id="sym-773506"></a>

## HdStDispatchBuffer::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 116 · prototype

```
HDST_API bool HdStDispatchBuffer::GarbageCollect()
```

Реализация для этой записи пока не установлена.

<a id="sym-773507"></a>

## HdStDispatchBuffer::Reallocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 118 · prototype

```
HDST_API void HdStDispatchBuffer::Reallocate(std::vector<HdBufferArrayRangeSharedPtr> const &,HdBufferArraySharedPtr const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-773508"></a>

## HdStDispatchBuffer::DebugDump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 123 · prototype

```
HDST_API void HdStDispatchBuffer::DebugDump(std::ostream & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773509"></a>

## HdStDispatchBuffer::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 128 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStDispatchBuffer::GetResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773510"></a>

## HdStDispatchBuffer::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 135 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStDispatchBuffer::GetResource(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-773511"></a>

## HdStDispatchBuffer::GetResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 138 · function

```
HdStBufferResourceNamedList const & HdStDispatchBuffer::GetResources() const
```

Границы Ctags · строки 138–138

```
138 Возвращает _resourceList
```

<a id="sym-773512"></a>

## HdStDispatchBuffer::_AddResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dispatchBuffer.h, строка 143 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStDispatchBuffer::_AddResource(TfToken const & name,HdTupleType tupleType,int offset,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-773513"></a>

## HdSt_DomeLightComputationGPU::HdSt_DomeLightComputationGPU

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 42 · prototype

```
HDST_API HdSt_DomeLightComputationGPU::HdSt_DomeLightComputationGPU(const TfToken & shaderToken,bool useCubemapAsSourceTexture,HdStSimpleLightingShaderPtr const & lightingShader,unsigned int computedCubeMapDim,unsigned int numLevels=1,unsigned int level=0,float roughness=-1.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-773514"></a>

## HdSt_DomeLightComputationGPU::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 61 · function

```
HDST_API void HdSt_DomeLightComputationGPU::GetBufferSpecs(HdBufferSpecVector * specs) const
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-773515"></a>

## HdSt_DomeLightComputationGPU::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 64 · prototype

```
HDST_API void HdSt_DomeLightComputationGPU::Execute(HdBufferArrayRangeSharedPtr const & range,HdResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773516"></a>

## HdSt_DomeLightComputationGPU::GetNumOutputElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 70 · function

```
int HdSt_DomeLightComputationGPU::GetNumOutputElements() const
```

AST · строки 70–70

```
70 Возвращает 0
```

<a id="sym-773517"></a>

## HdSt_DomeLightMipmapComputationGPU::HdSt_DomeLightMipmapComputationGPU

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 91 · prototype

```
HDST_API HdSt_DomeLightMipmapComputationGPU::HdSt_DomeLightMipmapComputationGPU(HdStSimpleLightingShaderPtr const & lightingShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-773518"></a>

## HdSt_DomeLightMipmapComputationGPU::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 96 · function

```
HDST_API void HdSt_DomeLightMipmapComputationGPU::GetBufferSpecs(HdBufferSpecVector * specs) const
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-773519"></a>

## HdSt_DomeLightMipmapComputationGPU::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 99 · prototype

```
HDST_API void HdSt_DomeLightMipmapComputationGPU::Execute(HdBufferArrayRangeSharedPtr const & range,HdResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773520"></a>

## HdSt_DomeLightMipmapComputationGPU::GetNumOutputElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 102 · function

```
int HdSt_DomeLightMipmapComputationGPU::GetNumOutputElements() const
```

AST · строки 102–102

```
102 Возвращает 0
```

<a id="sym-773521"></a>

## HdSt_ComputeDomeLightCubemapWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/domeLightComputations.h, строка 111 · prototype

```
HDST_API int HdSt_ComputeDomeLightCubemapWidth(const std::string & domeLightFilePath,const HgiTextureDesc & domelightTextureDesc,const unsigned int cubemapTargetMemoryMB)
```

Реализация для этой записи пока не установлена.

<a id="sym-773522"></a>

## HdStDrawItem::HdStDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 29 · prototype

```
HDST_API HdStDrawItem::HdStDrawItem(HdRprimSharedData const * sharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-773523"></a>

## HdStDrawItem::~HdStDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 32 · prototype

```
HDST_API HdStDrawItem::~HdStDrawItem()
```

Реализация для этой записи пока не установлена.

<a id="sym-773524"></a>

## HdStDrawItem::HasInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 35 · function

```
bool HdStDrawItem::HasInstancer() const
```

AST · строки 35–38

```
36 Вызывает TF_VERIFY(_GetSharedData()->instancerLevels != -1)
37 Возвращает (_GetSharedData()->instancerLevels > 0)
```

<a id="sym-773525"></a>

## HdStDrawItem::GetInstancePrimvarNumLevels

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 41 · function

```
int HdStDrawItem::GetInstancePrimvarNumLevels() const
```

AST · строки 41–44

```
42 Вызывает TF_VERIFY(_GetSharedData()->instancerLevels != -1)
43 Возвращает _GetSharedData()->instancerLevels
```

<a id="sym-773526"></a>

## HdStDrawItem::GetInstancePrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 58 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetInstancePrimvarRange(int level) const
```

AST · строки 58–61

```
59 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetInstancePrimvarIndex(level))
```

<a id="sym-773527"></a>

## HdStDrawItem::GetInstanceIndexRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 64 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetInstanceIndexRange() const
```

Границы Ctags · строки 64–67

```
65 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetInstanceIndexIndex())
```

<a id="sym-773528"></a>

## HdStDrawItem::GetConstantPrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 70 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetConstantPrimvarRange() const
```

Границы Ctags · строки 70–73

```
71 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetConstantPrimvarIndex())
```

<a id="sym-773529"></a>

## HdStDrawItem::GetElementPrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 76 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetElementPrimvarRange() const
```

Границы Ctags · строки 76–79

```
77 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetElementPrimvarIndex())
```

<a id="sym-773530"></a>

## HdStDrawItem::GetVertexPrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 82 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetVertexPrimvarRange() const
```

Границы Ctags · строки 82–85

```
83 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetVertexPrimvarIndex())
```

<a id="sym-773531"></a>

## HdStDrawItem::GetVaryingPrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 88 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetVaryingPrimvarRange() const
```

Границы Ctags · строки 88–91

```
89 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetVaryingPrimvarIndex())
```

<a id="sym-773532"></a>

## HdStDrawItem::GetFaceVaryingPrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 94 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetFaceVaryingPrimvarRange() const
```

Границы Ctags · строки 94–97

```
95 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetFaceVaryingPrimvarIndex())
```

<a id="sym-773533"></a>

## HdStDrawItem::GetTopologyRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 100 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetTopologyRange() const
```

Границы Ctags · строки 100–103

```
101 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetTopologyIndex())
```

<a id="sym-773534"></a>

## HdStDrawItem::GetTopologyVisibilityRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 106 · function

```
HdBufferArrayRangeSharedPtr const & HdStDrawItem::GetTopologyVisibilityRange() const
```

Границы Ctags · строки 106–109

```
107 Возвращает _GetSharedData()->barContainer.Get( _GetDrawingCoord().GetTopologyVisibilityIndex())
```

<a id="sym-773535"></a>

## HdStDrawItem::GetFvarTopologyToPrimvarVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 112 · function

```
TopologyToPrimvarVector const & HdStDrawItem::GetFvarTopologyToPrimvarVector() const
```

Границы Ctags · строки 112–114

```
113 Возвращает _GetSharedData()->fvarTopologyToPrimvarVector
```

<a id="sym-773536"></a>

## HdStDrawItem::SetGeometricShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 116 · function

```
void HdStDrawItem::SetGeometricShader(HdSt_GeometricShaderSharedPtr const & shader)
```

Выполняет присваивание _geometricShader из shader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–118

```
117 Записывает в _geometricShader значение shader
```

<a id="sym-773537"></a>

## HdStDrawItem::GetGeometricShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 120 · function

```
HdSt_GeometricShaderSharedPtr const & HdStDrawItem::GetGeometricShader() const
```

Границы Ctags · строки 120–122

```
121 Возвращает _geometricShader
```

<a id="sym-773538"></a>

## HdStDrawItem::GetMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 125 · function

```
HdSt_MaterialNetworkShaderSharedPtr const & HdStDrawItem::GetMaterialNetworkShader() const
```

AST · строки 125–127

```
126 Возвращает _materialNetworkShader
```

<a id="sym-773539"></a>

## HdStDrawItem::SetMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 129 · function

```
void HdStDrawItem::SetMaterialNetworkShader(HdSt_MaterialNetworkShaderSharedPtr const & shader)
```

Выполняет присваивание _materialNetworkShader из shader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в _materialNetworkShader значение shader
```

<a id="sym-773540"></a>

## HdStDrawItem::GetMaterialIsFinal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 134 · function

```
bool HdStDrawItem::GetMaterialIsFinal() const
```

AST · строки 134–136

```
135 Возвращает _materialIsFinal
```

<a id="sym-773541"></a>

## HdStDrawItem::SetMaterialIsFinal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 138 · function

```
void HdStDrawItem::SetMaterialIsFinal(bool isFinal)
```

Выполняет присваивание _materialIsFinal из isFinal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–140

```
139 Записывает в _materialIsFinal значение isFinal
```

<a id="sym-773542"></a>

## HdStDrawItem::IntersectsViewVolume

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 147 · prototype

```
HDST_API bool HdStDrawItem::IntersectsViewVolume(GfMatrix4d const & viewProjMatrix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773543"></a>

## HdStDrawItem::GetBufferArraysHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 155 · prototype

```
HDST_API size_t HdStDrawItem::GetBufferArraysHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773544"></a>

## HdStDrawItem::GetElementOffsetsHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItem.h, строка 162 · prototype

```
HDST_API size_t HdStDrawItem::GetElementOffsetsHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773545"></a>

## HdStDrawItemInstance::HdStDrawItemInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 34 · prototype

```
HDST_API HdStDrawItemInstance::HdStDrawItemInstance(HdStDrawItem const * drawItem)
```

Реализация для этой записи пока не установлена.

<a id="sym-773546"></a>

## HdStDrawItemInstance::~HdStDrawItemInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 36 · prototype

```
HDST_API HdStDrawItemInstance::~HdStDrawItemInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-773547"></a>

## HdStDrawItemInstance::SetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 40 · prototype

```
HDST_API void HdStDrawItemInstance::SetVisible(bool visible)
```

Реализация для этой записи пока не установлена.

<a id="sym-773548"></a>

## HdStDrawItemInstance::IsVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 43 · function

```
bool HdStDrawItemInstance::IsVisible() const
```

AST · строки 43–43

```
43 Возвращает _visible
```

<a id="sym-773549"></a>

## HdStDrawItemInstance::SetBatchIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 48 · prototype

```
HDST_API void HdStDrawItemInstance::SetBatchIndex(size_t batchIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-773550"></a>

## HdStDrawItemInstance::GetBatchIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 51 · function

```
size_t HdStDrawItemInstance::GetBatchIndex() const
```

AST · строки 51–51

```
51 Возвращает _batchIndex
```

<a id="sym-773551"></a>

## HdStDrawItemInstance::SetBatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 57 · prototype

```
void HdStDrawItemInstance::SetBatch(HdSt_DrawBatch * batch)
```

Комментарий исходника

```
Set the batch that will receive the DrawItemInstanceChanged
callback when visibility is updated. Setting batch to NULL
will disable this callback.
HDST_API
```

<a id="sym-773552"></a>

## HdStDrawItemInstance::GetDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 60 · function

```
HdStDrawItem const * HdStDrawItemInstance::GetDrawItem() const
```

AST · строки 60–60

```
60 Возвращает _drawItem
```

<a id="sym-773553"></a>

## HdStDrawItemInstance::HdStDrawItemInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawItemInstance.h, строка 63 · prototype

```
HdStDrawItemInstance::HdStDrawItemInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-773554"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 33 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdStDrawTargetTokens,HDST_API,HDST_DRAW_TARGET_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-773555"></a>

## HdStDrawTarget::HdStDrawTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 50 · prototype

```
HDST_API HdStDrawTarget::HdStDrawTarget(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773556"></a>

## HdStDrawTarget::~HdStDrawTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 52 · prototype

```
HDST_API HdStDrawTarget::~HdStDrawTarget()
```

Реализация для этой записи пока не установлена.

<a id="sym-773557"></a>

## HdStDrawTarget::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 77 · prototype

```
HDST_API void HdStDrawTarget::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773558"></a>

## HdStDrawTarget::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 85 · prototype

```
HDST_API HdDirtyBits HdStDrawTarget::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773559"></a>

## HdStDrawTarget::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 91 · function

```
bool HdStDrawTarget::IsEnabled() const
```

AST · строки 91–91

```
91 Возвращает _enabled
```

<a id="sym-773560"></a>

## HdStDrawTarget::GetDrawTargetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 92 · function

```
const HdStDrawTargetRenderPassState * HdStDrawTarget::GetDrawTargetRenderPassState() const
```

Применяет унарный оператор & к _drawTargetRenderPassState и возвращает результат.

AST · строки 92–95

```
94 Возвращает &_drawTargetRenderPassState
```

<a id="sym-773561"></a>

## HdStDrawTarget::GetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 99 · function

```
HDST_API HdRprimCollection const & HdStDrawTarget::GetCollection() const
```

Границы Ctags · строки 99–99

```
99 Возвращает _collection
```

<a id="sym-773562"></a>

## HdStDrawTarget::GetDrawTargets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 103 · prototype

```
HDST_API void HdStDrawTarget::GetDrawTargets(HdRenderIndex * renderIndex,HdStDrawTargetPtrVector * drawTargets)
```

Реализация для этой записи пока не установлена.

<a id="sym-773563"></a>

## HdStDrawTarget::GetResolution

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 110 · function

```
const GfVec2i & HdStDrawTarget::GetResolution() const
```

Границы Ctags · строки 110–112

```
111 Возвращает _resolution
```

<a id="sym-773564"></a>

## HdStDrawTarget::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 114 · prototype

```
void HdStDrawTarget::Finalize(HdRenderParam *)
```

Реализация для этой записи пока не установлена.

<a id="sym-773565"></a>

## HdStDrawTarget::HdStDrawTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 124 · prototype

```
HdStDrawTarget::HdStDrawTarget()
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773566"></a>

## HdStDrawTarget::HdStDrawTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 125 · prototype

```
HdStDrawTarget::HdStDrawTarget(const HdStDrawTarget &)
```

Явное объявление · строки 125–125

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773567"></a>

## HdStDrawTarget::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTarget.h, строка 126 · prototype

```
HdStDrawTarget & HdStDrawTarget::operator =(const HdStDrawTarget &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773568"></a>

## HdStDrawTargetRenderPassState::HdStDrawTargetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 36 · prototype

```
HDST_API HdStDrawTargetRenderPassState::HdStDrawTargetRenderPassState()
```

Реализация для этой записи пока не установлена.

<a id="sym-773569"></a>

## HdStDrawTargetRenderPassState::~HdStDrawTargetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 38 · prototype

```
HDST_API HdStDrawTargetRenderPassState::~HdStDrawTargetRenderPassState()
```

Реализация для этой записи пока не установлена.

<a id="sym-773570"></a>

## HdStDrawTargetRenderPassState::GetAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 40 · function

```
const HdRenderPassAovBindingVector & HdStDrawTargetRenderPassState::GetAovBindings() const
```

Границы Ctags · строки 40–42

```
41 Возвращает _aovBindings
```

<a id="sym-773571"></a>

## HdStDrawTargetRenderPassState::SetAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 45 · prototype

```
HDST_API void HdStDrawTargetRenderPassState::SetAovBindings(const HdRenderPassAovBindingVector & aovBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-773572"></a>

## HdStDrawTargetRenderPassState::SetDepthPriority

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 50 · prototype

```
HDST_API void HdStDrawTargetRenderPassState::SetDepthPriority(HdDepthPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-773573"></a>

## HdStDrawTargetRenderPassState::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 54 · prototype

```
HDST_API void HdStDrawTargetRenderPassState::SetCamera(const SdfPath & cameraId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773574"></a>

## HdStDrawTargetRenderPassState::SetRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 57 · prototype

```
HDST_API void HdStDrawTargetRenderPassState::SetRprimCollection(HdRprimCollection const & col)
```

Реализация для этой записи пока не установлена.

<a id="sym-773575"></a>

## HdStDrawTargetRenderPassState::GetDepthPriority

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 59 · function

```
HdDepthPriority HdStDrawTargetRenderPassState::GetDepthPriority() const
```

AST · строки 59–59

```
59 Возвращает _depthPriority
```

<a id="sym-773576"></a>

## HdStDrawTargetRenderPassState::GetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 63 · function

```
const SdfPath & HdStDrawTargetRenderPassState::GetCamera() const
```

Границы Ctags · строки 63–63

```
63 Возвращает _cameraId
```

<a id="sym-773577"></a>

## HdStDrawTargetRenderPassState::GetRprimCollectionVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 69 · function

```
unsigned int HdStDrawTargetRenderPassState::GetRprimCollectionVersion() const
```

AST · строки 69–72

```
71 Возвращает _rprimCollectionVersion
```

<a id="sym-773578"></a>

## HdStDrawTargetRenderPassState::GetRprimCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 75 · function

```
const HdRprimCollection & HdStDrawTargetRenderPassState::GetRprimCollection() const
```

Границы Ctags · строки 75–78

```
77 Возвращает _rprimCollection
```

<a id="sym-773579"></a>

## HdStDrawTargetRenderPassState::HdStDrawTargetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 89 · prototype

```
HdStDrawTargetRenderPassState::HdStDrawTargetRenderPassState(const HdStDrawTargetRenderPassState &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773580"></a>

## HdStDrawTargetRenderPassState::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/drawTargetRenderPassState.h, строка 90 · prototype

```
HdStDrawTargetRenderPassState & HdStDrawTargetRenderPassState::operator =(const HdStDrawTargetRenderPassState &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773581"></a>

## HdStDynamicCubemapTextureImplementation::Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureImplementation.h, строка 29 · prototype

```
void HdStDynamicCubemapTextureImplementation::Load(HdStDynamicCubemapTextureObject * textureObject)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773582"></a>

## HdStDynamicCubemapTextureImplementation::Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureImplementation.h, строка 33 · prototype

```
void HdStDynamicCubemapTextureImplementation::Commit(HdStDynamicCubemapTextureObject * textureObject)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773583"></a>

## HdStDynamicCubemapTextureImplementation::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureImplementation.h, строка 37 · prototype

```
bool HdStDynamicCubemapTextureImplementation::IsValid(const HdStDynamicCubemapTextureObject * textureObject)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773584"></a>

## HdStDynamicCubemapTextureObject::HdStDynamicCubemapTextureObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 41 · prototype

```
HDST_API HdStDynamicCubemapTextureObject::HdStDynamicCubemapTextureObject(const HdStTextureIdentifier & textureId,HdSt_TextureObjectRegistry * textureObjectRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773585"></a>

## HdStDynamicCubemapTextureObject::~HdStDynamicCubemapTextureObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 46 · prototype

```
HDST_API HdStDynamicCubemapTextureObject::~HdStDynamicCubemapTextureObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-773586"></a>

## HdStDynamicCubemapTextureObject::CreateTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 51 · function

```
void HdStDynamicCubemapTextureObject::CreateTexture(const HgiTextureDesc & desc)
```

Передаёт управление _CreateTexture с аргументами desc. Сам вызов записан как отдельная инструкция.

AST · строки 51–53

```
52 Вызывает _CreateTexture(desc)
```

<a id="sym-773587"></a>

## HdStDynamicCubemapTextureObject::GenerateMipmaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 57 · function

```
void HdStDynamicCubemapTextureObject::GenerateMipmaps()
```

Передаёт управление _GenerateMipmaps без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает _GenerateMipmaps()
```

<a id="sym-773588"></a>

## HdStDynamicCubemapTextureObject::DestroyTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 63 · function

```
void HdStDynamicCubemapTextureObject::DestroyTexture()
```

Передаёт управление _DestroyTexture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает _DestroyTexture()
```

<a id="sym-773589"></a>

## HdStDynamicCubemapTextureObject::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 71 · prototype

```
HDST_API bool HdStDynamicCubemapTextureObject::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773590"></a>

## HdStDynamicCubemapTextureObject::_Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 75 · prototype

```
HDST_API void HdStDynamicCubemapTextureObject::_Load()
```

Реализация для этой записи пока не установлена.

<a id="sym-773591"></a>

## HdStDynamicCubemapTextureObject::_Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 78 · prototype

```
HDST_API void HdStDynamicCubemapTextureObject::_Commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-773592"></a>

## HdStDynamicCubemapTextureObject::_GetImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicCubemapTextureObject.h, строка 81 · prototype

```
HdStDynamicCubemapTextureImplementation * HdStDynamicCubemapTextureObject::_GetImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773593"></a>

## HdStDynamicUvTextureImplementation::Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureImplementation.h, строка 29 · prototype

```
void HdStDynamicUvTextureImplementation::Load(HdStDynamicUvTextureObject * textureObject)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773594"></a>

## HdStDynamicUvTextureImplementation::Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureImplementation.h, строка 33 · prototype

```
void HdStDynamicUvTextureImplementation::Commit(HdStDynamicUvTextureObject * textureObject)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773595"></a>

## HdStDynamicUvTextureImplementation::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureImplementation.h, строка 37 · prototype

```
bool HdStDynamicUvTextureImplementation::IsValid(const HdStDynamicUvTextureObject * textureObject)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773596"></a>

## HdStDynamicUvTextureObject::HdStDynamicUvTextureObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 40 · prototype

```
HDST_API HdStDynamicUvTextureObject::HdStDynamicUvTextureObject(const HdStTextureIdentifier & textureId,HdSt_TextureObjectRegistry * textureObjectRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773597"></a>

## HdStDynamicUvTextureObject::~HdStDynamicUvTextureObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 45 · prototype

```
HDST_API HdStDynamicUvTextureObject::~HdStDynamicUvTextureObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-773598"></a>

## HdStDynamicUvTextureObject::CreateTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 50 · function

```
void HdStDynamicUvTextureObject::CreateTexture(const HgiTextureDesc & desc)
```

Передаёт управление _CreateTexture с аргументами desc. Сам вызов записан как отдельная инструкция.

AST · строки 50–52

```
51 Вызывает _CreateTexture(desc)
```

<a id="sym-773599"></a>

## HdStDynamicUvTextureObject::GenerateMipmaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 56 · function

```
void HdStDynamicUvTextureObject::GenerateMipmaps()
```

Передаёт управление _GenerateMipmaps без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает _GenerateMipmaps()
```

<a id="sym-773600"></a>

## HdStDynamicUvTextureObject::DestroyTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 62 · function

```
void HdStDynamicUvTextureObject::DestroyTexture()
```

Передаёт управление _DestroyTexture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает _DestroyTexture()
```

<a id="sym-773601"></a>

## HdStDynamicUvTextureObject::SetWrapParameters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 71 · function

```
void HdStDynamicUvTextureObject::SetWrapParameters(const std::pair<HdWrap,HdWrap> & wrapParameters)
```

Передаёт управление _SetWrapParameters с аргументами wrapParameters. Сам вызов записан как отдельная инструкция.

AST · строки 71–73

```
72 Вызывает _SetWrapParameters(wrapParameters)
```

<a id="sym-773602"></a>

## HdStDynamicUvTextureObject::SetCpuData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 82 · function

```
void HdStDynamicUvTextureObject::SetCpuData(std::unique_ptr<HdStTextureCpuData> && cpuData)
```

AST · строки 82–84

```
83 Вызывает _SetCpuData(std::move(cpuData))
```

<a id="sym-773603"></a>

## HdStDynamicUvTextureObject::GetCpuData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 90 · function

```
HdStTextureCpuData * HdStDynamicUvTextureObject::GetCpuData() const
```

Возвращает результат _GetCpuData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает _GetCpuData()
```

<a id="sym-773604"></a>

## HdStDynamicUvTextureObject::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 98 · prototype

```
HDST_API bool HdStDynamicUvTextureObject::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773605"></a>

## HdStDynamicUvTextureObject::_Load

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 102 · prototype

```
HDST_API void HdStDynamicUvTextureObject::_Load()
```

Реализация для этой записи пока не установлена.

<a id="sym-773606"></a>

## HdStDynamicUvTextureObject::_Commit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 105 · prototype

```
HDST_API void HdStDynamicUvTextureObject::_Commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-773607"></a>

## HdStDynamicUvTextureObject::_GetImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/dynamicUvTextureObject.h, строка 108 · prototype

```
HdStDynamicUvTextureImplementation * HdStDynamicUvTextureObject::_GetImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773608"></a>

## HdStExtCompCpuComputation::HdStExtCompCpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 65 · prototype

```
HdStExtCompCpuComputation::HdStExtCompCpuComputation(const SdfPath & id,const HdSt_ExtCompInputSourceSharedPtrVector & inputs,const TfTokenVector & outputs,int numElements,HdSceneDelegate * sceneDelegate)
```

Комментарий исходника

```
Constructs a new Cpu ExtComputation source.
inputs provides a list of buffer sources that this computation
requires.
outputs is a list of outputs by names that the computation produces.

Num elements specifies the number of elements in the output.

sceneDelegate and id are used to callback to the scene delegate
in order to invoke computation processing.
```

<a id="sym-773609"></a>

## HdStExtCompCpuComputation::~HdStExtCompCpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 73 · prototype

```
HDST_API HdStExtCompCpuComputation::~HdStExtCompCpuComputation()
```

Реализация для этой записи пока не установлена.

<a id="sym-773610"></a>

## HdStExtCompCpuComputation::CreateComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 79 · prototype

```
HDST_API HdStExtCompCpuComputationSharedPtr HdStExtCompCpuComputation::CreateComputation(HdSceneDelegate * sceneDelegate,const HdExtComputation & computation,HdBufferSourceSharedPtrVector * computationSources)
```

Реализация для этой записи пока не установлена.

<a id="sym-773611"></a>

## HdStExtCompCpuComputation::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 85 · prototype

```
HDST_API TfToken const & HdStExtCompCpuComputation::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773612"></a>

## HdStExtCompCpuComputation::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 90 · prototype

```
HDST_API bool HdStExtCompCpuComputation::Resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-773613"></a>

## HdStExtCompCpuComputation::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 93 · prototype

```
HDST_API size_t HdStExtCompCpuComputation::GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773614"></a>

## HdStExtCompCpuComputation::GetOutputIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 98 · prototype

```
HDST_API size_t HdStExtCompCpuComputation::GetOutputIndex(const TfToken & outputName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773615"></a>

## HdStExtCompCpuComputation::GetOutputByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 103 · prototype

```
HDST_API const VtValue & HdStExtCompCpuComputation::GetOutputByIndex(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773616"></a>

## HdStExtCompCpuComputation::_CheckValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 108 · prototype

```
HDST_API bool HdStExtCompCpuComputation::_CheckValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773617"></a>

## HdStExtCompCpuComputation::HdStExtCompCpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 119 · prototype

```
HdStExtCompCpuComputation::HdStExtCompCpuComputation()
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773618"></a>

## HdStExtCompCpuComputation::HdStExtCompCpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 120 · prototype

```
HdStExtCompCpuComputation::HdStExtCompCpuComputation(const HdStExtCompCpuComputation &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773619"></a>

## HdStExtCompCpuComputation::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompCpuComputation.h, строка 122 · prototype

```
HdStExtCompCpuComputation & HdStExtCompCpuComputation::operator =(const HdStExtCompCpuComputation &)
```

Явное объявление · строки 122–122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773620"></a>

## HdStExtCompGpuComputation::HdStExtCompGpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 78 · prototype

```
HdStExtCompGpuComputation::HdStExtCompGpuComputation(SdfPath const & id,HdStExtCompGpuComputationResourceSharedPtr const & resource,HdExtComputationPrimvarDescriptorVector const & compPrimvars,int dispatchCount,int elementCount)
```

Комментарий исходника

```
Constructs a new GPU ExtComputation computation.
resource provides the set of input data and kernel to execute this
computation.
compPrimvars identifies the primvar data being computed

dispatchCount specifies the number of kernel invocations to execute.
elementCount specifies the number of elements to allocate for output.
```

<a id="sym-773621"></a>

## HdStExtCompGpuComputation::CreateGpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 101 · prototype

```
HDST_API HdStExtCompGpuComputationSharedPtr HdStExtCompGpuComputation::CreateGpuComputation(HdSceneDelegate * sceneDelegate,HdExtComputation const * sourceComp,HdExtComputationPrimvarDescriptorVector const & compPrimvars)
```

Реализация для этой записи пока не установлена.

<a id="sym-773622"></a>

## HdStExtCompGpuComputation::~HdStExtCompGpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 107 · prototype

```
HDST_API HdStExtCompGpuComputation::~HdStExtCompGpuComputation()
```

Реализация для этой записи пока не установлена.

<a id="sym-773623"></a>

## HdStExtCompGpuComputation::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 114 · prototype

```
HDST_API void HdStExtCompGpuComputation::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773624"></a>

## HdStExtCompGpuComputation::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 125 · prototype

```
HDST_API void HdStExtCompGpuComputation::Execute(HdBufferArrayRangeSharedPtr const & range,HdResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773625"></a>

## HdStExtCompGpuComputation::GetDispatchCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 133 · prototype

```
HDST_API int HdStExtCompGpuComputation::GetDispatchCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773626"></a>

## HdStExtCompGpuComputation::GetNumOutputElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 140 · prototype

```
HDST_API int HdStExtCompGpuComputation::GetNumOutputElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773627"></a>

## HdStExtCompGpuComputation::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 144 · prototype

```
HDST_API HdStExtCompGpuComputationResourceSharedPtr const & HdStExtCompGpuComputation::GetResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773628"></a>

## HdStExtCompGpuComputation::HdStExtCompGpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 153 · prototype

```
HdStExtCompGpuComputation::HdStExtCompGpuComputation()
```

Явное объявление · строки 153–153

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773629"></a>

## HdStExtCompGpuComputation::HdStExtCompGpuComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 154 · prototype

```
HdStExtCompGpuComputation::HdStExtCompGpuComputation(const HdStExtCompGpuComputation &)
```

Явное объявление · строки 154–154

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773630"></a>

## HdStExtCompGpuComputation::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 156 · prototype

```
HdStExtCompGpuComputation & HdStExtCompGpuComputation::operator =(const HdStExtCompGpuComputation &)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773631"></a>

## HdSt_GetExtComputationPrimvarsComputations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputation.h, строка 186 · prototype

```
HDST_API void HdSt_GetExtComputationPrimvarsComputations(const SdfPath & id,HdSceneDelegate * sceneDelegate,HdExtComputationPrimvarDescriptorVector const & allCompPrimvars,HdDirtyBits dirtyBits,HdBufferSourceSharedPtrVector * sources,HdBufferSourceSharedPtrVector * reserveOnlySources,HdBufferSourceSharedPtrVector * separateComputationSources,HdStComputationComputeQueuePairVector * computations)
```

Реализация для этой записи пока не установлена.

<a id="sym-773632"></a>

## HdStExtCompGpuComputationResource::HdStExtCompGpuComputationResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 56 · prototype

```
HdStExtCompGpuComputationResource::HdStExtCompGpuComputationResource(HdBufferSpecVector const & outputBufferSpecs,HdSt_ExtCompComputeShaderSharedPtr const & kernel,HdBufferArrayRangeSharedPtrVector const & inputs,HdStResourceRegistrySharedPtr const & registry)
```

Комментарий исходника

```
Creates a GPU computation resource that can bind resources matching
the layout of the compute kernel.
The registry passed is the registry that the kernel program will
be shared amongst. De-duplication of the compiled and linked program
for runtime execution happens on a per-registry basis.

Memory for the input computation buffers must be provided
This must be done prior to a HdResourceRegistry::Commit in
which the computation has been added.
Note that the Resource allocates no memory on its own and can be
speculatively created and later de-duplicated, or discarded,
without wasting resources.

\param[in] outputBufferSpecs the buffer specs that the computation is
expecting to output.
\param[in] kernel the compute kernel source to run as the computation.
\param[in] registry the registry that the internal computation
will cache and de-duplicate its compute shader instance with.
```

<a id="sym-773633"></a>

## HdStExtCompGpuComputationResource::~HdStExtCompGpuComputationResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 63 · prototype

```
HdStExtCompGpuComputationResource::~HdStExtCompGpuComputationResource()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-773634"></a>

## HdStExtCompGpuComputationResource::GetInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 67 · function

```
HdBufferArrayRangeSharedPtrVector const & HdStExtCompGpuComputationResource::GetInputs() const
```

Границы Ctags · строки 67–69

```
68 Возвращает _inputs
```

<a id="sym-773635"></a>

## HdStExtCompGpuComputationResource::GetProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 75 · function

```
HdStGLSLProgramSharedPtr const & HdStExtCompGpuComputationResource::GetProgram()
```

Границы Ctags · строки 75–80

```
76 Если (!_computeProgram)
77   Вызывает _Resolve()
79 Возвращает _computeProgram
```

<a id="sym-773636"></a>

## HdStExtCompGpuComputationResource::GetResourceBinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 85 · function

```
HdSt_ResourceBinder const & HdStExtCompGpuComputationResource::GetResourceBinder()
```

Границы Ctags · строки 85–90

```
86 Если (!_computeProgram)
87   Вызывает _Resolve()
89 Возвращает _resourceBinder
```

<a id="sym-773637"></a>

## HdStExtCompGpuComputationResource::_Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 96 · prototype

```
bool HdStExtCompGpuComputationResource::_Resolve()
```

Комментарий исходника

```
Resolve the resource bindings and program for use by a computation.
The compute program is resolved and linked against the input and output
resource bindings and the kernel source in this step.
```

<a id="sym-773638"></a>

## HdStExtCompGpuComputationResource::HdStExtCompGpuComputationResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 107 · prototype

```
HdStExtCompGpuComputationResource::HdStExtCompGpuComputationResource()
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773639"></a>

## HdStExtCompGpuComputationResource::HdStExtCompGpuComputationResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 108 · prototype

```
HdStExtCompGpuComputationResource::HdStExtCompGpuComputationResource(const HdStExtCompGpuComputationResource &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773640"></a>

## HdStExtCompGpuComputationResource::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuComputationResource.h, строка 110 · prototype

```
HdStExtCompGpuComputationResource & HdStExtCompGpuComputationResource::operator =(const HdStExtCompGpuComputationResource &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773641"></a>

## HdStExtCompGpuPrimvarBufferSource::HdStExtCompGpuPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 26 · prototype

```
HdStExtCompGpuPrimvarBufferSource::HdStExtCompGpuPrimvarBufferSource(TfToken const & name,HdTupleType const & valueType,int numElements,SdfPath const & compId)
```

Вхождение вызова · строки 26–29

```
26 В теле другой функции вызывается HdStExtCompGpuPrimvarBufferSource(TfToken const & name, HdTupleType const & valueType, int numElements, SdfPath const& compId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-773642"></a>

## HdStExtCompGpuPrimvarBufferSource::~HdStExtCompGpuPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 32 · prototype

```
HDST_API HdStExtCompGpuPrimvarBufferSource::~HdStExtCompGpuPrimvarBufferSource()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-773643"></a>

## HdStExtCompGpuPrimvarBufferSource::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 35 · prototype

```
HDST_API size_t HdStExtCompGpuPrimvarBufferSource::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773644"></a>

## HdStExtCompGpuPrimvarBufferSource::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 38 · prototype

```
HDST_API bool HdStExtCompGpuPrimvarBufferSource::Resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-773645"></a>

## HdStExtCompGpuPrimvarBufferSource::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 41 · prototype

```
HDST_API TfToken const & HdStExtCompGpuPrimvarBufferSource::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773646"></a>

## HdStExtCompGpuPrimvarBufferSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 44 · prototype

```
HDST_API size_t HdStExtCompGpuPrimvarBufferSource::GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773647"></a>

## HdStExtCompGpuPrimvarBufferSource::GetTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 47 · prototype

```
HDST_API HdTupleType HdStExtCompGpuPrimvarBufferSource::GetTupleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773648"></a>

## HdStExtCompGpuPrimvarBufferSource::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 50 · prototype

```
HDST_API void HdStExtCompGpuPrimvarBufferSource::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773649"></a>

## HdStExtCompGpuPrimvarBufferSource::_CheckValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 53 · prototype

```
bool HdStExtCompGpuPrimvarBufferSource::_CheckValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773650"></a>

## HdStExtCompGpuPrimvarBufferSource::HdStExtCompGpuPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 61 · prototype

```
HdStExtCompGpuPrimvarBufferSource::HdStExtCompGpuPrimvarBufferSource()
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773651"></a>

## HdStExtCompGpuPrimvarBufferSource::HdStExtCompGpuPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 62 · prototype

```
HdStExtCompGpuPrimvarBufferSource::HdStExtCompGpuPrimvarBufferSource(const HdStExtCompGpuPrimvarBufferSource &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773652"></a>

## HdStExtCompGpuPrimvarBufferSource::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompGpuPrimvarBufferSource.h, строка 64 · prototype

```
HdStExtCompGpuPrimvarBufferSource & HdStExtCompGpuPrimvarBufferSource::operator =(const HdStExtCompGpuPrimvarBufferSource &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773653"></a>

## HdStExtCompPrimvarBufferSource::HdStExtCompPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 39 · prototype

```
HDST_API HdStExtCompPrimvarBufferSource::HdStExtCompPrimvarBufferSource(const TfToken & primvarName,const HdStExtCompCpuComputationSharedPtr & source,const TfToken & sourceOutputName,const HdTupleType & valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773654"></a>

## HdStExtCompPrimvarBufferSource::~HdStExtCompPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 46 · prototype

```
HDST_API HdStExtCompPrimvarBufferSource::~HdStExtCompPrimvarBufferSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-773655"></a>

## HdStExtCompPrimvarBufferSource::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 50 · prototype

```
HDST_API TfToken const & HdStExtCompPrimvarBufferSource::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773656"></a>

## HdStExtCompPrimvarBufferSource::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 54 · prototype

```
HDST_API void HdStExtCompPrimvarBufferSource::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773657"></a>

## HdStExtCompPrimvarBufferSource::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 58 · prototype

```
HDST_API size_t HdStExtCompPrimvarBufferSource::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773658"></a>

## HdStExtCompPrimvarBufferSource::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 62 · prototype

```
HDST_API bool HdStExtCompPrimvarBufferSource::Resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-773659"></a>

## HdStExtCompPrimvarBufferSource::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 66 · prototype

```
HDST_API void const * HdStExtCompPrimvarBufferSource::GetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773660"></a>

## HdStExtCompPrimvarBufferSource::GetTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 70 · prototype

```
HDST_API HdTupleType HdStExtCompPrimvarBufferSource::GetTupleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773661"></a>

## HdStExtCompPrimvarBufferSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 74 · prototype

```
HDST_API size_t HdStExtCompPrimvarBufferSource::GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773662"></a>

## HdStExtCompPrimvarBufferSource::_CheckValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 79 · prototype

```
HDST_API bool HdStExtCompPrimvarBufferSource::_CheckValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773663"></a>

## HdStExtCompPrimvarBufferSource::HdStExtCompPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 93 · prototype

```
HdStExtCompPrimvarBufferSource::HdStExtCompPrimvarBufferSource()
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773664"></a>

## HdStExtCompPrimvarBufferSource::HdStExtCompPrimvarBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 94 · prototype

```
HdStExtCompPrimvarBufferSource::HdStExtCompPrimvarBufferSource(const HdStExtCompPrimvarBufferSource &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773665"></a>

## HdStExtCompPrimvarBufferSource::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extCompPrimvarBufferSource.h, строка 96 · prototype

```
HdStExtCompPrimvarBufferSource & HdStExtCompPrimvarBufferSource::operator =(const HdStExtCompPrimvarBufferSource &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773666"></a>

## HdStExtComputation::HdStExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 32 · prototype

```
HDST_API HdStExtComputation::HdStExtComputation(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773667"></a>

## HdStExtComputation::~HdStExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 35 · prototype

```
HDST_API HdStExtComputation::~HdStExtComputation()
```

Реализация для этой записи пока не установлена.

<a id="sym-773668"></a>

## HdStExtComputation::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 38 · prototype

```
HDST_API void HdStExtComputation::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773669"></a>

## HdStExtComputation::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 43 · prototype

```
HDST_API void HdStExtComputation::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773670"></a>

## HdStExtComputation::GetInputRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 46 · function

```
HDST_API HdBufferArrayRangeSharedPtr const & HdStExtComputation::GetInputRange() const
```

Границы Ctags · строки 46–48

```
47 Возвращает _inputRange
```

<a id="sym-773671"></a>

## HdStExtComputation::HdStExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 52 · prototype

```
HdStExtComputation::HdStExtComputation()
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773672"></a>

## HdStExtComputation::HdStExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 53 · prototype

```
HdStExtComputation::HdStExtComputation(const HdStExtComputation &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773673"></a>

## HdStExtComputation::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/extComputation.h, строка 54 · prototype

```
HdStExtComputation & HdStExtComputation::operator =(const HdStExtComputation &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773674"></a>

## HdSt_FallbackLightingShader::HdSt_FallbackLightingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 28 · prototype

```
HDST_API HdSt_FallbackLightingShader::HdSt_FallbackLightingShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773675"></a>

## HdSt_FallbackLightingShader::~HdSt_FallbackLightingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 30 · prototype

```
HDST_API HdSt_FallbackLightingShader::~HdSt_FallbackLightingShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773676"></a>

## HdSt_FallbackLightingShader::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 34 · prototype

```
HDST_API ID HdSt_FallbackLightingShader::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773677"></a>

## HdSt_FallbackLightingShader::GetSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 36 · prototype

```
HDST_API std::string HdSt_FallbackLightingShader::GetSource(TfToken const & shaderStageKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773678"></a>

## HdSt_FallbackLightingShader::BindResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 38 · prototype

```
HDST_API void HdSt_FallbackLightingShader::BindResources(int program,HdSt_ResourceBinder const & binder)
```

Реализация для этой записи пока не установлена.

<a id="sym-773679"></a>

## HdSt_FallbackLightingShader::UnbindResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 41 · prototype

```
HDST_API void HdSt_FallbackLightingShader::UnbindResources(int program,HdSt_ResourceBinder const & binder)
```

Реализация для этой записи пока не установлена.

<a id="sym-773680"></a>

## HdSt_FallbackLightingShader::AddBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 44 · prototype

```
HDST_API void HdSt_FallbackLightingShader::AddBindings(HdStBindingRequestVector * customBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-773681"></a>

## HdSt_FallbackLightingShader::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fallbackLightingShader.h, строка 48 · prototype

```
HDST_API void HdSt_FallbackLightingShader::SetCamera(GfMatrix4d const & worldToViewMatrix,GfMatrix4d const & projectionMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-773682"></a>

## HdStField::HdStField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 26 · prototype

```
HDST_API HdStField::HdStField(SdfPath const & id,TfToken const & fieldType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773683"></a>

## HdStField::~HdStField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 28 · prototype

```
HDST_API HdStField::~HdStField()
```

Реализация для этой записи пока не установлена.

<a id="sym-773684"></a>

## HdStField::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 32 · prototype

```
HDST_API void HdStField::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773685"></a>

## HdStField::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 37 · prototype

```
HDST_API HdDirtyBits HdStField::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773686"></a>

## HdStField::GetTextureIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 41 · function

```
HDST_API HdStTextureIdentifier const & HdStField::GetTextureIdentifier() const
```

Границы Ctags · строки 41–43

```
42 Возвращает _textureId
```

<a id="sym-773687"></a>

## HdStField::GetTextureMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 46 · function

```
size_t HdStField::GetTextureMemory() const
```

AST · строки 46–46

```
46 Возвращает _textureMemory
```

<a id="sym-773688"></a>

## HdStField::GetSupportedBprimTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 50 · prototype

```
HDST_API const TfTokenVector & HdStField::GetSupportedBprimTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-773689"></a>

## HdStField::IsSupportedBprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/field.h, строка 54 · prototype

```
HDST_API bool HdStField::IsSupportedBprimType(const TfToken & bprimType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773690"></a>

## HdStOpenVDBAssetSubtextureIdentifier::HdStOpenVDBAssetSubtextureIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 28 · prototype

```
HDST_API HdStOpenVDBAssetSubtextureIdentifier::HdStOpenVDBAssetSubtextureIdentifier(TfToken const & fieldName,int fieldIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-773691"></a>

## HdStOpenVDBAssetSubtextureIdentifier::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 33 · prototype

```
HDST_API std::unique_ptr<HdStSubtextureIdentifier> HdStOpenVDBAssetSubtextureIdentifier::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773692"></a>

## HdStOpenVDBAssetSubtextureIdentifier::~HdStOpenVDBAssetSubtextureIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 36 · prototype

```
HDST_API HdStOpenVDBAssetSubtextureIdentifier::~HdStOpenVDBAssetSubtextureIdentifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-773693"></a>

## HdStOpenVDBAssetSubtextureIdentifier::_Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 40 · prototype

```
HDST_API ID HdStOpenVDBAssetSubtextureIdentifier::_Hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773694"></a>

## HdStField3DAssetSubtextureIdentifier::HdStField3DAssetSubtextureIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 63 · prototype

```
HDST_API HdStField3DAssetSubtextureIdentifier::HdStField3DAssetSubtextureIdentifier(TfToken const & fieldName,int fieldIndex,TfToken const & fieldPurpose)
```

Реализация для этой записи пока не установлена.

<a id="sym-773695"></a>

## HdStField3DAssetSubtextureIdentifier::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 69 · prototype

```
HDST_API std::unique_ptr<HdStSubtextureIdentifier> HdStField3DAssetSubtextureIdentifier::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773696"></a>

## HdStField3DAssetSubtextureIdentifier::GetFieldPurpose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 72 · function

```
HDST_API TfToken const & HdStField3DAssetSubtextureIdentifier::GetFieldPurpose() const
```

Границы Ctags · строки 72–72

```
72 Возвращает _fieldPurpose
```

<a id="sym-773697"></a>

## HdStField3DAssetSubtextureIdentifier::~HdStField3DAssetSubtextureIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 75 · prototype

```
HDST_API HdStField3DAssetSubtextureIdentifier::~HdStField3DAssetSubtextureIdentifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-773698"></a>

## HdStField3DAssetSubtextureIdentifier::_Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/fieldSubtextureIdentifier.h, строка 79 · prototype

```
HDST_API ID HdStField3DAssetSubtextureIdentifier::_Hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773699"></a>

## HdSt_FlatNormalsComputationCPU::HdSt_FlatNormalsComputationCPU

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 30 · prototype

```
HDST_API HdSt_FlatNormalsComputationCPU::HdSt_FlatNormalsComputationCPU(HdMeshTopology const * topology,HdBufferSourceSharedPtr const & points,TfToken const & dstName,bool packed)
```

Реализация для этой записи пока не установлена.

<a id="sym-773700"></a>

## HdSt_FlatNormalsComputationCPU::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 37 · prototype

```
HDST_API void HdSt_FlatNormalsComputationCPU::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773701"></a>

## HdSt_FlatNormalsComputationCPU::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 40 · prototype

```
HDST_API bool HdSt_FlatNormalsComputationCPU::Resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-773702"></a>

## HdSt_FlatNormalsComputationCPU::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 43 · prototype

```
HDST_API TfToken const & HdSt_FlatNormalsComputationCPU::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773703"></a>

## HdSt_FlatNormalsComputationCPU::_CheckValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 47 · prototype

```
HDST_API bool HdSt_FlatNormalsComputationCPU::_CheckValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773704"></a>

## HdSt_FlatNormalsComputationGPU::HdSt_FlatNormalsComputationGPU

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 64 · prototype

```
HDST_API HdSt_FlatNormalsComputationGPU::HdSt_FlatNormalsComputationGPU(HdBufferArrayRangeSharedPtr const & topologyRange,HdBufferArrayRangeSharedPtr const & vertexRange,int numFaces,TfToken const & srcName,TfToken const & dstName,HdType srcDataType,bool packed)
```

Реализация для этой записи пока не установлена.

<a id="sym-773705"></a>

## HdSt_FlatNormalsComputationGPU::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 74 · prototype

```
HDST_API void HdSt_FlatNormalsComputationGPU::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773706"></a>

## HdSt_FlatNormalsComputationGPU::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 77 · prototype

```
HDST_API void HdSt_FlatNormalsComputationGPU::Execute(HdBufferArrayRangeSharedPtr const & range,HdResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773707"></a>

## HdSt_FlatNormalsComputationGPU::GetNumOutputElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/flatNormals.h, строка 80 · prototype

```
int HdSt_FlatNormalsComputationGPU::GetNumOutputElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773708"></a>

## HdSt_GeometricShader::IsPrimTypePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 64 · function

```
bool HdSt_GeometricShader::IsPrimTypePoints(PrimitiveType primType)
```

Результат определяет оператор == для левого операнда primType и правого операнда PrimitiveType::PRIM_POINTS.

AST · строки 64–66

```
65 Возвращает primType == PrimitiveType::PRIM_POINTS
```

<a id="sym-773709"></a>

## HdSt_GeometricShader::IsPrimTypeBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 68 · function

```
bool HdSt_GeometricShader::IsPrimTypeBasisCurves(PrimitiveType primType)
```

AST · строки 68–72

```
69 Возвращает (primType == PrimitiveType::PRIM_BASIS_CURVES_LINES || primType == PrimitiveType::PRIM_BASIS_CURVES_CUBIC_PATCHES || primType == PrimitiveType::PRIM_BASIS_CURVES_LINEAR_PATCHES)
```

<a id="sym-773710"></a>

## HdSt_GeometricShader::IsPrimTypeMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 74 · function

```
bool HdSt_GeometricShader::IsPrimTypeMesh(PrimitiveType primType)
```

AST · строки 74–83

```
75 Возвращает (primType == PrimitiveType::PRIM_MESH_COARSE_TRIANGLES || primType == PrimitiveType::PRIM_MESH_REFINED_TRIANGLES || primType == PrimitiveType::PRIM_MESH_COARSE_QUADS || primType == PrimitiveType::PRIM_MESH_REFINED_QUADS || primType == PrimitiveType::PRIM_MESH_COARSE_TRIQUADS || primType == PrimitiveType::PRIM_MESH_REFINED_TRIQUADS || primType == PrimitiveType::PRIM_MESH_BSPLINE || primType == PrimitiveType::PRIM_MESH_BOXSPLINETRIANGLE)
```

<a id="sym-773711"></a>

## HdSt_GeometricShader::IsPrimTypeTriangles

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 85 · function

```
bool HdSt_GeometricShader::IsPrimTypeTriangles(PrimitiveType primType)
```

AST · строки 85–89

```
86 Возвращает (primType == PrimitiveType::PRIM_MESH_COARSE_TRIANGLES || primType == PrimitiveType::PRIM_MESH_REFINED_TRIANGLES || primType == PrimitiveType::PRIM_VOLUME)
```

<a id="sym-773712"></a>

## HdSt_GeometricShader::IsPrimTypeQuads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 91 · function

```
bool HdSt_GeometricShader::IsPrimTypeQuads(PrimitiveType primType)
```

AST · строки 91–94

```
92 Возвращает (primType == PrimitiveType::PRIM_MESH_COARSE_QUADS || primType == PrimitiveType::PRIM_MESH_REFINED_QUADS)
```

<a id="sym-773713"></a>

## HdSt_GeometricShader::IsPrimTypeTriQuads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 96 · function

```
bool HdSt_GeometricShader::IsPrimTypeTriQuads(PrimitiveType primType)
```

AST · строки 96–99

```
97 Возвращает (primType == PrimitiveType::PRIM_MESH_COARSE_TRIQUADS || primType == PrimitiveType::PRIM_MESH_REFINED_TRIQUADS)
```

<a id="sym-773714"></a>

## HdSt_GeometricShader::IsPrimTypeRefinedMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 101 · function

```
bool HdSt_GeometricShader::IsPrimTypeRefinedMesh(PrimitiveType primType)
```

AST · строки 101–107

```
102 Возвращает (primType == PrimitiveType::PRIM_MESH_REFINED_TRIANGLES || primType == PrimitiveType::PRIM_MESH_REFINED_QUADS || primType == PrimitiveType::PRIM_MESH_REFINED_TRIQUADS || primType == PrimitiveType::PRIM_MESH_BSPLINE || primType == PrimitiveType::PRIM_MESH_BOXSPLINETRIANGLE)
```

<a id="sym-773715"></a>

## HdSt_GeometricShader::IsPrimTypePatches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 109 · function

```
bool HdSt_GeometricShader::IsPrimTypePatches(PrimitiveType primType)
```

AST · строки 109–114

```
110 Возвращает primType == PrimitiveType::PRIM_MESH_BSPLINE || primType == PrimitiveType::PRIM_MESH_BOXSPLINETRIANGLE || primType == PrimitiveType::PRIM_BASIS_CURVES_CUBIC_PATCHES || primType == PrimitiveType::PRIM_BASIS_CURVES_LINEAR_PATCHES
```

<a id="sym-773716"></a>

## HdSt_GeometricShader::IsPrimTypeCompute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 116 · function

```
bool HdSt_GeometricShader::IsPrimTypeCompute(PrimitiveType primType)
```

Результат определяет оператор == для левого операнда primType и правого операнда PrimitiveType::PRIM_COMPUTE.

AST · строки 116–118

```
117 Возвращает primType == PrimitiveType::PRIM_COMPUTE
```

<a id="sym-773717"></a>

## HdSt_GeometricShader::HdSt_GeometricShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 132 · prototype

```
HDST_API HdSt_GeometricShader::HdSt_GeometricShader(std::string const & glslfxString,PrimitiveType primType,HdCullStyle cullStyle,bool useHardwareFaceCulling,bool hasMirroredTransform,bool doubleSided,bool useMetalTessellation,HdPolygonMode polygonMode,bool cullingPass,FvarPatchType fvarPatchType,SdfPath const & debugId=SdfPath (),float lineWidth=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-773718"></a>

## HdSt_GeometricShader::~HdSt_GeometricShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 146 · prototype

```
HDST_API HdSt_GeometricShader::~HdSt_GeometricShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773719"></a>

## HdSt_GeometricShader::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 150 · prototype

```
HDST_API ID HdSt_GeometricShader::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773720"></a>

## HdSt_GeometricShader::GetSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 152 · prototype

```
HDST_API std::string HdSt_GeometricShader::GetSource(TfToken const & shaderStageKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773721"></a>

## HdSt_GeometricShader::BindResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 154 · prototype

```
HDST_API void HdSt_GeometricShader::BindResources(int program,HdSt_ResourceBinder const & binder)
```

Реализация для этой записи пока не установлена.

<a id="sym-773722"></a>

## HdSt_GeometricShader::UnbindResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 158 · prototype

```
HDST_API void HdSt_GeometricShader::UnbindResources(int program,HdSt_ResourceBinder const & binder)
```

Реализация для этой записи пока не установлена.

<a id="sym-773723"></a>

## HdSt_GeometricShader::AddBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 161 · prototype

```
HDST_API void HdSt_GeometricShader::AddBindings(HdStBindingRequestVector * customBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-773724"></a>

## HdSt_GeometricShader::IsFrustumCullingPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 164 · function

```
bool HdSt_GeometricShader::IsFrustumCullingPass() const
```

AST · строки 164–166

```
165 Возвращает _frustumCullingPass
```

<a id="sym-773725"></a>

## HdSt_GeometricShader::GetPrimitiveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 168 · function

```
PrimitiveType HdSt_GeometricShader::GetPrimitiveType() const
```

AST · строки 168–170

```
169 Возвращает _primType
```

<a id="sym-773726"></a>

## HdSt_GeometricShader::GetUseMetalTessellation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 172 · function

```
bool HdSt_GeometricShader::GetUseMetalTessellation() const
```

AST · строки 172–174

```
173 Возвращает _useMetalTessellation
```

<a id="sym-773727"></a>

## HdSt_GeometricShader::GetLineWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 176 · function

```
float HdSt_GeometricShader::GetLineWidth() const
```

AST · строки 176–178

```
177 Возвращает _lineWidth
```

<a id="sym-773728"></a>

## HdSt_GeometricShader::GetPolygonMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 180 · function

```
HdPolygonMode HdSt_GeometricShader::GetPolygonMode() const
```

AST · строки 180–182

```
181 Возвращает _polygonMode
```

<a id="sym-773729"></a>

## HdSt_GeometricShader::IsPrimTypePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 185 · function

```
bool HdSt_GeometricShader::IsPrimTypePoints() const
```

Возвращает результат IsPrimTypePoints с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает IsPrimTypePoints(_primType)
```

<a id="sym-773730"></a>

## HdSt_GeometricShader::IsPrimTypeBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 189 · function

```
bool HdSt_GeometricShader::IsPrimTypeBasisCurves() const
```

Возвращает результат IsPrimTypeBasisCurves с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает IsPrimTypeBasisCurves(_primType)
```

<a id="sym-773731"></a>

## HdSt_GeometricShader::IsPrimTypeMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 193 · function

```
bool HdSt_GeometricShader::IsPrimTypeMesh() const
```

Возвращает результат IsPrimTypeMesh с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает IsPrimTypeMesh(_primType)
```

<a id="sym-773732"></a>

## HdSt_GeometricShader::IsPrimTypeTriangles

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 197 · function

```
bool HdSt_GeometricShader::IsPrimTypeTriangles() const
```

Возвращает результат IsPrimTypeTriangles с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–199

```
198 Возвращает IsPrimTypeTriangles(_primType)
```

<a id="sym-773733"></a>

## HdSt_GeometricShader::IsPrimTypeQuads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 201 · function

```
bool HdSt_GeometricShader::IsPrimTypeQuads() const
```

Возвращает результат IsPrimTypeQuads с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–203

```
202 Возвращает IsPrimTypeQuads(_primType)
```

<a id="sym-773734"></a>

## HdSt_GeometricShader::IsPrimTypeTriQuads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 205 · function

```
bool HdSt_GeometricShader::IsPrimTypeTriQuads() const
```

Возвращает результат IsPrimTypeTriQuads с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает IsPrimTypeTriQuads(_primType)
```

<a id="sym-773735"></a>

## HdSt_GeometricShader::IsPrimTypeRefinedMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 209 · function

```
bool HdSt_GeometricShader::IsPrimTypeRefinedMesh() const
```

Возвращает результат IsPrimTypeRefinedMesh с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–211

```
210 Возвращает IsPrimTypeRefinedMesh(_primType)
```

<a id="sym-773736"></a>

## HdSt_GeometricShader::IsPrimTypePatches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 213 · function

```
bool HdSt_GeometricShader::IsPrimTypePatches() const
```

Возвращает результат IsPrimTypePatches с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–215

```
214 Возвращает IsPrimTypePatches(_primType)
```

<a id="sym-773737"></a>

## HdSt_GeometricShader::IsPrimTypeCompute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 217 · function

```
bool HdSt_GeometricShader::IsPrimTypeCompute() const
```

Возвращает результат IsPrimTypeCompute с аргументами _primType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–219

```
218 Возвращает IsPrimTypeCompute(_primType)
```

<a id="sym-773738"></a>

## HdSt_GeometricShader::GetFvarPatchType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 221 · function

```
FvarPatchType HdSt_GeometricShader::GetFvarPatchType() const
```

AST · строки 221–223

```
222 Возвращает _fvarPatchType
```

<a id="sym-773739"></a>

## HdSt_GeometricShader::GetPrimitiveIndexSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 228 · prototype

```
HDST_API int HdSt_GeometricShader::GetPrimitiveIndexSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773740"></a>

## HdSt_GeometricShader::GetNumPatchEvalVerts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 233 · prototype

```
HDST_API int HdSt_GeometricShader::GetNumPatchEvalVerts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773741"></a>

## HdSt_GeometricShader::GetNumPrimitiveVertsForGeometryShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 238 · prototype

```
HDST_API int HdSt_GeometricShader::GetNumPrimitiveVertsForGeometryShader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773742"></a>

## HdSt_GeometricShader::GetHgiPrimitiveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 242 · prototype

```
HDST_API HgiPrimitiveType HdSt_GeometricShader::GetHgiPrimitiveType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773743"></a>

## HdSt_GeometricShader::ResolveCullMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 246 · prototype

```
HDST_API HgiCullMode HdSt_GeometricShader::ResolveCullMode(HdCullStyle const renderStateCullStyle) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773744"></a>

## HdSt_GeometricShader::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 250 · prototype

```
HDST_API HdSt_GeometricShaderSharedPtr HdSt_GeometricShader::Create(HdSt_ShaderKey const & shaderKey,HdStResourceRegistrySharedPtr const & resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773745"></a>

## HdSt_GeometricShader::HdSt_GeometricShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 270 · prototype

```
HdSt_GeometricShader::HdSt_GeometricShader(const HdSt_GeometricShader &)
```

Явное объявление · строки 270–270

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773746"></a>

## HdSt_GeometricShader::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 271 · prototype

```
HdSt_GeometricShader & HdSt_GeometricShader::operator =(const HdSt_GeometricShader &)
```

Явное объявление · строки 271–271

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773747"></a>

## HdSt_GeometricShader::_GetGlslfx

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/geometricShader.h, строка 273 · prototype

```
HioGlslfx const * HdSt_GeometricShader::_GetGlslfx() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773748"></a>

## HdStGLConversions::GetGlDepthFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 25 · prototype

```
HDST_API GLenum HdStGLConversions::GetGlDepthFunc(HdCompareFunction func)
```

Реализация для этой записи пока не установлена.

<a id="sym-773749"></a>

## HdStGLConversions::GetGlStencilFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 28 · prototype

```
HDST_API GLenum HdStGLConversions::GetGlStencilFunc(HdCompareFunction func)
```

Реализация для этой записи пока не установлена.

<a id="sym-773750"></a>

## HdStGLConversions::GetGlStencilOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 31 · prototype

```
HDST_API GLenum HdStGLConversions::GetGlStencilOp(HdStencilOp op)
```

Реализация для этой записи пока не установлена.

<a id="sym-773751"></a>

## HdStGLConversions::GetGlBlendOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 34 · prototype

```
HDST_API GLenum HdStGLConversions::GetGlBlendOp(HdBlendOp op)
```

Реализация для этой записи пока не установлена.

<a id="sym-773752"></a>

## HdStGLConversions::GetGlBlendFactor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 37 · prototype

```
HDST_API GLenum HdStGLConversions::GetGlBlendFactor(HdBlendFactor factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-773753"></a>

## HdStGLConversions::GetGLAttribType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 40 · prototype

```
HDST_API GLenum HdStGLConversions::GetGLAttribType(HdType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-773754"></a>

## HdStGLConversions::GetPrimitiveMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 43 · prototype

```
HDST_API GLenum HdStGLConversions::GetPrimitiveMode(HdSt_GeometricShader const * geometricShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-773755"></a>

## HdStGLConversions::GetGLSLTypename

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 47 · prototype

```
HDST_API TfToken HdStGLConversions::GetGLSLTypename(HdType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-773756"></a>

## HdStGLConversions::GetGLSLIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glConversions.h, строка 51 · prototype

```
HDST_API TfToken HdStGLConversions::GetGLSLIdentifier(TfToken const & identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-773757"></a>

## HdStGLSLProgram::HdStGLSLProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 36 · prototype

```
HDST_API HdStGLSLProgram::HdStGLSLProgram(TfToken const & role,HdStResourceRegistry * const registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773758"></a>

## HdStGLSLProgram::~HdStGLSLProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 38 · prototype

```
HDST_API HdStGLSLProgram::~HdStGLSLProgram()
```

Реализация для этой записи пока не установлена.

<a id="sym-773759"></a>

## HdStGLSLProgram::CompileShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 42 · prototype

```
HDST_API bool HdStGLSLProgram::CompileShader(HgiShaderStage stage,std::string const & source)
```

Реализация для этой записи пока не установлена.

<a id="sym-773760"></a>

## HdStGLSLProgram::CompileShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 46 · prototype

```
HDST_API bool HdStGLSLProgram::CompileShader(HgiShaderFunctionDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-773761"></a>

## HdStGLSLProgram::Link

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 50 · prototype

```
HDST_API bool HdStGLSLProgram::Link()
```

Реализация для этой записи пока не установлена.

<a id="sym-773762"></a>

## HdStGLSLProgram::Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 54 · prototype

```
HDST_API bool HdStGLSLProgram::Validate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773763"></a>

## HdStGLSLProgram::GetProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 57 · function

```
HgiShaderProgramHandle const & HdStGLSLProgram::GetProgram() const
```

Границы Ctags · строки 57–57

```
57 Возвращает _program
```

<a id="sym-773764"></a>

## HdStGLSLProgram::GetComputeProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 61 · prototype

```
HDST_API HdStGLSLProgramSharedPtr HdStGLSLProgram::GetComputeProgram(TfToken const & shaderToken,HdStResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773765"></a>

## HdStGLSLProgram::GetComputeProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 66 · prototype

```
HDST_API HdStGLSLProgramSharedPtr HdStGLSLProgram::GetComputeProgram(TfToken const & shaderFileName,TfToken const & shaderToken,HdStResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773766"></a>

## HdStGLSLProgram::GetComputeProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 75 · prototype

```
HDST_API HdStGLSLProgramSharedPtr HdStGLSLProgram::GetComputeProgram(TfToken const & shaderToken,HdStResourceRegistry * resourceRegistry,PopulateDescriptorCallback populateDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-773767"></a>

## HdStGLSLProgram::GetComputeProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 81 · prototype

```
HDST_API HdStGLSLProgramSharedPtr HdStGLSLProgram::GetComputeProgram(TfToken const & shaderToken,std::string const & defines,HdStResourceRegistry * resourceRegistry,PopulateDescriptorCallback populateDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-773768"></a>

## HdStGLSLProgram::GetComputeProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 88 · prototype

```
HDST_API HdStGLSLProgramSharedPtr HdStGLSLProgram::GetComputeProgram(TfToken const & shaderFileName,TfToken const & shaderToken,std::string const & defines,HdStResourceRegistry * resourceRegistry,PopulateDescriptorCallback populateDescriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-773769"></a>

## HdStGLSLProgram::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslProgram.h, строка 96 · function

```
TfToken const & HdStGLSLProgram::GetRole() const
```

Границы Ctags · строки 96–96

```
96 Возвращает _role
```

<a id="sym-773770"></a>

## HdStGLSLFXShader::HdStGLSLFXShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslfxShader.h, строка 28 · prototype

```
HDST_API HdStGLSLFXShader::HdStGLSLFXShader(HioGlslfxSharedPtr const & glslfx)
```

Реализация для этой записи пока не установлена.

<a id="sym-773771"></a>

## HdStGLSLFXShader::~HdStGLSLFXShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslfxShader.h, строка 30 · prototype

```
HDST_API HdStGLSLFXShader::~HdStGLSLFXShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773772"></a>

## HdStGLSLFXShader::Reload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/glslfxShader.h, строка 34 · prototype

```
HDST_API void HdStGLSLFXShader::Reload()
```

Реализация для этой записи пока не установлена.

<a id="sym-773773"></a>

## HdStHgiConversions::GetHgiFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 28 · prototype

```
HDST_API HgiFormat HdStHgiConversions::GetHgiFormat(HdFormat hdFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-773774"></a>

## HdStHgiConversions::GetHgiVertexFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 31 · prototype

```
HDST_API HgiFormat HdStHgiConversions::GetHgiVertexFormat(HdType hdType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773775"></a>

## HdStHgiConversions::GetHgiSamplerAddressMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 34 · prototype

```
HDST_API HgiSamplerAddressMode HdStHgiConversions::GetHgiSamplerAddressMode(HdWrap hdWrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-773776"></a>

## HdStHgiConversions::GetHgiMagFilter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 37 · prototype

```
HDST_API HgiSamplerFilter HdStHgiConversions::GetHgiMagFilter(HdMagFilter hdMagFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-773777"></a>

## HdStHgiConversions::GetHgiMinAndMipFilter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 43 · prototype

```
HDST_API void HdStHgiConversions::GetHgiMinAndMipFilter(HdMinFilter hdMinFilter,HgiSamplerFilter * hgiSamplerFilter,HgiMipFilter * hgiMipFilter)
```

Реализация для этой записи пока не установлена.

<a id="sym-773778"></a>

## HdStHgiConversions::GetHgiBorderColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 48 · prototype

```
HDST_API HgiBorderColor HdStHgiConversions::GetHgiBorderColor(HdBorderColor hdBorderColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-773779"></a>

## HdStHgiConversions::GetHgiCompareFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 51 · prototype

```
HDST_API HgiCompareFunction HdStHgiConversions::GetHgiCompareFunction(HdCompareFunction hdCompareFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-773780"></a>

## HdStHgiConversions::GetHgiStencilOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hgiConversions.h, строка 55 · prototype

```
HDST_API HgiStencilOp HdStHgiConversions::GetHgiStencilOp(HdStencilOp hdStencilOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-773781"></a>

## HdStHioConversions::GetHioFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hioConversions.h, строка 22 · prototype

```
HDST_API HioFormat HdStHioConversions::GetHioFormat(HdFormat hdFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-773782"></a>

## HdStHioConversions::GetHdFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/hioConversions.h, строка 25 · prototype

```
HDST_API HdFormat HdStHioConversions::GetHdFormat(HioFormat hioFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-773783"></a>

## HdSt_ImageShaderRenderPass::HdSt_ImageShaderRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/imageShaderRenderPass.h, строка 40 · prototype

```
HDST_API HdSt_ImageShaderRenderPass::HdSt_ImageShaderRenderPass(HdRenderIndex * index,HdRprimCollection const & collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-773784"></a>

## HdSt_ImageShaderRenderPass::~HdSt_ImageShaderRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/imageShaderRenderPass.h, строка 44 · prototype

```
HDST_API HdSt_ImageShaderRenderPass::~HdSt_ImageShaderRenderPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-773785"></a>

## HdSt_ImageShaderRenderPass::SetupFullscreenTriangleDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/imageShaderRenderPass.h, строка 49 · prototype

```
HDST_API void HdSt_ImageShaderRenderPass::SetupFullscreenTriangleDrawItem()
```

Реализация для этой записи пока не установлена.

<a id="sym-773786"></a>

## HdSt_ImageShaderRenderPass::_Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/imageShaderRenderPass.h, строка 52 · prototype

```
void HdSt_ImageShaderRenderPass::_Execute(HdRenderPassStateSharedPtr const & renderPassState,TfTokenVector const & renderTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-773787"></a>

## HdSt_ImageShaderRenderPass::_SetupVertexPrimvarBAR

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/imageShaderRenderPass.h, строка 57 · prototype

```
void HdSt_ImageShaderRenderPass::_SetupVertexPrimvarBAR(HdStResourceRegistrySharedPtr const &)
```

Комментарий исходника

```
Setup a BAR for a single triangle
```

<a id="sym-773788"></a>

## HdSt_ImplicitSurfaceSceneIndexPlugin::HdSt_ImplicitSurfaceSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/implicitSurfaceSceneIndexPlugin.h, строка 26 · prototype

```
HdSt_ImplicitSurfaceSceneIndexPlugin::HdSt_ImplicitSurfaceSceneIndexPlugin()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается HdSt_ImplicitSurfaceSceneIndexPlugin(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-773789"></a>

## HdSt_ImplicitSurfaceSceneIndexPlugin::_AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/implicitSurfaceSceneIndexPlugin.h, строка 29 · prototype

```
HdSceneIndexBaseRefPtr HdSt_ImplicitSurfaceSceneIndexPlugin::_AppendSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-773790"></a>

## HdStInstancer::HdStInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 55 · prototype

```
HDST_API HdStInstancer::HdStInstancer(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773791"></a>

## HdStInstancer::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 61 · prototype

```
HDST_API void HdStInstancer::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773792"></a>

## HdStInstancer::GetInstancePrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 65 · function

```
HdBufferArrayRangeSharedPtr HdStInstancer::GetInstancePrimvarRange() const
```

AST · строки 65–67

```
66 Возвращает _instancePrimvarRange
```

<a id="sym-773793"></a>

## HdStInstancer::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 72 · prototype

```
HDST_API VtIntArray HdStInstancer::GetInstanceIndices(SdfPath const & prototypeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773794"></a>

## HdStInstancer::HasDisplayOpacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 76 · prototype

```
HDST_API bool HdStInstancer::HasDisplayOpacity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773795"></a>

## HdStInstancer::HasNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 80 · prototype

```
HDST_API bool HdStInstancer::HasNormals() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773796"></a>

## HdStInstancer::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 84 · prototype

```
HDST_API const GfMatrix4d & HdStInstancer::GetTransform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773797"></a>

## HdStInstancer::GetTransformInverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 88 · prototype

```
HDST_API const GfMatrix4d & HdStInstancer::GetTransformInverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773798"></a>

## HdStInstancer::_GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 92 · prototype

```
HDST_API void HdStInstancer::_GetInstanceIndices(SdfPath const & prototypeId,std::vector<VtIntArray> * instanceIndicesArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-773799"></a>

## HdStInstancer::_SyncPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/instancer.h, строка 96 · prototype

```
HDST_API void HdStInstancer::_SyncPrimvars(HdSceneDelegate * sceneDelegate,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773800"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::_StripedInterleavedBufferRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 46 · function

```
HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::_StripedInterleavedBufferRange(HdStResourceRegistry * resourceRegistry)
```

AST · строки 46–51

```
47 Инициализирует — : HdStBufferArrayRange(resourceRegistry) , _stripedBuffer(nullptr) , _index(NOT_ALLOCATED) , _numElements(1) , _capacity(0)
51 Пустое тело функции.
```

<a id="sym-773801"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::~_StripedInterleavedBufferRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 55 · prototype

```
HDST_API HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::~_StripedInterleavedBufferRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-773802"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 58 · function

```
bool HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IsValid() const
```

AST · строки 58–61

```
60 Возвращает (bool)_stripedBuffer
```

<a id="sym-773803"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IsAssigned

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 65 · prototype

```
HDST_API bool HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IsAssigned() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773804"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IsImmutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 68 · prototype

```
bool HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IsImmutable() const
```

Комментарий исходника

```
Returns true if this range is marked as immutable.
```

<a id="sym-773805"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::RequiresStaging

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 71 · prototype

```
bool HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::RequiresStaging() const
```

Комментарий исходника

```
Returns true if this needs a staging buffer for CPU to GPU copies.
```

<a id="sym-773806"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 76 · prototype

```
HDST_API bool HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::Resize(int numElements)
```

Реализация для этой записи пока не установлена.

<a id="sym-773807"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::CopyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 80 · prototype

```
HDST_API void HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::CopyData(HdBufferSourceSharedPtr const & bufferSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-773808"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::ReadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 84 · prototype

```
HDST_API VtValue HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::ReadData(TfToken const & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773809"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetElementOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 88 · function

```
int HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetElementOffset() const
```

AST · строки 88–90

```
89 Возвращает _index
```

<a id="sym-773810"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetByteOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 94 · function

```
int HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetByteOffset(TfToken const & resourceName) const
```

AST · строки 94–99

```
95 Вызывает TF_UNUSED(resourceName)
96 Если (!TF_VERIFY(_stripedBuffer) || !TF_VERIFY(_index != NOT_ALLOCATED))
97   Возвращает 0
98 Возвращает _stripedBuffer->GetStride() * _index
```

<a id="sym-773811"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 102 · function

```
size_t HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetNumElements() const
```

AST · строки 102–104

```
103 Возвращает _numElements
```

<a id="sym-773812"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 107 · function

```
size_t HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetVersion() const
```

Возвращает результат _stripedBuffer->GetVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает _stripedBuffer->GetVersion()
```

<a id="sym-773813"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetElementStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 111 · function

```
int HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetElementStride() const
```

Возвращает результат _stripedBuffer->GetElementStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает _stripedBuffer->GetElementStride()
```

<a id="sym-773814"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IncrementVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 116 · function

```
void HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::IncrementVersion()
```

Передаёт управление _stripedBuffer->IncrementVersion без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–118

```
117 Вызывает _stripedBuffer->IncrementVersion()
```

<a id="sym-773815"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetMaxNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 122 · prototype

```
HDST_API size_t HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetMaxNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773816"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetUsageHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 126 · prototype

```
HDST_API HdBufferArrayUsageHint HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetUsageHint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773817"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 131 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773818"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 135 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetResource(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-773819"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 139 · prototype

```
HDST_API HdStBufferResourceNamedList const & HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetResources() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773820"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::SetBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 143 · prototype

```
HDST_API void HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::SetBufferArray(HdBufferArray * bufferArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-773821"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::DebugDump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 147 · prototype

```
HDST_API void HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::DebugDump(std::ostream & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773822"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::SetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 150 · function

```
void HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::SetIndex(int index)
```

Выполняет присваивание _index из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–152

```
151 Записывает в _index значение index
```

<a id="sym-773823"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 155 · function

```
void HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::Invalidate()
```

Выполняет присваивание _stripedBuffer из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–157

```
156 Записывает в _stripedBuffer значение nullptr
```

<a id="sym-773824"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 160 · function

```
int HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::GetCapacity() const
```

AST · строки 160–162

```
161 Возвращает _capacity
```

<a id="sym-773825"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::SetCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 165 · function

```
void HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::SetCapacity(int capacity)
```

Выполняет присваивание _capacity из capacity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–167

```
166 Записывает в _capacity значение capacity
```

<a id="sym-773826"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::_GetAggregation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 172 · prototype

```
HDST_API const void * HdStInterleavedMemoryManager::_StripedInterleavedBufferRange::_GetAggregation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773827"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_StripedInterleavedBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 194 · prototype

```
HDST_API HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_StripedInterleavedBuffer(HdStInterleavedMemoryManager * mgr,HdStResourceRegistry * resourceRegistry,TfToken const & role,HdBufferSpecVector const & bufferSpecs,HdBufferArrayUsageHint usageHint,int bufferOffsetAlignment,int structAlignment,size_t maxSize,TfToken const & garbageCollectionPerfToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-773828"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::~_StripedInterleavedBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 206 · prototype

```
HDST_API HdStInterleavedMemoryManager::_StripedInterleavedBuffer::~_StripedInterleavedBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-773829"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 210 · prototype

```
HDST_API bool HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GarbageCollect()
```

Реализация для этой записи пока не установлена.

<a id="sym-773830"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::DebugDump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 214 · prototype

```
HDST_API void HdStInterleavedMemoryManager::_StripedInterleavedBuffer::DebugDump(std::ostream & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773831"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::Reallocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 219 · prototype

```
HDST_API void HdStInterleavedMemoryManager::_StripedInterleavedBuffer::Reallocate(std::vector<HdBufferArrayRangeSharedPtr> const & ranges,HdBufferArraySharedPtr const & curRangeOwner)
```

Реализация для этой записи пока не установлена.

<a id="sym-773832"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::SetNeedsReallocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 224 · function

```
void HdStInterleavedMemoryManager::_StripedInterleavedBuffer::SetNeedsReallocation()
```

Выполняет присваивание _needsReallocation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–226

```
225 Записывает в _needsReallocation значение true
```

<a id="sym-773833"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::SetNeedsCompaction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 229 · function

```
void HdStInterleavedMemoryManager::_StripedInterleavedBuffer::SetNeedsCompaction()
```

Выполняет присваивание _needsCompaction из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–231

```
230 Записывает в _needsCompaction значение true
```

<a id="sym-773834"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 234 · function

```
size_t HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetStride() const
```

AST · строки 234–236

```
235 Возвращает _stride
```

<a id="sym-773835"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetElementStride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 238 · function

```
size_t HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetElementStride() const
```

AST · строки 238–240

```
239 Возвращает _elementStride
```

<a id="sym-773836"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 245 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773837"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 252 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetResource(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-773838"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 255 · function

```
HdStBufferResourceNamedList const & HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetResources() const
```

Границы Ctags · строки 255–255

```
255 Возвращает _resourceList
```

<a id="sym-773839"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 259 · prototype

```
HDST_API HdBufferSpecVector HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetBufferSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773840"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 262 · function

```
HdStInterleavedMemoryManager * HdStInterleavedMemoryManager::_StripedInterleavedBuffer::GetManager() const
```

AST · строки 262–264

```
263 Возвращает _manager
```

<a id="sym-773841"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_DeallocateResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 268 · prototype

```
HDST_API void HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_DeallocateResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-773842"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_AddResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 272 · prototype

```
HDST_API HdStBufferResourceSharedPtr HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_AddResource(TfToken const & name,HdTupleType tupleType,int offset,int stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-773843"></a>

## HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_GetRangeSharedPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 301 · function

```
_StripedInterleavedBufferRangeSharedPtr HdStInterleavedMemoryManager::_StripedInterleavedBuffer::_GetRangeSharedPtr(size_t idx) const
```

AST · строки 301–303

```
302 Возвращает std::static_pointer_cast<_StripedInterleavedBufferRange>(GetRange(idx).lock())
```

<a id="sym-773844"></a>

## HdStInterleavedMemoryManager::HdStInterleavedMemoryManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 307 · function

```
HdStInterleavedMemoryManager::HdStInterleavedMemoryManager(HdStResourceRegistry * resourceRegistry)
```

AST · строки 307–308

```
308 Инициализирует — : _resourceRegistry(resourceRegistry)
308 Пустое тело функции.
```

<a id="sym-773845"></a>

## HdStInterleavedMemoryManager::CreateBufferArrayRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 311 · prototype

```
HdBufferArrayRangeSharedPtr HdStInterleavedMemoryManager::CreateBufferArrayRange()
```

Комментарий исходника

```
Factory for creating HdBufferArrayRange
```

<a id="sym-773846"></a>

## HdStInterleavedMemoryManager::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 314 · prototype

```
HdBufferSpecVector HdStInterleavedMemoryManager::GetBufferSpecs(HdBufferArraySharedPtr const & bufferArray) const
```

Комментарий исходника

```
Returns the buffer specs from a given buffer array
```

<a id="sym-773847"></a>

## HdStInterleavedMemoryManager::GetResourceAllocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 318 · prototype

```
size_t HdStInterleavedMemoryManager::GetResourceAllocation(HdBufferArraySharedPtr const & bufferArray,VtDictionary & result) const
```

Комментарий исходника

```
Returns the size of the GPU memory used by the passed buffer array
```

<a id="sym-773848"></a>

## HdStInterleavedUBOMemoryManager::HdStInterleavedUBOMemoryManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 327 · function

```
HdStInterleavedUBOMemoryManager::HdStInterleavedUBOMemoryManager(HdStResourceRegistry * resourceRegistry)
```

AST · строки 327–328

```
328 Инициализирует — : HdStInterleavedMemoryManager(resourceRegistry)
328 Пустое тело функции.
```

<a id="sym-773849"></a>

## HdStInterleavedUBOMemoryManager::CreateBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 333 · prototype

```
HDST_API HdBufferArraySharedPtr HdStInterleavedUBOMemoryManager::CreateBufferArray(TfToken const & role,HdBufferSpecVector const & bufferSpecs,HdBufferArrayUsageHint usageHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-773850"></a>

## HdStInterleavedUBOMemoryManager::ComputeAggregationId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 340 · prototype

```
HDST_API AggregationId HdStInterleavedUBOMemoryManager::ComputeAggregationId(HdBufferSpecVector const & bufferSpecs,HdBufferArrayUsageHint usageHint) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773851"></a>

## HdStInterleavedSSBOMemoryManager::HdStInterleavedSSBOMemoryManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 347 · function

```
HdStInterleavedSSBOMemoryManager::HdStInterleavedSSBOMemoryManager(HdStResourceRegistry * resourceRegistry)
```

AST · строки 347–348

```
348 Инициализирует — : HdStInterleavedMemoryManager(resourceRegistry)
348 Пустое тело функции.
```

<a id="sym-773852"></a>

## HdStInterleavedSSBOMemoryManager::CreateBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 353 · prototype

```
HDST_API HdBufferArraySharedPtr HdStInterleavedSSBOMemoryManager::CreateBufferArray(TfToken const & role,HdBufferSpecVector const & bufferSpecs,HdBufferArrayUsageHint usageHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-773853"></a>

## HdStInterleavedSSBOMemoryManager::ComputeAggregationId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/interleavedMemoryManager.h, строка 360 · prototype

```
HDST_API AggregationId HdStInterleavedSSBOMemoryManager::ComputeAggregationId(HdBufferSpecVector const & bufferSpecs,HdBufferArrayUsageHint usageHint) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773854"></a>

## HdStLight::HdStLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 30 · prototype

```
HDST_API HdStLight::HdStLight(SdfPath const & id,TfToken const & lightType)
```

Реализация для этой записи пока не установлена.

<a id="sym-773855"></a>

## HdStLight::~HdStLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 32 · prototype

```
HDST_API HdStLight::~HdStLight()
```

Реализация для этой записи пока не установлена.

<a id="sym-773856"></a>

## HdStLight::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 36 · prototype

```
HDST_API void HdStLight::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773857"></a>

## HdStLight::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 44 · prototype

```
HDST_API void HdStLight::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773858"></a>

## HdStLight::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 48 · prototype

```
HDST_API VtValue HdStLight::Get(TfToken const & token) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773859"></a>

## HdStLight::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 54 · prototype

```
HDST_API HdDirtyBits HdStLight::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773860"></a>

## HdStLight::_ApproximateAreaLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 60 · prototype

```
GlfSimpleLight HdStLight::_ApproximateAreaLight(SdfPath const & id,HdSceneDelegate * sceneDelegate)
```

Комментарий исходника

```
Converts area lights (sphere lights and distant lights) into
glfSimpleLights and inserts them in the dictionary so
SimpleLightTask can use them later on as if they were regular lights.
```

<a id="sym-773861"></a>

## HdStLight::_PrepareDomeLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 66 · prototype

```
GlfSimpleLight HdStLight::_PrepareDomeLight(SdfPath const & id,HdSceneDelegate * sceneDelegate)
```

Комментарий исходника

```
Collects data such as the environment map texture path for a
dome light. The lighting shader is responsible for pre-calculating
the different textures needed for IBL.
```

<a id="sym-773862"></a>

## HdStLight::_PrepareSimpleLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/light.h, строка 69 · prototype

```
GlfSimpleLight HdStLight::_PrepareSimpleLight(SdfPath const & id,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-773863"></a>

## HdStLightingShader::HdStLightingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/lightingShader.h, строка 26 · prototype

```
HDST_API HdStLightingShader::HdStLightingShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773864"></a>

## HdStLightingShader::~HdStLightingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/lightingShader.h, строка 28 · prototype

```
HDST_API HdStLightingShader::~HdStLightingShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773865"></a>

## HdStLightingShader::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/lightingShader.h, строка 31 · prototype

```
void HdStLightingShader::SetCamera(GfMatrix4d const & worldToViewMatrix,GfMatrix4d const & projectionMatrix)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-773866"></a>

## HdStLightingShader::HdStLightingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/lightingShader.h, строка 37 · prototype

```
HdStLightingShader::HdStLightingShader(const HdStLightingShader &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773867"></a>

## HdStLightingShader::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/lightingShader.h, строка 38 · prototype

```
HdStLightingShader & HdStLightingShader::operator =(const HdStLightingShader &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-773868"></a>

## HdStMaterial::HdStMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 43 · prototype

```
HDST_API HdStMaterial::HdStMaterial(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773869"></a>

## HdStMaterial::~HdStMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 45 · prototype

```
HDST_API HdStMaterial::~HdStMaterial()
```

Реализация для этой записи пока не установлена.

<a id="sym-773870"></a>

## HdStMaterial::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 49 · prototype

```
HDST_API void HdStMaterial::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773871"></a>

## HdStMaterial::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 54 · prototype

```
HDST_API void HdStMaterial::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773872"></a>

## HdStMaterial::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 60 · prototype

```
HDST_API HdDirtyBits HdStMaterial::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773873"></a>

## HdStMaterial::GetMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 65 · prototype

```
HDST_API HdSt_MaterialNetworkShaderSharedPtr HdStMaterial::GetMaterialNetworkShader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773874"></a>

## HdStMaterial::GetVolumeMaterialData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 69 · prototype

```
const VolumeMaterialData & HdStMaterial::GetVolumeMaterialData() const
```

Комментарий исходника

```
Obtains the GLSLFLX code together with material params to
render volumes.
```

<a id="sym-773875"></a>

## HdStMaterial::HasPtex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 75 · prototype

```
bool HdStMaterial::HasPtex() const
```

[Разбор связанной реализации](symbols-0774.md#sym-773884)

Комментарий исходника

```
Summary flag. Returns true if the material is bound to one or more
textures and any of those textures is a ptex texture.
If no textures are bound or all textures are uv textures, then
the method returns false.
```

<a id="sym-773876"></a>

## HdStMaterial::HasLimitSurfaceEvaluation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 78 · prototype

```
bool HdStMaterial::HasLimitSurfaceEvaluation() const
```

[Разбор связанной реализации](symbols-0774.md#sym-773885)

Комментарий исходника

```
Returns true if the material specifies limit surface evaluation.
```

<a id="sym-773877"></a>

## HdStMaterial::HasDisplacement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 81 · prototype

```
bool HdStMaterial::HasDisplacement() const
```

[Разбор связанной реализации](symbols-0774.md#sym-773886)

Комментарий исходника

```
Returns true if the material has a displacement terminal.
```

<a id="sym-773878"></a>

## HdStMaterial::IsUsingFallbackShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 83 · prototype

```
bool HdStMaterial::IsUsingFallbackShader() const
```

[Разбор связанной реализации](symbols-0774.md#sym-773888)

<a id="sym-773879"></a>

## HdStMaterial::GetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 86 · prototype

```
const TfToken & HdStMaterial::GetMaterialTag() const
```

[Разбор связанной реализации](symbols-0774.md#sym-773887)

Комментарий исходника

```
Returns the material's render pass tag.
```

<a id="sym-773880"></a>

## HdStMaterial::SetMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 92 · prototype

```
HDST_API void HdStMaterial::SetMaterialNetworkShader(HdSt_MaterialNetworkShaderSharedPtr & shaderCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-773881"></a>

## HdStMaterial::_ProcessTextureDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 101 · prototype

```
void HdStMaterial::_ProcessTextureDescriptors(HdSceneDelegate * sceneDelegate,HdStResourceRegistrySharedPtr const & resourceRegistry,std::weak_ptr<HdStShaderCode> const & shaderCode,HdStMaterialNetwork::TextureDescriptorVector const & descs,HdStShaderCode::NamedTextureHandleVector * texturesFromStorm,HdBufferSpecVector * specs,HdBufferSourceSharedPtrVector * sources)
```

Комментарий исходника

```
Processes the texture descriptors from a material network to
create textures using the Storm texture system.

Adds buffer specs/sources necessary for textures, e.g., bindless
handles or sampling transform for field textures.
```

<a id="sym-773882"></a>

## HdStMaterial::_GetHasLimitSurfaceEvaluation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 111 · prototype

```
bool HdStMaterial::_GetHasLimitSurfaceEvaluation(VtDictionary const & metadata) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773883"></a>

## HdStMaterial::_InitFallbackShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 113 · prototype

```
void HdStMaterial::_InitFallbackShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773884"></a>

## HdStMaterial::HasPtex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 132 · function

```
bool HdStMaterial::HasPtex() const
```

AST · строки 132–135

```
134 Возвращает _hasPtex
```

<a id="sym-773885"></a>

## HdStMaterial::HasLimitSurfaceEvaluation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 137 · function

```
bool HdStMaterial::HasLimitSurfaceEvaluation() const
```

AST · строки 137–140

```
139 Возвращает _hasLimitSurfaceEvaluation
```

<a id="sym-773886"></a>

## HdStMaterial::HasDisplacement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 142 · function

```
bool HdStMaterial::HasDisplacement() const
```

AST · строки 142–145

```
144 Возвращает _hasDisplacement
```

<a id="sym-773887"></a>

## HdStMaterial::GetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 147 · function

```
const TfToken & HdStMaterial::GetMaterialTag() const
```

Границы Ctags · строки 147–150

```
149 Возвращает _materialTag
```

<a id="sym-773888"></a>

## HdStMaterial::IsUsingFallbackShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 152 · function

```
bool HdStMaterial::IsUsingFallbackShader() const
```

AST · строки 152–155

```
154 Возвращает _isUsingFallbackShader
```

<a id="sym-773889"></a>

## HdStMaterial::GetVolumeMaterialData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/material.h, строка 158 · function

```
const HdStMaterial::VolumeMaterialData & HdStMaterial::GetVolumeMaterialData() const
```

AST · строки 158–160

```
159 Возвращает _volumeMaterialData
```

<a id="sym-773890"></a>

## HdStMaterialNetwork::HdStMaterialNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 35 · prototype

```
HDST_API HdStMaterialNetwork::HdStMaterialNetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-773891"></a>

## HdStMaterialNetwork::~HdStMaterialNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 38 · prototype

```
HDST_API HdStMaterialNetwork::~HdStMaterialNetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-773892"></a>

## HdStMaterialNetwork::ProcessMaterialNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 43 · prototype

```
HDST_API void HdStMaterialNetwork::ProcessMaterialNetwork(SdfPath const & materialId,HdMaterialNetworkMap const & hdNetworkMap,HdStResourceRegistry * resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773893"></a>

## HdStMaterialNetwork::GetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 49 · prototype

```
HDST_API TfToken const & HdStMaterialNetwork::GetMaterialTag() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773894"></a>

## HdStMaterialNetwork::GetFragmentCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 52 · prototype

```
HDST_API std::string const & HdStMaterialNetwork::GetFragmentCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773895"></a>

## HdStMaterialNetwork::GetVolumeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 55 · prototype

```
HDST_API std::string const & HdStMaterialNetwork::GetVolumeCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773896"></a>

## HdStMaterialNetwork::GetDisplacementCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 58 · prototype

```
HDST_API std::string const & HdStMaterialNetwork::GetDisplacementCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773897"></a>

## HdStMaterialNetwork::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 61 · prototype

```
HDST_API VtDictionary const & HdStMaterialNetwork::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773898"></a>

## HdStMaterialNetwork::GetMaterialParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 64 · prototype

```
HDST_API HdSt_MaterialParamVector const & HdStMaterialNetwork::GetMaterialParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773899"></a>

## HdStMaterialNetwork::GetTextureDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/materialNetwork.h, строка 93 · prototype

```
HDST_API TextureDescriptorVector const & HdStMaterialNetwork::GetTextureDescriptors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773900"></a>

## HdStMesh::HdStMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 45 · prototype

```
HDST_API HdStMesh::HdStMesh(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773901"></a>

## HdStMesh::~HdStMesh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 48 · prototype

```
HDST_API HdStMesh::~HdStMesh()
```

Реализация для этой записи пока не установлена.

<a id="sym-773902"></a>

## HdStMesh::UpdateRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 51 · prototype

```
HDST_API void HdStMesh::UpdateRenderTag(HdSceneDelegate * delegate,HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773903"></a>

## HdStMesh::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 55 · prototype

```
HDST_API void HdStMesh::Sync(HdSceneDelegate * delegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits,TfToken const & reprToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-773904"></a>

## HdStMesh::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 61 · prototype

```
HDST_API void HdStMesh::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773905"></a>

## HdStMesh::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 64 · prototype

```
HDST_API HdDirtyBits HdStMesh::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773906"></a>

## HdStMesh::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 68 · prototype

```
HDST_API HdMeshTopologySharedPtr HdStMesh::GetTopology() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773907"></a>

## HdStMesh::IsEnabledPackedNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 72 · prototype

```
HDST_API bool HdStMesh::IsEnabledPackedNormals()
```

Реализация для этой записи пока не установлена.

<a id="sym-773908"></a>

## HdStMesh::_InitRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 76 · prototype

```
HDST_API void HdStMesh::_InitRepr(TfToken const & reprToken,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773909"></a>

## HdStMesh::_PropagateDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 79 · prototype

```
HDST_API HdDirtyBits HdStMesh::_PropagateDirtyBits(HdDirtyBits bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773910"></a>

## HdStMesh::_UpdateRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 81 · prototype

```
void HdStMesh::_UpdateRepr(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,TfToken const & reprToken,HdDirtyBits * dirtyBitsState)
```

Реализация для этой записи пока не установлена.

<a id="sym-773911"></a>

## HdStMesh::_GetSharedPrimvarRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 87 · prototype

```
HdBufferArrayRangeSharedPtr HdStMesh::_GetSharedPrimvarRange(uint64_t primvarId,HdBufferSpecVector const & updatedOrAddedSpecs,HdBufferSpecVector const & removedSpecs,HdBufferArrayRangeSharedPtr const & curRange,bool * isFirstInstance,HdStResourceRegistrySharedPtr const & resourceRegistry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773912"></a>

## HdStMesh::_MaterialHasPtex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 94 · prototype

```
bool HdStMesh::_MaterialHasPtex(const HdRenderIndex & renderIndex,const SdfPath & materialId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773913"></a>

## HdStMesh::_UseQuadIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 97 · prototype

```
bool HdStMesh::_UseQuadIndices(const HdRenderIndex & renderIndex,const HdSt_MeshTopologySharedPtr & topology) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773914"></a>

## HdStMesh::_MaterialHasLimitSurface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 100 · prototype

```
bool HdStMesh::_MaterialHasLimitSurface(const HdRenderIndex & renderIndex,const SdfPath & materialId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773915"></a>

## HdStMesh::_UseLimitRefinement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 103 · prototype

```
bool HdStMesh::_UseLimitRefinement(const HdRenderIndex & renderIndex,const HdMeshTopology & topology) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773916"></a>

## HdStMesh::_UseSmoothNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 106 · prototype

```
bool HdStMesh::_UseSmoothNormals(HdSt_MeshTopologySharedPtr const & topology) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773917"></a>

## HdStMesh::_UseFlatNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 108 · prototype

```
bool HdStMesh::_UseFlatNormals(const HdMeshReprDesc & desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773918"></a>

## HdStMesh::_UpdateDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 110 · prototype

```
void HdStMesh::_UpdateDrawItem(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits,const TfToken & reprToken,const HdReprSharedPtr & repr,const HdMeshReprDesc & desc,bool requireSmoothNormals,bool requireFlatNormals,int geomSubsetDescIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-773919"></a>

## HdStMesh::_UpdateDrawItemGeometricShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 121 · prototype

```
void HdStMesh::_UpdateDrawItemGeometricShader(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,const HdMeshReprDesc & desc,const SdfPath & materialId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773920"></a>

## HdStMesh::_UpdateShadersForAllReprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 127 · prototype

```
void HdStMesh::_UpdateShadersForAllReprs(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,bool updateMaterialNetworkShader,bool updateGeometricShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-773921"></a>

## HdStMesh::_UpdateMaterialTagsForAllReprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 132 · prototype

```
void HdStMesh::_UpdateMaterialTagsForAllReprs(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773922"></a>

## HdStMesh::_PopulateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 135 · prototype

```
void HdStMesh::_PopulateTopology(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits,const TfToken & reprToken,const HdReprSharedPtr & repr,const HdMeshReprDesc & desc,int geomSubsetDescIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-773923"></a>

## HdStMesh::_UpdateDrawItemsForGeomSubsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 144 · prototype

```
void HdStMesh::_UpdateDrawItemsForGeomSubsets(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,const TfToken & reprToken,const HdReprSharedPtr & repr,const HdGeomSubsets & geomSubsets,size_t oldNumGeomSubsets)
```

Реализация для этой записи пока не установлена.

<a id="sym-773924"></a>

## HdStMesh::_CreateTopologyRangeForGeomSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 152 · prototype

```
void HdStMesh::_CreateTopologyRangeForGeomSubset(HdStResourceRegistrySharedPtr resourceRegistry,HdChangeTracker & changeTracker,HdRenderParam * renderParam,HdStDrawItem * drawItem,const TfToken & indexToken,HdBufferSourceSharedPtr indicesSource,HdBufferSourceSharedPtr fvarIndicesSource,HdBufferSourceSharedPtr geomSubsetFaceIndicesHelperSource,const VtIntArray & faceIndices,bool refined)
```

Реализация для этой записи пока не установлена.

<a id="sym-773925"></a>

## HdStMesh::_GatherFaceVaryingTopologies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 164 · prototype

```
void HdStMesh::_GatherFaceVaryingTopologies(HdSceneDelegate * sceneDelegate,const HdReprSharedPtr & repr,const HdMeshReprDesc & desc,HdStDrawItem * drawItem,int geomSubsetDescIndex,HdDirtyBits * dirtyBits,const SdfPath & id,HdSt_MeshTopologySharedPtr topology)
```

Реализация для этой записи пока не установлена.

<a id="sym-773926"></a>

## HdStMesh::_PopulateAdjacency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 173 · prototype

```
void HdStMesh::_PopulateAdjacency(HdStResourceRegistrySharedPtr const & resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773927"></a>

## HdStMesh::_PopulateVertexPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 176 · prototype

```
void HdStMesh::_PopulateVertexPrimvars(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,const HdReprSharedPtr & repr,const HdMeshReprDesc & desc,HdStDrawItem * drawItem,int geomSubsetDescIndex,HdDirtyBits * dirtyBits,bool requireSmoothNormals)
```

Реализация для этой записи пока не установлена.

<a id="sym-773928"></a>

## HdStMesh::_PopulateFaceVaryingPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 185 · prototype

```
void HdStMesh::_PopulateFaceVaryingPrimvars(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,const HdReprSharedPtr & repr,const HdMeshReprDesc & desc,HdStDrawItem * drawItem,int geomSubsetDescIndex,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773929"></a>

## HdStMesh::_PopulateElementPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 193 · prototype

```
void HdStMesh::_PopulateElementPrimvars(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,const HdReprSharedPtr & repr,const HdMeshReprDesc & desc,HdStDrawItem * drawItem,int geomSubsetDescIndex,HdDirtyBits * dirtyBits,bool requireFlatNormals)
```

Реализация для этой записи пока не установлена.

<a id="sym-773930"></a>

## HdStMesh::_GetRefineLevelForDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 202 · prototype

```
int HdStMesh::_GetRefineLevelForDesc(const HdMeshReprDesc & desc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773931"></a>

## HdStMesh::_FvarTopologyTracker::GetTopologyToPrimvarVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 212 · function

```
const TopologyToPrimvarVector & HdStMesh::_FvarTopologyTracker::GetTopologyToPrimvarVector() const
```

Границы Ctags · строки 212–214

```
213 Возвращает _topologies
```

<a id="sym-773932"></a>

## HdStMesh::_FvarTopologyTracker::AddOrUpdateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 217 · function

```
void HdStMesh::_FvarTopologyTracker::AddOrUpdateTopology(const TfToken & primvar,const VtIntArray & topology)
```

AST · строки 217–239

```
219 Цикл — for (size_t i = 0; i < _topologies.size(); ++i)
221   Если (_topologies[i].first == topology)
223     Если (std::find(_topologies[i].second.begin(), _topologies[i].second.end(), primvar) == _topologies[i].second.end())
227       Вызывает RemovePrimvar(primvar)
228       Вызывает _topologies[i].second.push_back(primvar)
230     Завершает вызов без значения
235 Вызывает RemovePrimvar(primvar)
236 Вызывает _topologies.push_back( std::pair<VtIntArray, std::vector<TfToken>>( topology, {primvar}))
```

<a id="sym-773933"></a>

## HdStMesh::_FvarTopologyTracker::RemovePrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 242 · function

```
void HdStMesh::_FvarTopologyTracker::RemovePrimvar(const TfToken & primvar)
```

AST · строки 242–250

```
243 Цикл — for (size_t i = 0; i < _topologies.size(); ++i)
244   Вызывает _topologies[i].second.erase(std::find( _topologies[i].second.begin(), _topologies[i].second.end(), primvar), _topologies[i].second.end())
```

<a id="sym-773934"></a>

## HdStMesh::_FvarTopologyTracker::RemoveUnusedTopologies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 254 · function

```
void HdStMesh::_FvarTopologyTracker::RemoveUnusedTopologies()
```

AST · строки 254–258

```
255 Вызывает _topologies.erase(std::remove_if( _topologies.begin(), _topologies.end(), NoPrimvars), _topologies.end())
```

<a id="sym-773935"></a>

## HdStMesh::_FvarTopologyTracker::GetChannelFromPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 262 · function

```
int HdStMesh::_FvarTopologyTracker::GetChannelFromPrimvar(const TfToken & primvar) const
```

AST · строки 262–272

```
263 Цикл — for (size_t i = 0; i < _topologies.size(); ++i)
264   Если (std::find(_topologies[i].second.begin(), _topologies[i].second.end(), primvar) != _topologies[i].second.end())
268     Возвращает i
271 Возвращает -1
```

<a id="sym-773936"></a>

## HdStMesh::_FvarTopologyTracker::GetFvarTopologies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 275 · function

```
std::vector<VtIntArray> HdStMesh::_FvarTopologyTracker::GetFvarTopologies() const
```

AST · строки 275–281

```
276 Объявляет — std::vector<VtIntArray> fvarTopologies;
277 Перебор — for (const auto& it : _topologies)
278   Вызывает fvarTopologies.push_back(it.first)
280 Возвращает fvarTopologies
```

<a id="sym-773937"></a>

## HdStMesh::_FvarTopologyTracker::GetNumTopologies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 283 · function

```
size_t HdStMesh::_FvarTopologyTracker::GetNumTopologies() const
```

Возвращает результат _topologies.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–285

```
284 Возвращает _topologies.size()
```

<a id="sym-773938"></a>

## HdStMesh::_FvarTopologyTracker::NoPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/mesh.h, строка 290 · function

```
bool HdStMesh::_FvarTopologyTracker::NoPrimvars(const std::pair<VtIntArray,std::vector<TfToken>> & topology)
```

Возвращает результат topology.second.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает topology.second.empty()
```

<a id="sym-773939"></a>

## HdSt_NurbsApproximatingSceneIndexPlugin::HdSt_NurbsApproximatingSceneIndexPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/nurbsApproximatingSceneIndexPlugin.h, строка 17 · prototype

```
HdSt_NurbsApproximatingSceneIndexPlugin::HdSt_NurbsApproximatingSceneIndexPlugin()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается HdSt_NurbsApproximatingSceneIndexPlugin(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-773940"></a>

## HdSt_NurbsApproximatingSceneIndexPlugin::_AppendSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/nurbsApproximatingSceneIndexPlugin.h, строка 21 · prototype

```
HdSceneIndexBaseRefPtr HdSt_NurbsApproximatingSceneIndexPlugin::_AppendSceneIndex(const HdSceneIndexBaseRefPtr & inputScene,const HdContainerDataSourceHandle & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-773941"></a>

## HdStPackageComputeShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 18 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE HDST_API TfToken HdStPackageComputeShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773942"></a>

## HdStPackageDomeLightShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 21 · prototype

```
HDST_API TfToken HdStPackageDomeLightShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773943"></a>

## HdStPackageFallbackDomeLightTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 24 · prototype

```
HDST_API TfToken HdStPackageFallbackDomeLightTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-773944"></a>

## HdStPackagePtexTextureShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 27 · prototype

```
HDST_API TfToken HdStPackagePtexTextureShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773945"></a>

## HdStPackageRenderPassShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 30 · prototype

```
HDST_API TfToken HdStPackageRenderPassShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773946"></a>

## HdStPackageFallbackLightingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 33 · prototype

```
HDST_API TfToken HdStPackageFallbackLightingShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773947"></a>

## HdStPackageFallbackMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 36 · prototype

```
HDST_API TfToken HdStPackageFallbackMaterialNetworkShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773948"></a>

## HdStPackageInvalidMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 39 · prototype

```
HDST_API TfToken HdStPackageInvalidMaterialNetworkShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773949"></a>

## HdStPackageFallbackVolumeShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 42 · prototype

```
HDST_API TfToken HdStPackageFallbackVolumeShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773950"></a>

## HdStPackageImageShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 45 · prototype

```
HDST_API TfToken HdStPackageImageShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773951"></a>

## HdStPackageSimpleLightingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 48 · prototype

```
HDST_API TfToken HdStPackageSimpleLightingShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773952"></a>

## HdStPackageOverlayShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/package.h, строка 51 · prototype

```
HDST_API TfToken HdStPackageOverlayShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-773953"></a>

## HdStPoints::HdStPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 33 · prototype

```
HDST_API HdStPoints::HdStPoints(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773954"></a>

## HdStPoints::~HdStPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 36 · prototype

```
HDST_API HdStPoints::~HdStPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-773955"></a>

## HdStPoints::UpdateRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 39 · prototype

```
HDST_API void HdStPoints::UpdateRenderTag(HdSceneDelegate * delegate,HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773956"></a>

## HdStPoints::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 43 · prototype

```
HDST_API void HdStPoints::Sync(HdSceneDelegate * delegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits,TfToken const & reprToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-773957"></a>

## HdStPoints::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 49 · prototype

```
HDST_API void HdStPoints::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773958"></a>

## HdStPoints::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 52 · prototype

```
HDST_API HdDirtyBits HdStPoints::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-773959"></a>

## HdStPoints::_InitRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 56 · prototype

```
HDST_API void HdStPoints::_InitRepr(TfToken const & reprToken,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773960"></a>

## HdStPoints::_PropagateDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 59 · prototype

```
HDST_API HdDirtyBits HdStPoints::_PropagateDirtyBits(HdDirtyBits bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-773961"></a>

## HdStPoints::_UpdateRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 61 · prototype

```
void HdStPoints::_UpdateRepr(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,TfToken const & reprToken,HdDirtyBits * dirtyBitsState)
```

Реализация для этой записи пока не установлена.

<a id="sym-773962"></a>

## HdStPoints::_PopulateVertexPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 66 · prototype

```
void HdStPoints::_PopulateVertexPrimvars(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBitsState)
```

Реализация для этой записи пока не установлена.

<a id="sym-773963"></a>

## HdStPoints::_UpdateDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 82 · prototype

```
void HdStPoints::_UpdateDrawItem(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773964"></a>

## HdStPoints::_UpdateMaterialTagsForAllReprs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/points.h, строка 87 · prototype

```
void HdStPoints::_UpdateMaterialTagsForAllReprs(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773965"></a>

## HdStMarkDrawBatchesDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 47 · prototype

```
HDST_API void HdStMarkDrawBatchesDirty(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773966"></a>

## HdStMarkMaterialTagsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 50 · prototype

```
HDST_API void HdStMarkMaterialTagsDirty(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773967"></a>

## HdStMarkGeomSubsetDrawItemsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 53 · prototype

```
HDST_API void HdStMarkGeomSubsetDrawItemsDirty(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773968"></a>

## HdStMarkGarbageCollectionNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 56 · prototype

```
HDST_API void HdStMarkGarbageCollectionNeeded(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-773969"></a>

## HdStGetPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 64 · prototype

```
HDST_API HdPrimvarDescriptorVector HdStGetPrimvarDescriptors(HdRprim const * prim,HdStDrawItem const * drawItem,HdSceneDelegate * delegate,HdInterpolation interpolation,const HdReprSharedPtr & repr=nullptr,HdMeshGeomStyle descGeomStyle=HdMeshGeomStyleInvalid,int geomSubsetDescIndex=0,size_t numGeomSubsets=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-773970"></a>

## HdStGetInstancerPrimvarDescriptors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 77 · prototype

```
HDST_API HdPrimvarDescriptorVector HdStGetInstancerPrimvarDescriptors(HdStInstancer const * instancer,HdSceneDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-773971"></a>

## HdStUpdateRenderTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 86 · prototype

```
HDST_API void HdStUpdateRenderTag(HdSceneDelegate * delegate,HdRenderParam * renderParam,HdRprim * rprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-773972"></a>

## HdStSetMaterialId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 94 · prototype

```
HDST_API void HdStSetMaterialId(HdSceneDelegate * delegate,HdRenderParam * renderParam,HdRprim * rprim)
```

Реализация для этой записи пока не установлена.

<a id="sym-773973"></a>

## HdStSetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 99 · prototype

```
HDST_API void HdStSetMaterialTag(HdRenderParam * renderParam,HdDrawItem * drawItem,const TfToken & materialTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-773974"></a>

## HdStSetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 104 · prototype

```
HDST_API void HdStSetMaterialTag(HdSceneDelegate * delegate,HdRenderParam * renderParam,HdDrawItem * drawItem,SdfPath const & materialId,const bool hasDisplayOpacityPrimvar,const bool displayInOverlay,const bool occludedSelectionShowsThrough)
```

Реализация для этой записи пока не установлена.

<a id="sym-773975"></a>

## HdStGetMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 115 · prototype

```
HDST_API HdSt_MaterialNetworkShaderSharedPtr HdStGetMaterialNetworkShader(HdRprim const * prim,HdSceneDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-773976"></a>

## HdStGetMaterialNetworkShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 121 · prototype

```
HDST_API HdSt_MaterialNetworkShaderSharedPtr HdStGetMaterialNetworkShader(HdRprim const * prim,HdSceneDelegate * delegate,SdfPath const & materialId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773977"></a>

## HdStIsValidBAR

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 131 · prototype

```
HDST_API bool HdStIsValidBAR(HdBufferArrayRangeSharedPtr const & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-773978"></a>

## HdStCanSkipBARAllocationOrUpdate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 136 · prototype

```
HDST_API bool HdStCanSkipBARAllocationOrUpdate(HdBufferSourceSharedPtrVector const & sources,HdStComputationComputeQueuePairVector const & computations,HdBufferArrayRangeSharedPtr const & curRange,HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773979"></a>

## HdStCanSkipBARAllocationOrUpdate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 143 · prototype

```
HDST_API bool HdStCanSkipBARAllocationOrUpdate(HdBufferSourceSharedPtrVector const & sources,HdBufferArrayRangeSharedPtr const & curRange,HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-773980"></a>

## HdStGetRemovedPrimvarBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 154 · prototype

```
HDST_API HdBufferSpecVector HdStGetRemovedPrimvarBufferSpecs(HdBufferArrayRangeSharedPtr const & curRange,HdPrimvarDescriptorVector const & newPrimvarDescs,HdExtComputationPrimvarDescriptorVector const & newCompPrimvarDescs,TfTokenVector const & internallyGeneratedPrimvarNames,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773981"></a>

## HdStGetRemovedPrimvarBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 163 · prototype

```
HDST_API HdBufferSpecVector HdStGetRemovedPrimvarBufferSpecs(HdBufferArrayRangeSharedPtr const & curRange,HdPrimvarDescriptorVector const & newPrimvarDescs,TfTokenVector const & internallyGeneratedPrimvarNames,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773982"></a>

## HdStGetRemovedOrReplacedPrimvarBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 177 · prototype

```
HDST_API HdBufferSpecVector HdStGetRemovedOrReplacedPrimvarBufferSpecs(HdBufferArrayRangeSharedPtr const & curRange,HdPrimvarDescriptorVector const & newPrimvarDescs,TfTokenVector const & internallyGeneratedPrimvarNames,HdBufferSpecVector const & updatedSpecs,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773983"></a>

## HdStUpdateDrawItemBAR

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 188 · prototype

```
HDST_API void HdStUpdateDrawItemBAR(HdBufferArrayRangeSharedPtr const & newRange,int drawCoordIndex,HdRprimSharedData * sharedData,HdRenderParam * renderParam,HdChangeTracker * changeTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-773984"></a>

## HdStIsPrimvarExistentAndValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 198 · prototype

```
HDST_API bool HdStIsPrimvarExistentAndValid(HdRprim * prim,HdSceneDelegate * delegate,HdPrimvarDescriptorVector const & primvars,TfToken const & primvarName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773985"></a>

## HdStIsPrimvarValidForDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 205 · prototype

```
HDST_API bool HdStIsPrimvarValidForDrawItem(const HdStDrawItem * drawItem,TfToken const & primvarName,VtValue const & primvarValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-773986"></a>

## HdStShouldPopulateConstantPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 216 · prototype

```
HDST_API bool HdStShouldPopulateConstantPrimvars(HdDirtyBits const * dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-773987"></a>

## HdStPopulateConstantPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 224 · prototype

```
HDST_API void HdStPopulateConstantPrimvars(HdRprim * prim,HdRprimSharedData * sharedData,HdSceneDelegate * delegate,HdRenderParam * renderParam,HdStDrawItem * drawItem,HdDirtyBits * dirtyBits,HdReprSharedPtr const & repr,HdMeshGeomStyle descGeomStyle,int geomSubsetDescIndex,size_t numGeomSubsets,bool * hasMirroredTransform=nullptr,bool * hasDisplayOpacity=nullptr,bool * hasNormals=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-773988"></a>

## HdStUpdateInstancerData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 245 · prototype

```
HDST_API void HdStUpdateInstancerData(HdRenderIndex & renderIndex,HdRenderParam * renderParam,HdRprim * prim,HdStDrawItem * drawItem,HdRprimSharedData * sharedData,HdDirtyBits rprimDirtyBits,bool * hasDisplayOpacity=nullptr,bool * hasNormals=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-773989"></a>

## HdStIsInstancePrimvarExistentAndValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 258 · prototype

```
HDST_API bool HdStIsInstancePrimvarExistentAndValid(HdRenderIndex & renderIndex,HdRprim * prim,TfToken const & primvarName)
```

Реализация для этой записи пока не установлена.

<a id="sym-773990"></a>

## HdStProcessTopologyVisibility

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 269 · prototype

```
HDST_API void HdStProcessTopologyVisibility(VtIntArray invisibleElements,int numTotalElements,VtIntArray invisiblePoints,int numTotalPoints,HdRprimSharedData * sharedData,HdStDrawItem * drawItem,HdRenderParam * renderParam,HdChangeTracker * changeTracker,HdStResourceRegistrySharedPtr const & resourceRegistry,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-773991"></a>

## HdStIsEnabledSharedVertexPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 319 · prototype

```
HDST_API bool HdStIsEnabledSharedVertexPrimvar()
```

Реализация для этой записи пока не установлена.

<a id="sym-773992"></a>

## HdStComputeSharedPrimvarId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 322 · prototype

```
HDST_API uint64_t HdStComputeSharedPrimvarId(uint64_t baseId,HdBufferSourceSharedPtrVector const & sources,HdStComputationComputeQueuePairVector const & computations)
```

Реализация для этой записи пока не установлена.

<a id="sym-773993"></a>

## HdStGetBufferSpecsFromCompuations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/primUtils.h, строка 328 · prototype

```
HDST_API void HdStGetBufferSpecsFromCompuations(HdStComputationComputeQueuePairVector const & computations,HdBufferSpecVector * bufferSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-773994"></a>

## HdStIsSupportedPtexTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/ptexTextureObject.h, строка 33 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE HDST_API bool HdStIsSupportedPtexTexture(std::string const & imageFilePath)
```

Комментарий исходника

```
Returns true if the file given by \p imageFilePath represents a ptex file,
and false otherwise.

This function simply checks the extension of the file name and does not
otherwise guarantee that the file is in any way valid for reading.

If ptex support is disabled, this function will always return false.
```

<a id="sym-773995"></a>

## HdStPtexTextureObject::HdStPtexTextureObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/ptexTextureObject.h, строка 46 · prototype

```
HDST_API HdStPtexTextureObject::HdStPtexTextureObject(const HdStTextureIdentifier & textureId,HdSt_TextureObjectRegistry * textureObjectRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-773996"></a>

## HdStPtexTextureObject::~HdStPtexTextureObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/ptexTextureObject.h, строка 51 · prototype

```
HDST_API HdStPtexTextureObject::~HdStPtexTextureObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-773997"></a>

## HdStPtexTextureObject::GetTexelTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/ptexTextureObject.h, строка 57 · function

```
HgiTextureHandle HdStPtexTextureObject::GetTexelTexture() const
```

AST · строки 57–57

```
57 Возвращает _texelTexture
```

<a id="sym-773998"></a>

## HdStPtexTextureObject::GetLayoutTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/ptexTextureObject.h, строка 63 · function

```
HgiTextureHandle HdStPtexTextureObject::GetLayoutTexture() const
```

AST · строки 63–63

```
63 Возвращает _layoutTexture
```

<a id="sym-773999"></a>

## HdStPtexTextureObject::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/ptexTextureObject.h, строка 66 · prototype

```
HDST_API bool HdStPtexTextureObject::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-774000"></a>

## HdStPtexTextureObject::GetTextureType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdSt/ptexTextureObject.h, строка 69 · prototype

```
HDST_API HdStTextureType HdStPtexTextureObject::GetTextureType() const
```

Реализация для этой записи пока не установлена.

