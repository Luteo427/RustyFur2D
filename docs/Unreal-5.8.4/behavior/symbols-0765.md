# Записи 764001–765000

[По модулям](README.md) · [Предыдущий том](symbols-0764.md) · [Следующий том](symbols-0766.md)

<a id="sym-764001"></a>

## TraceScopeAuto::~TraceScopeAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 219 · function

```
TraceScopeAuto::~TraceScopeAuto()
```

AST · строки 219–226

```
220 Если (_intervalTimer.IsStarted())
221   Объявляет — TraceCollector::TimeStamp stopTicks = _intervalTimer.GetCurrentTicks();
223   Вызывает TraceCollector::Scope( *_key, _intervalTimer.GetStartTicks(), stopTicks)
```

<a id="sym-764002"></a>

## TraceAuto::TraceAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 247 · function

```
TraceAuto::TraceAuto(const char * funcName,const char * prettyFuncName,const std::string & name)
```

AST · строки 247–254

```
249 Инициализирует — : _key(_CreateKeyString(funcName, prettyFuncName, name))
250 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
251 Записывает в _collector значение &TraceCollector::GetInstance()
252 Вызывает _collector->BeginEvent(_key)
253 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-764003"></a>

## TraceAuto::TraceAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 258 · function

```
TraceAuto::TraceAuto(const TfToken & key)
```

AST · строки 258–264

```
259 Инициализирует — : _key(key)
260 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
261 Записывает в _collector значение &TraceCollector::GetInstance()
262 Вызывает _collector->BeginEvent(_key)
263 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-764004"></a>

## TraceAuto::TraceAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 268 · function

```
TraceAuto::TraceAuto(const std::string & key)
```

AST · строки 268–269

```
269 Инициализирует — : TraceAuto(TfToken(key))
269 Пустое тело функции.
```

<a id="sym-764005"></a>

## TraceAuto::TraceAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 273 · prototype

```
TraceAuto::TraceAuto(const TraceAuto &)
```

Явное объявление · строки 273–273

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-764006"></a>

## TraceAuto::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 274 · prototype

```
TraceAuto & TraceAuto::operator =(const TraceAuto &)
```

Явное объявление · строки 274–274

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-764007"></a>

## TraceAuto::TraceAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 278 · prototype

```
TraceAuto::TraceAuto(TraceAuto &&)
```

Явное объявление · строки 278–278

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-764008"></a>

## TraceAuto::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 279 · prototype

```
TraceAuto & TraceAuto::operator =(TraceAuto &&)
```

Явное объявление · строки 279–279

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-764009"></a>

## TraceAuto::~TraceAuto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 283 · function

```
TraceAuto::~TraceAuto()
```

AST · строки 283–287

```
284 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
285 Вызывает _collector->EndEvent(_key)
286 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
```

<a id="sym-764010"></a>

## TraceAuto::_CreateKeyString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 290 · function

```
std::string TraceAuto::_CreateKeyString(const char * funcName,const char * prettyFuncName,const std::string & name)
```

AST · строки 290–299

```
294 Объявляет — std::string key = ArchGetPrettierFunctionName(funcName, prettyFuncName);
295 Обновляет key операцией += с " ["
296 Обновляет key операцией += с name
297 Обновляет key операцией += с "]"
298 Возвращает key
```

<a id="sym-764011"></a>

## TraceCounterHolder::TraceCounterHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 315 · function

```
TraceCounterHolder::TraceCounterHolder(const TraceKey & key)
```

AST · строки 315–316

```
316 Инициализирует — : _key(key)
316 Пустое тело функции.
```

<a id="sym-764012"></a>

## TraceCounterHolder::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 320 · function

```
bool TraceCounterHolder::IsEnabled() const
```

Возвращает результат TraceCollector::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–322

```
321 Возвращает TraceCollector::IsEnabled()
```

<a id="sym-764013"></a>

## TraceCounterHolder::Record

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/trace/trace.h, строка 326 · function

```
void TraceCounterHolder::Record(double value,bool delta)
```

AST · строки 326–332

```
327 Если (delta)
328   Вызывает TraceCollector::GetInstance().RecordCounterDelta(_key, value)
329 Иначе
330   Вызывает TraceCollector::GetInstance().RecordCounterValue(_key, value)
```

<a id="sym-764014"></a>

## Ts_BinaryDataAccess::GetBinaryFormatVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/binary.h, строка 33 · prototype

```
TS_API uint8_t Ts_BinaryDataAccess::GetBinaryFormatVersion(const TsSpline & spline)
```

Реализация для этой записи пока не установлена.

<a id="sym-764015"></a>

## Ts_BinaryDataAccess::GetBinaryData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/binary.h, строка 38 · prototype

```
TS_API void Ts_BinaryDataAccess::GetBinaryData(const TsSpline & spline,std::vector<uint8_t> * buf,const std::unordered_map<TsTime,VtDictionary> ** customDataOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764016"></a>

## Ts_BinaryDataAccess::CreateSplineFromBinaryData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/binary.h, строка 45 · prototype

```
TS_API TsSpline Ts_BinaryDataAccess::CreateSplineFromBinaryData(const std::vector<uint8_t> & buf,std::unordered_map<TsTime,VtDictionary> && customData)
```

Реализация для этой записи пока не установлена.

<a id="sym-764017"></a>

## Ts_BinaryDataAccess::_ParseV1_2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/binary.h, строка 50 · prototype

```
TsSpline Ts_BinaryDataAccess::_ParseV1_2(uint8_t version,const std::vector<uint8_t> & buf,std::unordered_map<TsTime,VtDictionary> && customData)
```

Реализация для этой записи пока не установлена.

<a id="sym-764018"></a>

## TF_CONDITIONALLY_COMPILE_TIME_ENABLED_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/debugCodes.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_CONDITIONALLY_COMPILE_TIME_ENABLED_DEBUG_CODES(false,TS_DEBUG_LOOPS,TS_DEBUG_SAMPLE)
```

[Одноимённые определения макроса](macros.md#macro-1862)

<a id="sym-764019"></a>

## Ts_Eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/eval.h, строка 43 · prototype

```
TS_API std::optional<double> Ts_Eval(const Ts_SplineData * data,TsTime time,Ts_EvalAspect aspect,Ts_EvalLocation location)
```

Реализация для этой записи пока не установлена.

<a id="sym-764020"></a>

## Ts_Breakdown

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/eval.h, строка 67 · prototype

```
TS_API bool Ts_Breakdown(Ts_SplineData * const data,TsTime atTime,bool testOnly,GfInterval * affectedIntervalOut,std::string * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-764021"></a>

## TsKnot::TsKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 56 · prototype

```
TS_API TsKnot::TsKnot()
```

Реализация для этой записи пока не установлена.

<a id="sym-764022"></a>

## TsKnot::TsKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 60 · prototype

```
TS_API TsKnot::TsKnot(TfType valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764023"></a>

## TsKnot::TsKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 69 · prototype

```
TS_API TsKnot::TsKnot(TfType valueType,TsCurveType curveType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764024"></a>

## TsKnot::TsKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 74 · prototype

```
TS_API TsKnot::TsKnot(const TsKnot & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764025"></a>

## TsKnot::TsKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 77 · prototype

```
TS_API TsKnot::TsKnot(TsKnot && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764026"></a>

## TsKnot::~TsKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 80 · prototype

```
TS_API TsKnot::~TsKnot()
```

Реализация для этой записи пока не установлена.

<a id="sym-764027"></a>

## TsKnot::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 83 · prototype

```
TS_API TsKnot & TsKnot::operator =(const TsKnot & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764028"></a>

## TsKnot::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 86 · prototype

```
TS_API TsKnot & TsKnot::operator =(TsKnot && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764029"></a>

## TsKnot::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 89 · prototype

```
TS_API bool TsKnot::operator ==(const TsKnot & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764030"></a>

## TsKnot::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 92 · prototype

```
TS_API bool TsKnot::operator !=(const TsKnot & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764031"></a>

## TsKnot::SetTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 99 · prototype

```
TS_API bool TsKnot::SetTime(TsTime time)
```

Реализация для этой записи пока не установлена.

<a id="sym-764032"></a>

## TsKnot::GetTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 103 · prototype

```
TS_API TsTime TsKnot::GetTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764033"></a>

## TsKnot::SetNextInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 111 · prototype

```
TS_API bool TsKnot::SetNextInterpolation(TsInterpMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-764034"></a>

## TsKnot::GetNextInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 114 · prototype

```
TS_API TsInterpMode TsKnot::GetNextInterpolation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764035"></a>

## TsKnot::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 121 · prototype

```
TS_API TfType TsKnot::GetValueType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764036"></a>

## TsKnot::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 124 · prototype

```
bool TsKnot::IsHolding() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764089)

<a id="sym-764037"></a>

## TsKnot::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 127 · prototype

```
TS_API bool TsKnot::SetValue(VtValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764038"></a>

## TsKnot::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 131 · prototype

```
bool TsKnot::SetValue(const T value)
```

[Разбор связанной реализации](symbols-0765.md#sym-764090)

<a id="sym-764039"></a>

## TsKnot::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 135 · prototype

```
TS_API bool TsKnot::GetValue(VtValue * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764040"></a>

## TsKnot::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 139 · prototype

```
bool TsKnot::GetValue(T * valueOut) const
```

[Разбор связанной реализации](symbols-0765.md#sym-764091)

<a id="sym-764041"></a>

## TsKnot::IsDualValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 147 · prototype

```
TS_API bool TsKnot::IsDualValued() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764042"></a>

## TsKnot::SetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 150 · prototype

```
TS_API bool TsKnot::SetPreValue(VtValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764043"></a>

## TsKnot::SetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 154 · prototype

```
bool TsKnot::SetPreValue(const T value)
```

[Разбор связанной реализации](symbols-0765.md#sym-764092)

<a id="sym-764044"></a>

## TsKnot::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 158 · prototype

```
TS_API bool TsKnot::GetPreValue(VtValue * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764045"></a>

## TsKnot::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 162 · prototype

```
bool TsKnot::GetPreValue(T * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764046"></a>

## TsKnot::ClearPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 166 · prototype

```
TS_API bool TsKnot::ClearPreValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-764047"></a>

## TsKnot::SetCurveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 179 · prototype

```
TS_API bool TsKnot::SetCurveType(TsCurveType curveType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764048"></a>

## TsKnot::GetCurveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 182 · prototype

```
TS_API TsCurveType TsKnot::GetCurveType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764049"></a>

## TsKnot::SetPreTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 198 · prototype

```
TS_API bool TsKnot::SetPreTanWidth(TsTime width)
```

Реализация для этой записи пока не установлена.

<a id="sym-764050"></a>

## TsKnot::GetPreTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 201 · prototype

```
TS_API TsTime TsKnot::GetPreTanWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764051"></a>

## TsKnot::SetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 204 · prototype

```
TS_API bool TsKnot::SetPreTanSlope(VtValue slope)
```

Реализация для этой записи пока не установлена.

<a id="sym-764052"></a>

## TsKnot::SetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 207 · prototype

```
bool TsKnot::SetPreTanSlope(T slope)
```

Реализация для этой записи пока не установлена.

<a id="sym-764053"></a>

## TsKnot::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 210 · prototype

```
TS_API bool TsKnot::GetPreTanSlope(VtValue * slopeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764054"></a>

## TsKnot::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 213 · prototype

```
bool TsKnot::GetPreTanSlope(T * slopeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764055"></a>

## TsKnot::SetPreTanAlgorithm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 224 · prototype

```
TS_API bool TsKnot::SetPreTanAlgorithm(TsTangentAlgorithm algorithm)
```

Реализация для этой записи пока не установлена.

<a id="sym-764056"></a>

## TsKnot::GetPreTanAlgorithm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 228 · prototype

```
TS_API TsTangentAlgorithm TsKnot::GetPreTanAlgorithm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764057"></a>

## TsKnot::SetPostTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 235 · prototype

```
TS_API bool TsKnot::SetPostTanWidth(TsTime width)
```

Реализация для этой записи пока не установлена.

<a id="sym-764058"></a>

## TsKnot::GetPostTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 238 · prototype

```
TS_API TsTime TsKnot::GetPostTanWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764059"></a>

## TsKnot::SetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 241 · prototype

```
TS_API bool TsKnot::SetPostTanSlope(VtValue slope)
```

Реализация для этой записи пока не установлена.

<a id="sym-764060"></a>

## TsKnot::SetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 244 · prototype

```
bool TsKnot::SetPostTanSlope(T slope)
```

Реализация для этой записи пока не установлена.

<a id="sym-764061"></a>

## TsKnot::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 247 · prototype

```
TS_API bool TsKnot::GetPostTanSlope(VtValue * slopeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764062"></a>

## TsKnot::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 250 · prototype

```
bool TsKnot::GetPostTanSlope(T * slopeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764063"></a>

## TsKnot::SetPostTanAlgorithm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 261 · prototype

```
TS_API bool TsKnot::SetPostTanAlgorithm(TsTangentAlgorithm algorithm)
```

Реализация для этой записи пока не установлена.

<a id="sym-764064"></a>

## TsKnot::GetPostTanAlgorithm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 265 · prototype

```
TS_API TsTangentAlgorithm TsKnot::GetPostTanAlgorithm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764065"></a>

## TsKnot::UpdateTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 294 · prototype

```
TS_API bool TsKnot::UpdateTangents(const std::optional<TsKnot> prevKnot,const std::optional<TsKnot> nextKnot,TsCurveType curveType=TsCurveTypeBezier)
```

Реализация для этой записи пока не установлена.

<a id="sym-764066"></a>

## TsKnot::SetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 314 · prototype

```
TS_API bool TsKnot::SetCustomData(VtDictionary customData)
```

Реализация для этой записи пока не установлена.

<a id="sym-764067"></a>

## TsKnot::GetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 318 · prototype

```
TS_API VtDictionary TsKnot::GetCustomData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764068"></a>

## TsKnot::SetCustomDataByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 321 · prototype

```
TS_API bool TsKnot::SetCustomDataByKey(const std::string & keyPath,VtValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764069"></a>

## TsKnot::GetCustomDataByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 326 · prototype

```
TS_API VtValue TsKnot::GetCustomDataByKey(const std::string & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764070"></a>

## TsKnot::IsC0Continuous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 335 · prototype

```
TS_API bool TsKnot::IsC0Continuous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764071"></a>

## TsKnot::IsG1Continuous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 339 · prototype

```
TS_API bool TsKnot::IsG1Continuous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764072"></a>

## TsKnot::IsC1Continuous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 343 · prototype

```
TS_API bool TsKnot::IsC1Continuous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764073"></a>

## TsKnot::TsKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 354 · prototype

```
TsKnot::TsKnot(Ts_KnotData * data,TfType valueType,VtDictionary && customData)
```

Комментарий исходника

```
Constructor for copying knot data from SplineData.  The data has been
copied for us, and we take ownership of it.
```

<a id="sym-764074"></a>

## TsKnot::_GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 360 · function

```
Ts_KnotData * TsKnot::_GetData()
```

AST · строки 360–360

```
360 Возвращает _data
```

<a id="sym-764075"></a>

## TsKnot::_GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 361 · function

```
const Ts_KnotData * TsKnot::_GetData() const
```

AST · строки 361–361

```
361 Возвращает _data
```

<a id="sym-764076"></a>

## TsKnot::_CheckInParam

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 365 · prototype

```
bool TsKnot::_CheckInParam(T value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764077"></a>

## TsKnot::_CheckOutParam

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 368 · prototype

```
bool TsKnot::_CheckOutParam(T * valueOut) const
```

[Разбор связанной реализации](symbols-0765.md#sym-764086)

<a id="sym-764078"></a>

## TsKnot::_CheckSetWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 370 · prototype

```
bool TsKnot::_CheckSetWidth(TsTime width) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764079"></a>

## TsKnot::_CheckInParamVt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 371 · prototype

```
bool TsKnot::_CheckInParamVt(VtValue value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764080"></a>

## TsKnot::_CheckOutParamVt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 372 · prototype

```
bool TsKnot::_CheckOutParamVt(VtValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764081"></a>

## TsKnot::_TypedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 375 · prototype

```
Ts_TypedKnotData<T> * TsKnot::_TypedData() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764087)

<a id="sym-764082"></a>

## TsKnot::_ConstTypedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 378 · prototype

```
const Ts_TypedKnotData<T> * TsKnot::_ConstTypedData() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764088)

<a id="sym-764083"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 401 · prototype

```
TS_API std::ostream & operator <<(std::ostream & out,const TsKnot & knot)
```

Реализация для этой записи пока не установлена.

<a id="sym-764084"></a>

## TsTypedKnot::TsTypedKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 427 · function

```
TsTypedKnot::TsTypedKnot()
```

AST · строки 427–427

```
427 Инициализирует — : TsKnot(Ts_GetType<T>())
427 Пустое тело функции.
```

<a id="sym-764085"></a>

## TsKnot::_CheckInParam

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 457 · function

```
TF_PP_SEQ_FOR_EACH (_MAKE_CLAUSE,~,TS_SPLINE_SUPPORTED_VALUE_TYPES)bool TsKnot::_CheckInParam(const T value) const
```

AST · строки 457–484

```
459 Если (!Ts_IsSupportedValueType<T>::value)
461   Операция — static_assert(Ts_IsSupportedValueType<T>::value, "Cannot pass non-floating-point type as T-typed knot parameter");
463   Возвращает false
465 Иначе
467   Если (GetValueType() != Ts_GetType<T>())
469     Вызывает TF_CODING_ERROR( "Cannot set '%s' value into knot of type '%s'", Ts_GetType<T>().GetTypeName().c_str(), GetValueType().GetTypeName().c_str())
473     Возвращает false
476   Если (!Ts_IsFinite(value))
478     Вызывает TF_CODING_ERROR("Set values must be finite.")
479     Возвращает false
482   Возвращает true
```

<a id="sym-764086"></a>

## TsKnot::_CheckOutParam

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 487 · function

```
bool TsKnot::_CheckOutParam(T * valueOut) const
```

AST · строки 487–514

```
489 Если (!Ts_IsSupportedValueType<T>::value)
491   Операция — static_assert(Ts_IsSupportedValueType<T>::value, "Cannot pass non-floating-point type as T-typed knot parameter");
493   Возвращает false
495 Иначе
497   Если (!valueOut)
499     Вызывает TF_CODING_ERROR("Null pointer")
500     Возвращает false
503   Если (GetValueType() != Ts_GetType<T>())
505     Вызывает TF_CODING_ERROR( "Cannot read from knot of type '%s' into '%s'", GetValueType().GetTypeName().c_str(), Ts_GetType<T>().GetTypeName().c_str())
509     Возвращает false
512   Возвращает true
```

<a id="sym-764087"></a>

## TsKnot::_TypedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 518 · function

```
Ts_TypedKnotData<T> * TsKnot::_TypedData() const
```

AST · строки 518–521

```
520 Возвращает static_cast<Ts_TypedKnotData<T>*>(_data)
```

<a id="sym-764088"></a>

## TsKnot::_ConstTypedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 525 · function

```
const Ts_TypedKnotData<T> * TsKnot::_ConstTypedData() const
```

AST · строки 525–528

```
527 Возвращает static_cast<const Ts_TypedKnotData<T>*>(_data)
```

<a id="sym-764089"></a>

## TsKnot::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 534 · function

```
bool TsKnot::IsHolding() const
```

AST · строки 534–537

```
536 Возвращает GetValueType() == Ts_GetType<T>()
```

<a id="sym-764090"></a>

## TsKnot::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 540 · function

```
bool TsKnot::SetValue(const T value)
```

AST · строки 540–549

```
542 Если (!_CheckInParam(value))
544   Возвращает false
547 Записывает в _TypedData<T>()->value значение value
548 Возвращает true
```

<a id="sym-764091"></a>

## TsKnot::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 552 · function

```
bool TsKnot::GetValue(T * valueOut) const
```

AST · строки 552–561

```
554 Если (!_CheckOutParam(valueOut))
556   Возвращает false
559 Записывает в *valueOut значение _ConstTypedData<T>()->value
560 Возвращает true
```

<a id="sym-764092"></a>

## TsKnot::SetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 564 · function

```
bool TsKnot::SetPreValue(const T value)
```

AST · строки 564–574

```
566 Если (!_CheckInParam(value))
568   Возвращает false
571 Записывает в _data->dualValued значение true
572 Записывает в _TypedData<T>()->preValue значение value
573 Возвращает true
```

<a id="sym-764093"></a>

## TsKnot::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 577 · function

```
bool TsKnot::GetPreValue(T * const valueOut) const
```

AST · строки 577–594

```
579 Если (!_CheckOutParam(valueOut))
581   Возвращает false
584 Если (_data->dualValued)
586   Записывает в *valueOut значение _ConstTypedData<T>()->preValue
588 Иначе
590   Записывает в *valueOut значение _ConstTypedData<T>()->value
593 Возвращает true
```

<a id="sym-764094"></a>

## TsKnot::SetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 600 · function

```
bool TsKnot::SetPreTanSlope(const T slope)
```

AST · строки 600–609

```
602 Если (!_CheckInParam(slope))
604   Возвращает false
607 Записывает в _TypedData<T>()->preTanSlope значение slope
608 Возвращает true
```

<a id="sym-764095"></a>

## TsKnot::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 612 · function

```
bool TsKnot::GetPreTanSlope(T * const slopeOut) const
```

AST · строки 612–621

```
614 Если (!_CheckOutParam(slopeOut))
616   Возвращает false
619 Записывает в *slopeOut значение _ConstTypedData<T>()->GetPreTanSlope()
620 Возвращает true
```

<a id="sym-764096"></a>

## TsKnot::SetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 627 · function

```
bool TsKnot::SetPostTanSlope(const T slope)
```

AST · строки 627–636

```
629 Если (!_CheckInParam(slope))
631   Возвращает false
634 Записывает в _TypedData<T>()->postTanSlope значение slope
635 Возвращает true
```

<a id="sym-764097"></a>

## TsKnot::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knot.h, строка 639 · function

```
bool TsKnot::GetPostTanSlope(T * const slopeOut) const
```

AST · строки 639–648

```
641 Если (!_CheckOutParam(slopeOut))
643   Возвращает false
646 Записывает в *slopeOut значение _ConstTypedData<T>()->GetPostTanSlope()
647 Возвращает true
```

<a id="sym-764098"></a>

## Ts_KnotData::Ts_KnotData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 69 · prototype

```
Ts_KnotData::Ts_KnotData()
```

Комментарий исходника

```
Typically used by Create(), but can be invoked directly for clients that
don't care about the value dimension, and instantiate this struct without
subclassing.
```

<a id="sym-764099"></a>

## Ts_KnotData::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 72 · prototype

```
Ts_KnotData * Ts_KnotData::Create(TfType valueType)
```

Комментарий исходника

```
Creates an appropriately subtyped instance on the heap.
```

<a id="sym-764100"></a>

## Ts_KnotData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 75 · prototype

```
bool Ts_KnotData::operator ==(const Ts_KnotData & other) const
```

Комментарий исходника

```
Compares two KnotData structs.  Ignores subclasses.
```

<a id="sym-764101"></a>

## Ts_KnotData::GetPreTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 80 · function

```
TsTime Ts_KnotData::GetPreTanWidth() const
```

AST · строки 80–83

```
82 Возвращает preTanWidth
```

<a id="sym-764102"></a>

## Ts_KnotData::GetPostTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 85 · function

```
TsTime Ts_KnotData::GetPostTanWidth() const
```

AST · строки 85–88

```
87 Возвращает postTanWidth
```

<a id="sym-764103"></a>

## Ts_KnotData::SetPreTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 90 · function

```
void Ts_KnotData::SetPreTanWidth(const TsTime width)
```

Выполняет присваивание preTanWidth из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в preTanWidth значение width
```

<a id="sym-764104"></a>

## Ts_KnotData::SetPostTanWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 95 · function

```
void Ts_KnotData::SetPostTanWidth(const TsTime width)
```

Выполняет присваивание postTanWidth из width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в postTanWidth значение width
```

<a id="sym-764105"></a>

## Ts_TypedKnotData::Ts_TypedKnotData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 146 · prototype

```
Ts_TypedKnotData::Ts_TypedKnotData()
```

[Разбор связанной реализации](symbols-0765.md#sym-764144)

<a id="sym-764106"></a>

## Ts_TypedKnotData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 148 · prototype

```
bool Ts_TypedKnotData::operator ==(const Ts_TypedKnotData<T> & other) const
```

[Разбор связанной реализации](symbols-0765.md#sym-764145)

<a id="sym-764107"></a>

## Ts_TypedKnotData::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 152 · prototype

```
T Ts_TypedKnotData::GetPreValue() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764146)

Комментарий исходника

```
Helpers that switch on flags.
```

<a id="sym-764108"></a>

## Ts_TypedKnotData::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 153 · prototype

```
T Ts_TypedKnotData::GetPreTanSlope() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764147)

<a id="sym-764109"></a>

## Ts_TypedKnotData::GetPreTanHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 154 · prototype

```
T Ts_TypedKnotData::GetPreTanHeight() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764148)

<a id="sym-764110"></a>

## Ts_TypedKnotData::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 155 · prototype

```
T Ts_TypedKnotData::GetPostTanSlope() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764149)

<a id="sym-764111"></a>

## Ts_TypedKnotData::GetPostTanHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 156 · prototype

```
T Ts_TypedKnotData::GetPostTanHeight() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764150)

<a id="sym-764112"></a>

## Ts_TypedKnotData::UpdateTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 162 · prototype

```
TS_API bool Ts_TypedKnotData::UpdateTangents(const Ts_TypedKnotData<T> * prevData,const Ts_TypedKnotData<T> * nextData,const TsCurveType curveType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764113"></a>

## Ts_TypedKnotData::_UpdateTangent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 168 · prototype

```
TS_API bool Ts_TypedKnotData::_UpdateTangent(const Ts_TypedKnotData<T> * prevData,const Ts_TypedKnotData<T> * nextData,TsCurveType curveType,bool updatePre)
```

Реализация для этой записи пока не установлена.

<a id="sym-764114"></a>

## Ts_TypedKnotData::_UpdateTangentAutoEase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 174 · prototype

```
TS_API bool Ts_TypedKnotData::_UpdateTangentAutoEase(const Ts_TypedKnotData<T> * prevData,const Ts_TypedKnotData<T> * nextData,bool updatePre)
```

Реализация для этой записи пока не установлена.

<a id="sym-764115"></a>

## Ts_KnotDataProxy::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 204 · prototype

```
std::unique_ptr<Ts_KnotDataProxy> Ts_KnotDataProxy::Create(Ts_KnotData * data,TfType valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764116"></a>

## Ts_KnotDataProxy::~Ts_KnotDataProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 206 · prototype

```
Ts_KnotDataProxy::~Ts_KnotDataProxy()
```

Реализация для этой записи пока не установлена.

<a id="sym-764117"></a>

## Ts_KnotDataProxy::CloneData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 208 · prototype

```
Ts_KnotData * Ts_KnotDataProxy::CloneData() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764118"></a>

## Ts_KnotDataProxy::DeleteData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 209 · prototype

```
void Ts_KnotDataProxy::DeleteData()
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764119"></a>

## Ts_KnotDataProxy::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 211 · prototype

```
TfType Ts_KnotDataProxy::GetValueType() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764120"></a>

## Ts_KnotDataProxy::IsDataEqualTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 212 · prototype

```
bool Ts_KnotDataProxy::IsDataEqualTo(const Ts_KnotData & other) const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764121"></a>

## Ts_KnotDataProxy::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 214 · prototype

```
void Ts_KnotDataProxy::SetValue(VtValue value)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764122"></a>

## Ts_KnotDataProxy::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 215 · prototype

```
void Ts_KnotDataProxy::GetValue(VtValue * valueOut) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764123"></a>

## Ts_KnotDataProxy::SetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 216 · prototype

```
void Ts_KnotDataProxy::SetPreValue(VtValue value)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764124"></a>

## Ts_KnotDataProxy::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 217 · prototype

```
void Ts_KnotDataProxy::GetPreValue(VtValue * valueOut) const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764125"></a>

## Ts_KnotDataProxy::SetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 219 · prototype

```
void Ts_KnotDataProxy::SetPreTanSlope(VtValue slope)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764126"></a>

## Ts_KnotDataProxy::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 220 · prototype

```
void Ts_KnotDataProxy::GetPreTanSlope(VtValue * slopeOut) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764127"></a>

## Ts_KnotDataProxy::SetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 221 · prototype

```
void Ts_KnotDataProxy::SetPostTanSlope(VtValue slope)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764128"></a>

## Ts_KnotDataProxy::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 222 · prototype

```
void Ts_KnotDataProxy::GetPostTanSlope(VtValue * slopeOut) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764129"></a>

## Ts_KnotDataProxy::UpdateTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 224 · prototype

```
bool Ts_KnotDataProxy::UpdateTangents(const Ts_KnotDataProxy * prevProxy,const Ts_KnotDataProxy * nextProxy,const TsCurveType curveType)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764130"></a>

## Ts_TypedKnotDataProxy::Ts_TypedKnotDataProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 237 · prototype

```
Ts_TypedKnotDataProxy::Ts_TypedKnotDataProxy(Ts_TypedKnotData<T> * data)
```

[Разбор связанной реализации](symbols-0765.md#sym-764151)

<a id="sym-764131"></a>

## Ts_TypedKnotDataProxy::CloneData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 239 · prototype

```
Ts_KnotData * Ts_TypedKnotDataProxy::CloneData() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764152)

<a id="sym-764132"></a>

## Ts_TypedKnotDataProxy::DeleteData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 240 · prototype

```
void Ts_TypedKnotDataProxy::DeleteData()
```

[Разбор связанной реализации](symbols-0765.md#sym-764153)

<a id="sym-764133"></a>

## Ts_TypedKnotDataProxy::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 242 · prototype

```
TfType Ts_TypedKnotDataProxy::GetValueType() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764154)

<a id="sym-764134"></a>

## Ts_TypedKnotDataProxy::IsDataEqualTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 243 · prototype

```
bool Ts_TypedKnotDataProxy::IsDataEqualTo(const Ts_KnotData & other) const
```

[Разбор связанной реализации](symbols-0765.md#sym-764155)

<a id="sym-764135"></a>

## Ts_TypedKnotDataProxy::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 245 · prototype

```
void Ts_TypedKnotDataProxy::SetValue(VtValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764136"></a>

## Ts_TypedKnotDataProxy::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 246 · prototype

```
void Ts_TypedKnotDataProxy::GetValue(VtValue * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764137"></a>

## Ts_TypedKnotDataProxy::SetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 247 · prototype

```
void Ts_TypedKnotDataProxy::SetPreValue(VtValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764138"></a>

## Ts_TypedKnotDataProxy::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 248 · prototype

```
void Ts_TypedKnotDataProxy::GetPreValue(VtValue * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764139"></a>

## Ts_TypedKnotDataProxy::SetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 250 · prototype

```
void Ts_TypedKnotDataProxy::SetPreTanSlope(VtValue slope)
```

Реализация для этой записи пока не установлена.

<a id="sym-764140"></a>

## Ts_TypedKnotDataProxy::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 251 · prototype

```
void Ts_TypedKnotDataProxy::GetPreTanSlope(VtValue * slopeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764141"></a>

## Ts_TypedKnotDataProxy::SetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 252 · prototype

```
void Ts_TypedKnotDataProxy::SetPostTanSlope(VtValue slope)
```

Реализация для этой записи пока не установлена.

<a id="sym-764142"></a>

## Ts_TypedKnotDataProxy::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 253 · prototype

```
void Ts_TypedKnotDataProxy::GetPostTanSlope(VtValue * slopeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764143"></a>

## Ts_TypedKnotDataProxy::UpdateTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 255 · prototype

```
bool Ts_TypedKnotDataProxy::UpdateTangents(const Ts_KnotDataProxy * prevProxy,const Ts_KnotDataProxy * nextProxy,const TsCurveType curveType)
```

[Разбор связанной реализации](symbols-0765.md#sym-764164)

<a id="sym-764144"></a>

## Ts_TypedKnotData::Ts_TypedKnotData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 268 · function

```
Ts_TypedKnotData::Ts_TypedKnotData()
```

AST · строки 268–275

```
269 Инициализирует — : Ts_KnotData(), value(T()), preValue(T()), preTanSlope(T()), postTanSlope(T())
274 Пустое тело функции.
```

<a id="sym-764145"></a>

## Ts_TypedKnotData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 284 · function

```
bool Ts_TypedKnotData::operator ==(const Ts_TypedKnotData<T> & other) const
```

AST · строки 284–305

```
287 Вызывает COMP(time)
288 Вызывает COMP(preTanWidth)
289 Вызывает COMP(postTanWidth)
290 Вызывает COMP(dualValued)
291 Вызывает COMP(nextInterp)
296 Вызывает COMP(value)
297 Вызывает COMP(preValue)
298 Вызывает COMP(preTanSlope)
299 Вызывает COMP(postTanSlope)
301 Вызывает COMP(preTanAlgorithm)
302 Вызывает COMP(postTanAlgorithm)
304 Возвращает true
```

<a id="sym-764146"></a>

## Ts_TypedKnotData::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 310 · function

```
T Ts_TypedKnotData::GetPreValue() const
```

AST · строки 310–313

```
312 Возвращает (dualValued ? preValue : value)
```

<a id="sym-764147"></a>

## Ts_TypedKnotData::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 316 · function

```
T Ts_TypedKnotData::GetPreTanSlope() const
```

AST · строки 316–319

```
318 Возвращает preTanSlope
```

<a id="sym-764148"></a>

## Ts_TypedKnotData::GetPreTanHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 322 · function

```
T Ts_TypedKnotData::GetPreTanHeight() const
```

AST · строки 322–325

```
324 Возвращает -preTanWidth * preTanSlope
```

<a id="sym-764149"></a>

## Ts_TypedKnotData::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 328 · function

```
T Ts_TypedKnotData::GetPostTanSlope() const
```

AST · строки 328–331

```
330 Возвращает postTanSlope
```

<a id="sym-764150"></a>

## Ts_TypedKnotData::GetPostTanHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 334 · function

```
T Ts_TypedKnotData::GetPostTanHeight() const
```

AST · строки 334–337

```
336 Возвращает postTanWidth * postTanSlope
```

<a id="sym-764151"></a>

## Ts_TypedKnotDataProxy::Ts_TypedKnotDataProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 343 · function

```
Ts_TypedKnotDataProxy::Ts_TypedKnotDataProxy(Ts_TypedKnotData<T> * data)
```

AST · строки 343–347

```
345 Инициализирует — : _data(data)
346 Пустое тело функции.
```

<a id="sym-764152"></a>

## Ts_TypedKnotDataProxy::CloneData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 350 · function

```
Ts_KnotData * Ts_TypedKnotDataProxy::CloneData() const
```

AST · строки 350–353

```
352 Возвращает new Ts_TypedKnotData<T>(*_data)
```

<a id="sym-764153"></a>

## Ts_TypedKnotDataProxy::DeleteData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 356 · function

```
void Ts_TypedKnotDataProxy::DeleteData()
```

AST · строки 356–359

```
358 Операция — delete _data
```

<a id="sym-764154"></a>

## Ts_TypedKnotDataProxy::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 362 · function

```
TfType Ts_TypedKnotDataProxy::GetValueType() const
```

AST · строки 362–365

```
364 Возвращает Ts_GetType<T>()
```

<a id="sym-764155"></a>

## Ts_TypedKnotDataProxy::IsDataEqualTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 368 · function

```
bool Ts_TypedKnotDataProxy::IsDataEqualTo(const Ts_KnotData & other) const
```

AST · строки 368–375

```
371 Объявляет — const Ts_TypedKnotData<T> *typedOther = static_cast<const Ts_TypedKnotData<T>*>(&other);
374 Возвращает *_data == *typedOther
```

<a id="sym-764156"></a>

## Ts_TypedKnotDataProxy::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 378 · function

```
void Ts_TypedKnotDataProxy::SetValue(const VtValue value)
```

AST · строки 378–382

```
381 Записывает в _data->value значение value.UncheckedGet<T>()
```

<a id="sym-764157"></a>

## Ts_TypedKnotDataProxy::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 385 · function

```
void Ts_TypedKnotDataProxy::GetValue(VtValue * const valueOut) const
```

AST · строки 385–389

```
388 Записывает в *valueOut значение VtValue(_data->value)
```

<a id="sym-764158"></a>

## Ts_TypedKnotDataProxy::SetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 392 · function

```
void Ts_TypedKnotDataProxy::SetPreValue(const VtValue value)
```

AST · строки 392–396

```
395 Записывает в _data->preValue значение value.UncheckedGet<T>()
```

<a id="sym-764159"></a>

## Ts_TypedKnotDataProxy::GetPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 399 · function

```
void Ts_TypedKnotDataProxy::GetPreValue(VtValue * const valueOut) const
```

AST · строки 399–403

```
402 Записывает в *valueOut значение VtValue(_data->preValue)
```

<a id="sym-764160"></a>

## Ts_TypedKnotDataProxy::SetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 406 · function

```
void Ts_TypedKnotDataProxy::SetPreTanSlope(const VtValue slope)
```

AST · строки 406–410

```
409 Записывает в _data->preTanSlope значение slope.UncheckedGet<T>()
```

<a id="sym-764161"></a>

## Ts_TypedKnotDataProxy::GetPreTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 413 · function

```
void Ts_TypedKnotDataProxy::GetPreTanSlope(VtValue * const slopeOut) const
```

AST · строки 413–417

```
416 Записывает в *slopeOut значение VtValue(_data->GetPreTanSlope())
```

<a id="sym-764162"></a>

## Ts_TypedKnotDataProxy::SetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 420 · function

```
void Ts_TypedKnotDataProxy::SetPostTanSlope(const VtValue slope)
```

AST · строки 420–424

```
423 Записывает в _data->postTanSlope значение slope.UncheckedGet<T>()
```

<a id="sym-764163"></a>

## Ts_TypedKnotDataProxy::GetPostTanSlope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 427 · function

```
void Ts_TypedKnotDataProxy::GetPostTanSlope(VtValue * const slopeOut) const
```

AST · строки 427–431

```
430 Записывает в *slopeOut значение VtValue(_data->GetPostTanSlope())
```

<a id="sym-764164"></a>

## Ts_TypedKnotDataProxy::UpdateTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotData.h, строка 434 · function

```
bool Ts_TypedKnotDataProxy::UpdateTangents(const Ts_KnotDataProxy * prevProxy,const Ts_KnotDataProxy * nextProxy,const TsCurveType curveType)
```

AST · строки 434–451

```
439 Объявляет — const Ts_TypedKnotDataProxy<T>* prevTypedProxy = dynamic_cast<const Ts_TypedKnotDataProxy<T>*>(prevProxy);
441 Объявляет — const Ts_TypedKnotData<T>* prevData = (prevTypedProxy ? prevTypedProxy->_data : nullptr);
444 Объявляет — const Ts_TypedKnotDataProxy<T>* nextTypedProxy = dynamic_cast<const Ts_TypedKnotDataProxy<T>*>(nextProxy);
446 Объявляет — const Ts_TypedKnotData<T>* nextData = (nextTypedProxy ? nextTypedProxy->_data : nullptr);
450 Возвращает _data->UpdateTangents(prevData, nextData, curveType)
```

<a id="sym-764165"></a>

## TsKnotMap::TsKnotMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 51 · prototype

```
TS_API TsKnotMap::TsKnotMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-764166"></a>

## TsKnotMap::TsKnotMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 54 · prototype

```
TS_API TsKnotMap::TsKnotMap(std::initializer_list<TsKnot> knots)
```

Реализация для этой записи пока не установлена.

<a id="sym-764167"></a>

## TsKnotMap::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 57 · prototype

```
TS_API bool TsKnotMap::operator ==(const TsKnotMap & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764168"></a>

## TsKnotMap::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 60 · prototype

```
TS_API bool TsKnotMap::operator !=(const TsKnotMap & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764169"></a>

## TsKnotMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 70 · prototype

```
TS_API iterator TsKnotMap::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-764170"></a>

## TsKnotMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 73 · prototype

```
TS_API const_iterator TsKnotMap::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764171"></a>

## TsKnotMap::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 76 · prototype

```
TS_API const_iterator TsKnotMap::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764172"></a>

## TsKnotMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 79 · prototype

```
TS_API iterator TsKnotMap::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-764173"></a>

## TsKnotMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 82 · prototype

```
TS_API const_iterator TsKnotMap::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764174"></a>

## TsKnotMap::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 85 · prototype

```
TS_API const_iterator TsKnotMap::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764175"></a>

## TsKnotMap::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 88 · prototype

```
TS_API reverse_iterator TsKnotMap::rbegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-764176"></a>

## TsKnotMap::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 91 · prototype

```
TS_API const_reverse_iterator TsKnotMap::rbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764177"></a>

## TsKnotMap::crbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 94 · prototype

```
TS_API const_reverse_iterator TsKnotMap::crbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764178"></a>

## TsKnotMap::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 97 · prototype

```
TS_API reverse_iterator TsKnotMap::rend()
```

Реализация для этой записи пока не установлена.

<a id="sym-764179"></a>

## TsKnotMap::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 100 · prototype

```
TS_API const_reverse_iterator TsKnotMap::rend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764180"></a>

## TsKnotMap::crend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 103 · prototype

```
TS_API const_reverse_iterator TsKnotMap::crend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764181"></a>

## TsKnotMap::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 113 · prototype

```
TS_API size_t TsKnotMap::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764182"></a>

## TsKnotMap::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 116 · prototype

```
TS_API bool TsKnotMap::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764183"></a>

## TsKnotMap::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 119 · prototype

```
TS_API void TsKnotMap::reserve(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-764184"></a>

## TsKnotMap::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 129 · prototype

```
TS_API void TsKnotMap::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-764185"></a>

## TsKnotMap::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 132 · prototype

```
TS_API void TsKnotMap::swap(TsKnotMap & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764186"></a>

## TsKnotMap::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 139 · prototype

```
TS_API std::pair<iterator,bool> TsKnotMap::insert(const TsKnot & knot)
```

Реализация для этой записи пока не установлена.

<a id="sym-764187"></a>

## TsKnotMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 144 · prototype

```
TS_API size_t TsKnotMap::erase(TsTime time)
```

Реализация для этой записи пока не установлена.

<a id="sym-764188"></a>

## TsKnotMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 148 · prototype

```
TS_API iterator TsKnotMap::erase(iterator i)
```

Реализация для этой записи пока не установлена.

<a id="sym-764189"></a>

## TsKnotMap::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 152 · prototype

```
TS_API iterator TsKnotMap::erase(iterator first,iterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-764190"></a>

## TsKnotMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 163 · prototype

```
TS_API iterator TsKnotMap::find(TsTime time)
```

Реализация для этой записи пока не установлена.

<a id="sym-764191"></a>

## TsKnotMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 167 · prototype

```
TS_API const_iterator TsKnotMap::find(TsTime time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764192"></a>

## TsKnotMap::lower_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 173 · prototype

```
TS_API iterator TsKnotMap::lower_bound(TsTime time)
```

Реализация для этой записи пока не установлена.

<a id="sym-764193"></a>

## TsKnotMap::lower_bound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 177 · prototype

```
TS_API const_iterator TsKnotMap::lower_bound(TsTime time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764194"></a>

## TsKnotMap::FindClosest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 187 · prototype

```
TS_API iterator TsKnotMap::FindClosest(TsTime time)
```

Реализация для этой записи пока не установлена.

<a id="sym-764195"></a>

## TsKnotMap::FindClosest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 191 · prototype

```
TS_API const_iterator TsKnotMap::FindClosest(TsTime time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764196"></a>

## TsKnotMap::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 195 · prototype

```
TS_API TfType TsKnotMap::GetValueType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764197"></a>

## TsKnotMap::GetTimeSpan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 200 · prototype

```
TS_API GfInterval TsKnotMap::GetTimeSpan() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764198"></a>

## TsKnotMap::HasCurveSegments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 204 · prototype

```
TS_API bool TsKnotMap::HasCurveSegments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764199"></a>

## TsKnotMap::TsKnotMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 213 · prototype

```
TS_API TsKnotMap::TsKnotMap(const Ts_SplineData * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-764200"></a>

## TsKnotMap::TsKnotMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/knotMap.h, строка 218 · prototype

```
TS_API TsKnotMap::TsKnotMap(const Ts_SplineData * data,const GfInterval & interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-764201"></a>

## TsAntiRegressionAuthoringSelector::TsAntiRegressionAuthoringSelector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/raii.h, строка 27 · prototype

```
TsAntiRegressionAuthoringSelector::TsAntiRegressionAuthoringSelector(TsAntiRegressionMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-764202"></a>

## TsEditBehaviorBlock::TsEditBehaviorBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/raii.h, строка 50 · prototype

```
TsEditBehaviorBlock::TsEditBehaviorBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-764203"></a>

## TF_DEFINE_STACKED

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/raii.h, строка 55 · function

```
TF_DEFINE_STACKED(TsEditBehaviorBlock,true,TS_API)
```

AST · строки 55–58

```
57 Пустое тело функции.
```

<a id="sym-764204"></a>

## TsRegressionPreventer::SetResult::GetDebugDescription

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 85 · prototype

```
TS_API std::string TsRegressionPreventer::SetResult::GetDebugDescription(int precision=6) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764205"></a>

## TsRegressionPreventer::TsRegressionPreventer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 97 · prototype

```
TS_API TsRegressionPreventer::TsRegressionPreventer(TsSpline * spline,TsTime activeKnotTime,bool limit=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-764206"></a>

## TsRegressionPreventer::TsRegressionPreventer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 107 · prototype

```
TS_API TsRegressionPreventer::TsRegressionPreventer(TsSpline * spline,TsTime activeKnotTime,InteractiveMode mode,bool limit=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-764207"></a>

## TsRegressionPreventer::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 147 · prototype

```
TS_API bool TsRegressionPreventer::Set(const TsKnot & proposedActiveKnot,SetResult * resultOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-764208"></a>

## TsRegressionPreventer::TsRegressionPreventer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 166 · prototype

```
TsRegressionPreventer::TsRegressionPreventer(TsSpline * spline,TsTime activeKnotTime,_Mode mode,bool limit)
```

Комментарий исходника

```
Private constructor to which the public constructors delegate.
```

<a id="sym-764209"></a>

## TsRegressionPreventer::_KnotState::_KnotState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 183 · prototype

```
TsRegressionPreventer::_KnotState::_KnotState(TsSpline * spline,const TsKnot & originalKnot)
```

Комментарий исходника

```
Uses the original value for both 'original' and 'current'.
```

<a id="sym-764210"></a>

## TsRegressionPreventer::_KnotState::RestoreOriginal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 188 · prototype

```
void TsRegressionPreventer::_KnotState::RestoreOriginal()
```

Комментарий исходника

```
Write the original back to the spline, undoing any prior writes.
```

<a id="sym-764211"></a>

## TsRegressionPreventer::_KnotState::RemoveCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 192 · prototype

```
void TsRegressionPreventer::_KnotState::RemoveCurrent()
```

Комментарий исходника

```
Remove the knot from the spline.  This is needed when knot time is
changing.
```

<a id="sym-764212"></a>

## TsRegressionPreventer::_KnotState::Write

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 195 · prototype

```
void TsRegressionPreventer::_KnotState::Write(const TsKnot & newKnot)
```

Комментарий исходника

```
Write a new version of the knot, and record it as 'current'.
```

<a id="sym-764213"></a>

## TsRegressionPreventer::_WorkingKnotState::_WorkingKnotState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 218 · prototype

```
TsRegressionPreventer::_WorkingKnotState::_WorkingKnotState(_KnotState * parentState,const TsKnot & proposedKnot)
```

Комментарий исходника

```
Uses the proposed value for 'proposed' and 'working'.  This is for
interactive use with active knots, for which a proposed new value is
given as input.
```

<a id="sym-764214"></a>

## TsRegressionPreventer::_WorkingKnotState::_WorkingKnotState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 225 · prototype

```
TsRegressionPreventer::_WorkingKnotState::_WorkingKnotState(_KnotState * parentState)
```

Комментарий исходника

```
Uses the parent's original for 'proposed' and 'working'.  This is for
interactive use with opposite knots, which always start out proposed
as the original knots.
```

<a id="sym-764215"></a>

## TsRegressionPreventer::_WorkingKnotState::_WorkingKnotState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 231 · prototype

```
TsRegressionPreventer::_WorkingKnotState::_WorkingKnotState(const Ts_KnotData & originalParams)
```

Комментарий исходника

```
For batch use.  Stores only the original time parameters, which are
used as the proposed parameters.  Has no parent state, and cannot be
used to write to the spline.  The only output is 'working'.
```

<a id="sym-764216"></a>

## TsRegressionPreventer::_WorkingKnotState::WriteProposed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 236 · prototype

```
void TsRegressionPreventer::_WorkingKnotState::WriteProposed()
```

Комментарий исходника

```
Write the proposed value to the spline, without adjustment.  Update
the parent state's 'current'.
```

<a id="sym-764217"></a>

## TsRegressionPreventer::_WorkingKnotState::WriteWorking

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 240 · prototype

```
void TsRegressionPreventer::_WorkingKnotState::WriteWorking()
```

Комментарий исходника

```
Write the possibly adjusted value to the spline.  Update the parent
state's 'current'.
```

<a id="sym-764218"></a>

## TsRegressionPreventer::_SegmentSolver::_SegmentSolver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 268 · prototype

```
TsRegressionPreventer::_SegmentSolver::_SegmentSolver(WhichSegment whichSegment,_Mode mode,_WorkingKnotState * activeKnotState,_WorkingKnotState * oppositeKnotState,SetResult * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-764219"></a>

## TsRegressionPreventer::_SegmentSolver::_SegmentSolver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 275 · prototype

```
TsRegressionPreventer::_SegmentSolver::_SegmentSolver(_Mode mode,Ts_Segment * segment,SetResult * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-764220"></a>

## TsRegressionPreventer::_SegmentSolver::Adjust

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 283 · prototype

```
bool TsRegressionPreventer::_SegmentSolver::Adjust()
```

Комментарий исходника

```
If adjustments are needed, update activeKnotState->working,
oppositeKnotState->working, and *result.  Does not immediately write
to the spline.  Returns true on success, false on failure.
```

<a id="sym-764221"></a>

## TsRegressionPreventer::_SegmentSolver::_AdjustWithContain

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 287 · prototype

```
bool TsRegressionPreventer::_SegmentSolver::_AdjustWithContain()
```

Комментарий исходника

```
Mode kernels.
```

<a id="sym-764222"></a>

## TsRegressionPreventer::_SegmentSolver::_AdjustWithKeepRatio

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 288 · prototype

```
bool TsRegressionPreventer::_SegmentSolver::_AdjustWithKeepRatio()
```

Реализация для этой записи пока не установлена.

<a id="sym-764223"></a>

## TsRegressionPreventer::_SegmentSolver::_AdjustWithKeepStart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 289 · prototype

```
bool TsRegressionPreventer::_SegmentSolver::_AdjustWithKeepStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-764224"></a>

## TsRegressionPreventer::_SegmentSolver::_AdjustWithLimitActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 290 · prototype

```
bool TsRegressionPreventer::_SegmentSolver::_AdjustWithLimitActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-764225"></a>

## TsRegressionPreventer::_SegmentSolver::_AdjustWithLimitOpposite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 291 · prototype

```
bool TsRegressionPreventer::_SegmentSolver::_AdjustWithLimitOpposite()
```

Реализация для этой записи пока не установлена.

<a id="sym-764226"></a>

## TsRegressionPreventer::_SegmentSolver::_GetProposedActiveWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 296 · prototype

```
TsTime TsRegressionPreventer::_SegmentSolver::_GetProposedActiveWidth() const
```

Комментарий исходника

```
Accessors and mutators for the active and opposite tangent widths.
The widths passed and returned here are always normalized to the
[0, 1] segment time interval.
```

<a id="sym-764227"></a>

## TsRegressionPreventer::_SegmentSolver::_GetProposedOppositeWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 297 · prototype

```
TsTime TsRegressionPreventer::_SegmentSolver::_GetProposedOppositeWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764228"></a>

## TsRegressionPreventer::_SegmentSolver::_SetActiveWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 298 · prototype

```
void TsRegressionPreventer::_SegmentSolver::_SetActiveWidth(TsTime width)
```

Реализация для этой записи пока не установлена.

<a id="sym-764229"></a>

## TsRegressionPreventer::_SegmentSolver::_SetOppositeWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 299 · prototype

```
void TsRegressionPreventer::_SegmentSolver::_SetOppositeWidth(TsTime width)
```

Реализация для этой записи пока не установлена.

<a id="sym-764230"></a>

## TsRegressionPreventer::_SegmentSolver::_GetProposedStartWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 303 · prototype

```
TsTime TsRegressionPreventer::_SegmentSolver::_GetProposedStartWidth() const
```

Комментарий исходника

```
Like the above, but for asymmetrical algorithms that differentiate
between start and end knots rather than active and opposite.
```

<a id="sym-764231"></a>

## TsRegressionPreventer::_SegmentSolver::_GetProposedEndWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 304 · prototype

```
TsTime TsRegressionPreventer::_SegmentSolver::_GetProposedEndWidth() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764232"></a>

## TsRegressionPreventer::_SegmentSolver::_SetStartWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 305 · prototype

```
void TsRegressionPreventer::_SegmentSolver::_SetStartWidth(TsTime width)
```

Реализация для этой записи пока не установлена.

<a id="sym-764233"></a>

## TsRegressionPreventer::_SegmentSolver::_SetEndWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 306 · prototype

```
void TsRegressionPreventer::_SegmentSolver::_SetEndWidth(TsTime width)
```

Реализация для этой записи пока не установлена.

<a id="sym-764234"></a>

## TsRegressionPreventer::_SegmentSolver::_GetSegmentWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 309 · prototype

```
TsTime TsRegressionPreventer::_SegmentSolver::_GetSegmentWidth() const
```

Комментарий исходника

```
Plumbing helpers.
```

<a id="sym-764235"></a>

## TsRegressionPreventer::_InitSetResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 322 · prototype

```
void TsRegressionPreventer::_InitSetResult(const TsKnot & proposedActiveKnot,SetResult * resultOut) const
```

Комментарий исходника

```
Set() helpers.
```

<a id="sym-764236"></a>

## TsRegressionPreventer::_HandleInitialAdjustment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 325 · prototype

```
void TsRegressionPreventer::_HandleInitialAdjustment(const TsKnot & proposedActiveKnot,SetResult * resultOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764237"></a>

## TsRegressionPreventer::_HandleTimeChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 328 · prototype

```
void TsRegressionPreventer::_HandleTimeChange(TsTime proposedActiveTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-764238"></a>

## TsRegressionPreventer::_DoSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 329 · prototype

```
void TsRegressionPreventer::_DoSet(const TsKnot & proposedActiveKnot,_Mode mode,SetResult * resultOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764239"></a>

## Ts_RegressionPreventerBatchAccess::IsSegmentRegressive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 354 · prototype

```
TS_API bool Ts_RegressionPreventerBatchAccess::IsSegmentRegressive(const Ts_KnotData * startKnot,const Ts_KnotData * endKnot,TsAntiRegressionMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-764240"></a>

## Ts_RegressionPreventerBatchAccess::IsSegmentRegressive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 361 · prototype

```
TS_API bool Ts_RegressionPreventerBatchAccess::IsSegmentRegressive(const Ts_Segment * segment,TsAntiRegressionMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-764241"></a>

## Ts_RegressionPreventerBatchAccess::ProcessSegment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 368 · prototype

```
TS_API bool Ts_RegressionPreventerBatchAccess::ProcessSegment(Ts_KnotData * startKnot,Ts_KnotData * endKnot,TsAntiRegressionMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-764242"></a>

## Ts_RegressionPreventerBatchAccess::ProcessSegment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/regressionPreventer.h, строка 375 · prototype

```
TS_API bool Ts_RegressionPreventerBatchAccess::ProcessSegment(Ts_Segment * segment,TsAntiRegressionMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-764243"></a>

## Ts_Segment::SetInterp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 65 · prototype

```
void Ts_Segment::SetInterp(TsInterpMode interpMode,TsCurveType curveType)
```

Комментарий исходника

```
Set interp from a TsInterpMode and TsCurveType.
```

<a id="sym-764244"></a>

## Ts_Segment::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 69 · function

```
Ts_Segment & Ts_Segment::operator +=(const GfVec2d & delta)
```

Границы Ctags · строки 69–77

```
71 Обновляет p0 операцией += с delta
72 Обновляет t0 операцией += с delta
73 Обновляет t1 операцией += с delta
74 Обновляет p1 операцией += с delta
76 Возвращает *this
```

<a id="sym-764245"></a>

## Ts_Segment::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 80 · function

```
Ts_Segment & Ts_Segment::operator +=(const double timeDelta)
```

Границы Ctags · строки 80–88

```
82 Обновляет p0[0] операцией += с timeDelta
83 Обновляет t0[0] операцией += с timeDelta
84 Обновляет t1[0] операцией += с timeDelta
85 Обновляет p1[0] операцией += с timeDelta
87 Возвращает *this
```

<a id="sym-764246"></a>

## Ts_Segment::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 92 · function

```
Ts_Segment & Ts_Segment::operator -=(const GfVec2d & delta)
```

Границы Ctags · строки 92–100

```
94 Обновляет p0 операцией -= с delta
95 Обновляет t0 операцией -= с delta
96 Обновляет t1 операцией -= с delta
97 Обновляет p1 операцией -= с delta
99 Возвращает *this
```

<a id="sym-764247"></a>

## Ts_Segment::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 103 · function

```
Ts_Segment & Ts_Segment::operator -=(const double timeDelta)
```

Границы Ctags · строки 103–111

```
105 Обновляет p0[0] операцией -= с timeDelta
106 Обновляет t0[0] операцией -= с timeDelta
107 Обновляет t1[0] операцией -= с timeDelta
108 Обновляет p1[0] операцией -= с timeDelta
110 Возвращает *this
```

<a id="sym-764248"></a>

## Ts_Segment::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 115 · function

```
Ts_Segment Ts_Segment::operator +(const T & delta) const
```

AST · строки 115–120

```
117 Объявляет — Ts_Segment result = *this;
118 Обновляет result операцией += с delta
119 Возвращает result
```

<a id="sym-764249"></a>

## Ts_Segment::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 124 · function

```
Ts_Segment Ts_Segment::operator -(const T & delta) const
```

AST · строки 124–129

```
126 Объявляет — Ts_Segment result = *this;
127 Обновляет result операцией -= с delta
128 Возвращает result
```

<a id="sym-764250"></a>

## Ts_Segment::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 132 · function

```
Ts_Segment Ts_Segment::operator -() const
```

AST · строки 132–147

```
134 Объявляет — Ts_Segment result = *this;
135 Записывает в result.p0[0] значение -result.p0[0]
136 Записывает в result.t0[0] значение -result.t0[0]
137 Записывает в result.t1[0] значение -result.t1[0]
138 Записывает в result.p1[0] значение -result.p1[0]
142 Объявляет — using std::swap;
143 Вызывает swap(result.p0, result.p1)
144 Вызывает swap(result.t0, result.t1)
146 Возвращает result
```

<a id="sym-764251"></a>

## Ts_Segment::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 150 · function

```
bool Ts_Segment::operator ==(const Ts_Segment & rhs) const
```

AST · строки 150–157

```
152 Возвращает (p0 == rhs.p0 && t0 == rhs.t0 && t1 == rhs.t1 && p1 == rhs.p1 && interp == rhs.interp)
```

<a id="sym-764252"></a>

## Ts_Segment::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 160 · function

```
bool Ts_Segment::operator !=(const Ts_Segment & rhs) const
```

AST · строки 160–163

```
162 Возвращает !(*this == rhs)
```

<a id="sym-764253"></a>

## Ts_Segment::IsClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 165 · function

```
bool Ts_Segment::IsClose(const Ts_Segment & other,const double tolerance) const
```

AST · строки 165–172

```
167 Возвращает (interp == other.interp && GfIsClose(p0, other.p0, tolerance) && GfIsClose(t0, other.t0, tolerance) && GfIsClose(t1, other.t1, tolerance) && GfIsClose(p1, other.p1, tolerance))
```

<a id="sym-764254"></a>

## Ts_Segment::_ComputeDerivative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 177 · prototype

```
TS_API double Ts_Segment::_ComputeDerivative(double u) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764255"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 182 · prototype

```
TS_API std::ostream & operator <<(std::ostream &,const Ts_SegmentInterp)
```

Реализация для этой записи пока не установлена.

<a id="sym-764256"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/segment.h, строка 184 · prototype

```
TS_API std::ostream & operator <<(std::ostream &,const Ts_Segment &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764257"></a>

## TsSpline::TsSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 73 · prototype

```
TS_API TsSpline::TsSpline()
```

Реализация для этой записи пока не установлена.

<a id="sym-764258"></a>

## TsSpline::TsSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 77 · prototype

```
TS_API TsSpline::TsSpline(TfType valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764259"></a>

## TsSpline::TsSpline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 80 · prototype

```
TS_API TsSpline::TsSpline(const TsSpline & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764260"></a>

## TsSpline::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 83 · prototype

```
TS_API TsSpline & TsSpline::operator =(const TsSpline & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764261"></a>

## TsSpline::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 86 · prototype

```
TS_API bool TsSpline::operator ==(const TsSpline & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764262"></a>

## TsSpline::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 89 · prototype

```
TS_API bool TsSpline::operator !=(const TsSpline & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764263"></a>

## TsSpline::IsSupportedValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 96 · prototype

```
TS_API bool TsSpline::IsSupportedValueType(TfType valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764264"></a>

## TsSpline::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 99 · prototype

```
TS_API TfType TsSpline::GetValueType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764265"></a>

## TsSpline::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 102 · prototype

```
bool TsSpline::IsHolding() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764332)

<a id="sym-764266"></a>

## TsSpline::SetTimeValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 105 · prototype

```
TS_API void TsSpline::SetTimeValued(bool timeValued)
```

Реализация для этой записи пока не установлена.

<a id="sym-764267"></a>

## TsSpline::IsTimeValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 108 · prototype

```
TS_API bool TsSpline::IsTimeValued() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764268"></a>

## TsSpline::SetCurveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 115 · prototype

```
TS_API void TsSpline::SetCurveType(TsCurveType curveType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764269"></a>

## TsSpline::GetCurveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 118 · prototype

```
TS_API TsCurveType TsSpline::GetCurveType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764270"></a>

## TsSpline::SetPreExtrapolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 125 · prototype

```
TS_API void TsSpline::SetPreExtrapolation(const TsExtrapolation & extrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-764271"></a>

## TsSpline::GetPreExtrapolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 129 · prototype

```
TS_API TsExtrapolation TsSpline::GetPreExtrapolation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764272"></a>

## TsSpline::SetPostExtrapolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 132 · prototype

```
TS_API void TsSpline::SetPostExtrapolation(const TsExtrapolation & extrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-764273"></a>

## TsSpline::GetPostExtrapolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 136 · prototype

```
TS_API TsExtrapolation TsSpline::GetPostExtrapolation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764274"></a>

## TsSpline::SetInnerLoopParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 158 · prototype

```
TS_API void TsSpline::SetInnerLoopParams(const TsLoopParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-764275"></a>

## TsSpline::GetInnerLoopParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 162 · prototype

```
TS_API TsLoopParams TsSpline::GetInnerLoopParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764276"></a>

## TsSpline::SetKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 169 · prototype

```
TS_API void TsSpline::SetKnots(const TsKnotMap & knots)
```

Реализация для этой записи пока не установлена.

<a id="sym-764277"></a>

## TsSpline::CanSetKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 173 · prototype

```
TS_API bool TsSpline::CanSetKnot(const TsKnot & knot,std::string * reasonOut=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764278"></a>

## TsSpline::SetKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 180 · prototype

```
TS_API bool TsSpline::SetKnot(const TsKnot & knot,GfInterval * affectedIntervalOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-764279"></a>

## TsSpline::GetKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 188 · prototype

```
TS_API TsKnotMap TsSpline::GetKnots() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764280"></a>

## TsSpline::GetKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 201 · prototype

```
TS_API TsKnotMap TsSpline::GetKnots(const GfInterval & timeInterval) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764281"></a>

## TsSpline::GetKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 207 · prototype

```
TS_API bool TsSpline::GetKnot(TsTime time,TsKnot * knotOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764282"></a>

## TsSpline::ClearKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 216 · prototype

```
TS_API void TsSpline::ClearKnots()
```

Реализация для этой записи пока не установлена.

<a id="sym-764283"></a>

## TsSpline::RemoveKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 221 · prototype

```
TS_API void TsSpline::RemoveKnot(TsTime time,GfInterval * affectedIntervalOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-764284"></a>

## TsSpline::ClearRedundantKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 227 · prototype

```
TS_API bool TsSpline::ClearRedundantKnots(VtValue defaultValue=VtValue (),const GfInterval & interval=GfInterval::GetFullInterval ())
```

Реализация для этой записи пока не установлена.

<a id="sym-764285"></a>

## TsSpline::BakeInnerLoops

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 240 · prototype

```
TS_API bool TsSpline::BakeInnerLoops()
```

Реализация для этой записи пока не установлена.

<a id="sym-764286"></a>

## TsSpline::GetKnotsWithInnerLoopsBaked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 251 · prototype

```
TS_API TsKnotMap TsSpline::GetKnotsWithInnerLoopsBaked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764287"></a>

## TsSpline::GetKnotsWithLoopsBaked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 272 · prototype

```
TS_API TsKnotMap TsSpline::GetKnotsWithLoopsBaked(const GfInterval & interval) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764288"></a>

## TsSpline::Breakdown

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 296 · prototype

```
TS_API bool TsSpline::Breakdown(TsTime time,GfInterval * affectedIntervalOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-764289"></a>

## TsSpline::CanBreakdown

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 308 · prototype

```
TS_API bool TsSpline::CanBreakdown(TsTime time,std::string * reason=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-764290"></a>

## TsSpline::GetAntiRegressionAuthoringMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 327 · prototype

```
TS_API TsAntiRegressionMode TsSpline::GetAntiRegressionAuthoringMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-764291"></a>

## TsSpline::HasRegressiveTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 333 · prototype

```
TS_API bool TsSpline::HasRegressiveTangents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764292"></a>

## TsSpline::AdjustRegressiveTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 339 · prototype

```
TS_API bool TsSpline::AdjustRegressiveTangents()
```

Реализация для этой записи пока не установлена.

<a id="sym-764293"></a>

## TsSpline::Eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 349 · prototype

```
bool TsSpline::Eval(TsTime time,T * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764294"></a>

## TsSpline::EvalPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 354 · prototype

```
bool TsSpline::EvalPreValue(TsTime time,T * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764295"></a>

## TsSpline::EvalDerivative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 359 · prototype

```
bool TsSpline::EvalDerivative(TsTime time,T * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764296"></a>

## TsSpline::EvalPreDerivative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 364 · prototype

```
bool TsSpline::EvalPreDerivative(TsTime time,T * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764297"></a>

## TsSpline::EvalHeld

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 369 · prototype

```
bool TsSpline::EvalHeld(TsTime time,T * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764298"></a>

## TsSpline::EvalPreValueHeld

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 374 · prototype

```
bool TsSpline::EvalPreValueHeld(TsTime time,T * valueOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764299"></a>

## TsSpline::DoSidesDiffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 379 · prototype

```
TS_API bool TsSpline::DoSidesDiffer(TsTime time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764300"></a>

## TsSpline::Sample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 400 · function

```
bool TsSpline::Sample(const GfInterval & timeInterval,double timeScale,double valueScale,double tolerance,TsSplineSamples<Vertex> * splineSamples) const
```

Возвращает результат _Sample с аргументами timeInterval, timeScale, valueScale, tolerance, splineSamples. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–409

```
407 Возвращает _Sample(timeInterval, timeScale, valueScale, tolerance, splineSamples)
```

<a id="sym-764301"></a>

## TsSpline::Sample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 419 · function

```
bool TsSpline::Sample(const GfInterval & timeInterval,double timeScale,double valueScale,double tolerance,TsSplineSamplesWithSources<Vertex> * splineSamples) const
```

Возвращает результат _Sample с аргументами timeInterval, timeScale, valueScale, tolerance, splineSamples. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–428

```
426 Возвращает _Sample(timeInterval, timeScale, valueScale, tolerance, splineSamples)
```

<a id="sym-764302"></a>

## TsSpline::Diff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 467 · prototype

```
TS_API GfInterval TsSpline::Diff(const TsSpline & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764303"></a>

## TsSpline::Diff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 477 · prototype

```
TS_API GfInterval TsSpline::Diff(const TsSpline & other,const GfInterval & compareInterval) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764304"></a>

## TsSpline::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 485 · prototype

```
TS_API bool TsSpline::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764305"></a>

## TsSpline::HasValueBlocks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 488 · prototype

```
TS_API bool TsSpline::HasValueBlocks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764306"></a>

## TsSpline::IsVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 492 · prototype

```
TS_API bool TsSpline::IsVarying() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764307"></a>

## TsSpline::HasLoops

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 496 · prototype

```
TS_API bool TsSpline::HasLoops() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764308"></a>

## TsSpline::HasInnerLoops

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 499 · prototype

```
TS_API bool TsSpline::HasInnerLoops() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764309"></a>

## TsSpline::HasExtrapolatingLoops

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 502 · prototype

```
TS_API bool TsSpline::HasExtrapolatingLoops() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764310"></a>

## TsSpline::IsLinear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 506 · prototype

```
TS_API bool TsSpline::IsLinear() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764311"></a>

## TsSpline::IsC0Continuous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 510 · prototype

```
TS_API bool TsSpline::IsC0Continuous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764312"></a>

## TsSpline::IsG1Continuous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 514 · prototype

```
TS_API bool TsSpline::IsG1Continuous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764313"></a>

## TsSpline::IsC1Continuous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 518 · prototype

```
TS_API bool TsSpline::IsC1Continuous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764314"></a>

## TsSpline::GetValueRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 522 · prototype

```
TS_API bool TsSpline::GetValueRange(const GfInterval & timeSpan,std::pair<VtValue,VtValue> * rangeOut) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764315"></a>

## TsSpline::GetValueRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 528 · prototype

```
bool TsSpline::GetValueRange(const GfInterval & timeSpan,std::pair<T,T> * rangeOut) const
```

Комментарий исходника

```
<b>Not yet implemented.</b>
```

<a id="sym-764316"></a>

## TsSpline::HasValueBlockAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 537 · prototype

```
TS_API bool TsSpline::HasValueBlockAtTime(TsTime time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764317"></a>

## TsSpline::IsSegmentFlat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 542 · prototype

```
TS_API bool TsSpline::IsSegmentFlat(TsTime startTime) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764318"></a>

## TsSpline::IsSegmentMonotonic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 547 · prototype

```
TS_API bool TsSpline::IsSegmentMonotonic(TsTime startTime) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764319"></a>

## TsSpline::IsKnotRedundant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 552 · prototype

```
TS_API bool TsSpline::IsKnotRedundant(TsTime time,VtValue defaultValue=VtValue ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764320"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 563 · function

```
void TfHashAppend(HashState & h,const TsSpline & spline)
```

AST · строки 563–568

```
567 Вызывает h.Append(spline._data.get())
```

<a id="sym-764321"></a>

## TsSpline::_SetKnotUnchecked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 574 · prototype

```
void TsSpline::_SetKnotUnchecked(const TsKnot & knot)
```

Комментарий исходника

```
Direct access method used by TsRegressionPreventer.
```

<a id="sym-764322"></a>

## TsSpline::_Sample

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 577 · prototype

```
bool TsSpline::_Sample(const GfInterval & timeInterval,double timeScale,double valueScale,double tolerance,SampleHolder * splineSamples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764323"></a>

## TsSpline::_GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 594 · prototype

```
TS_API const Ts_SplineData * TsSpline::_GetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764324"></a>

## TsSpline::_PrepareForWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 599 · prototype

```
void TsSpline::_PrepareForWrite(TfType valueType=TfType ())
```

Комментарий исходника

```
Ensure we have our own independent data, in preparation for writing.  If
a value type is passed, and we don't yet have typed data, ensure we have
data of the specified type.
```

<a id="sym-764325"></a>

## TsSpline::_Eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 602 · prototype

```
bool TsSpline::_Eval(TsTime time,T * valueOut,Ts_EvalAspect aspect,Ts_EvalLocation location) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764326"></a>

## TsSpline::_UpdateAllTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 613 · prototype

```
TS_API bool TsSpline::_UpdateAllTangents()
```

Реализация для этой записи пока не установлена.

<a id="sym-764327"></a>

## TsSpline::_UpdateKnotTangents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 618 · prototype

```
TS_API bool TsSpline::_UpdateKnotTangents(const size_t knotIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-764328"></a>

## VT_VALUE_TYPE_CAN_TRANSFORM

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 629 · prototype

```
VT_VALUE_TYPE_CAN_TRANSFORM(TsSpline)
```

[Одноимённые определения макроса](macros.md#macro-2029)

Комментарий исходника

```
TsSpline supports value transforms.
```

<a id="sym-764329"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 633 · prototype

```
TS_API std::ostream & operator <<(std::ostream & out,const TsSpline & spline)
```

Реализация для этой записи пока не установлена.

<a id="sym-764330"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 640 · prototype

```
TS_API void swap(TsSpline & lhs,TsSpline & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-764331"></a>

## Ts_SplineOffsetAccess::ApplyOffsetAndScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 646 · prototype

```
TS_API void Ts_SplineOffsetAccess::ApplyOffsetAndScale(TsSpline * spline,const TsTime offset,const double scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-764332"></a>

## TsSpline::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 657 · function

```
bool TsSpline::IsHolding() const
```

AST · строки 657–665

```
659 Если (!Ts_IsSupportedValueType<T>::value)
661   Возвращает false
664 Возвращает GetValueType() == Ts_GetType<T>()
```

<a id="sym-764333"></a>

## TsSpline::_Eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 668 · function

```
bool TsSpline::_Eval(const TsTime time,T * const valueOut,const Ts_EvalAspect aspect,const Ts_EvalLocation location) const
```

AST · строки 668–684

```
674 Объявляет — const std::optional<double> result = Ts_Eval(_GetData(), time, aspect, location);
677 Если (!result)
679   Возвращает false
682 Записывает в *valueOut значение T(*result)
683 Возвращает true
```

<a id="sym-764334"></a>

## TsSpline::_Eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 691 · prototype

```
TS_API bool TsSpline::_Eval(const TsTime time,VtValue * const valueOut,const Ts_EvalAspect aspect,const Ts_EvalLocation location) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764335"></a>

## TsSpline::Eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 698 · function

```
bool TsSpline::Eval(const TsTime time,T * const valueOut) const
```

Возвращает результат _Eval с аргументами time, valueOut, Ts_EvalValue, Ts_EvalAtTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает _Eval(time, valueOut, Ts_EvalValue, Ts_EvalAtTime)
```

<a id="sym-764336"></a>

## TsSpline::EvalPreValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 704 · function

```
bool TsSpline::EvalPreValue(const TsTime time,T * const valueOut) const
```

Возвращает результат _Eval с аргументами time, valueOut, Ts_EvalValue, Ts_EvalPre. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает _Eval(time, valueOut, Ts_EvalValue, Ts_EvalPre)
```

<a id="sym-764337"></a>

## TsSpline::EvalDerivative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 710 · function

```
bool TsSpline::EvalDerivative(const TsTime time,T * const valueOut) const
```

Возвращает результат _Eval с аргументами time, valueOut, Ts_EvalDerivative, Ts_EvalAtTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает _Eval(time, valueOut, Ts_EvalDerivative, Ts_EvalAtTime)
```

<a id="sym-764338"></a>

## TsSpline::EvalPreDerivative

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 716 · function

```
bool TsSpline::EvalPreDerivative(const TsTime time,T * const valueOut) const
```

Возвращает результат _Eval с аргументами time, valueOut, Ts_EvalDerivative, Ts_EvalPre. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–719

```
718 Возвращает _Eval(time, valueOut, Ts_EvalDerivative, Ts_EvalPre)
```

<a id="sym-764339"></a>

## TsSpline::EvalHeld

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 722 · function

```
bool TsSpline::EvalHeld(const TsTime time,T * const valueOut) const
```

Возвращает результат _Eval с аргументами time, valueOut, Ts_EvalHeldValue, Ts_EvalAtTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–725

```
724 Возвращает _Eval(time, valueOut, Ts_EvalHeldValue, Ts_EvalAtTime)
```

<a id="sym-764340"></a>

## TsSpline::EvalPreValueHeld

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/spline.h, строка 728 · function

```
bool TsSpline::EvalPreValueHeld(const TsTime time,T * const valueOut) const
```

Возвращает результат _Eval с аргументами time, valueOut, Ts_EvalHeldValue, Ts_EvalPre. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает _Eval(time, valueOut, Ts_EvalHeldValue, Ts_EvalPre)
```

<a id="sym-764341"></a>

## Ts_SplineData::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 47 · prototype

```
Ts_SplineData * Ts_SplineData::Create(TfType valueType,const Ts_SplineData * overallParamSource=nullptr)
```

Комментарий исходника

```
If valueType is known, create a TypedSplineData of the specified type.
If valueType is unknown, create a TypedSplineData<double> to store
overall spline parameters in the absence of a value type; this assumes
that when knots arrive, they are most likely to be double-typed.  If
overallParamSource is provided, it is a previous overall-only struct, and
our guess about double was wrong, so we are transferring the overall
parameters.
```

<a id="sym-764342"></a>

## Ts_SplineData::~Ts_SplineData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 51 · prototype

```
Ts_SplineData::~Ts_SplineData()
```

Реализация для этой записи пока не установлена.

<a id="sym-764343"></a>

## Ts_SplineData::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 56 · prototype

```
TfType Ts_SplineData::GetValueType() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764344"></a>

## Ts_SplineData::GetKnotStructSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 57 · prototype

```
size_t Ts_SplineData::GetKnotStructSize() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764345"></a>

## Ts_SplineData::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 58 · prototype

```
Ts_SplineData * Ts_SplineData::Clone() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764346"></a>

## Ts_SplineData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 60 · prototype

```
bool Ts_SplineData::operator ==(const Ts_SplineData & other) const
```

Явное объявление · строки 60–60

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-764347"></a>

## Ts_SplineData::ReserveForKnotCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 62 · prototype

```
void Ts_SplineData::ReserveForKnotCount(size_t count)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764348"></a>

## Ts_SplineData::PushKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 63 · prototype

```
void Ts_SplineData::PushKnot(const Ts_KnotData * knotData,const VtDictionary & customData)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764349"></a>

## Ts_SplineData::SetKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 74 · prototype

```
size_t Ts_SplineData::SetKnot(const Ts_KnotData * knotData,const VtDictionary & customData)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764350"></a>

## Ts_SplineData::SetKnotFromDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 80 · prototype

```
size_t Ts_SplineData::SetKnotFromDouble(const Ts_TypedKnotData<double> * knotData,const VtDictionary & customData)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764351"></a>

## Ts_SplineData::CloneKnotAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 84 · prototype

```
Ts_KnotData * Ts_SplineData::CloneKnotAtIndex(size_t index) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764352"></a>

## Ts_SplineData::CloneKnotAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 85 · prototype

```
Ts_KnotData * Ts_SplineData::CloneKnotAtTime(TsTime time) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764353"></a>

## Ts_SplineData::GetKnotPtrAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 86 · prototype

```
Ts_KnotData * Ts_SplineData::GetKnotPtrAtIndex(size_t index)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764354"></a>

## Ts_SplineData::GetKnotPtrAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 87 · prototype

```
const Ts_KnotData * Ts_SplineData::GetKnotPtrAtIndex(size_t index) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764355"></a>

## Ts_SplineData::GetKnotDataAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 89 · prototype

```
Ts_TypedKnotData<double> Ts_SplineData::GetKnotDataAsDouble(size_t index) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764356"></a>

## Ts_SplineData::GetKnotValueAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 90 · prototype

```
double Ts_SplineData::GetKnotValueAsDouble(size_t index) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764357"></a>

## Ts_SplineData::GetKnotPreValueAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 91 · prototype

```
double Ts_SplineData::GetKnotPreValueAsDouble(size_t index) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764358"></a>

## Ts_SplineData::ClearKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 93 · prototype

```
void Ts_SplineData::ClearKnots()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764359"></a>

## Ts_SplineData::RemoveKnotAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 94 · prototype

```
void Ts_SplineData::RemoveKnotAtTime(TsTime time)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764360"></a>

## Ts_SplineData::ApplyOffsetAndScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 96 · prototype

```
void Ts_SplineData::ApplyOffsetAndScale(TsTime offset,double scale)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764361"></a>

## Ts_SplineData::HasValueBlocks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 100 · prototype

```
bool Ts_SplineData::HasValueBlocks() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764362"></a>

## Ts_SplineData::HasValueBlockAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 101 · prototype

```
bool Ts_SplineData::HasValueBlockAtTime(TsTime time) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764363"></a>

## Ts_SplineData::UpdateKnotTangentsAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 103 · prototype

```
bool Ts_SplineData::UpdateKnotTangentsAtIndex(size_t index)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-764364"></a>

## Ts_SplineData::HasInnerLoops

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 109 · prototype

```
bool Ts_SplineData::HasInnerLoops(size_t * firstProtoIndexOut=nullptr) const
```

Комментарий исходника

```
Returns whether there is a valid inner-loop configuration.  If
firstProtoIndexOut is provided, it receives the index of the first knot
in the prototype.
```

<a id="sym-764365"></a>

## Ts_SplineData::GetPreExtrapTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 116 · prototype

```
TsTime Ts_SplineData::GetPreExtrapTime() const
```

Комментарий исходника

```
Return the time at which pre-extrapolation ends and knot interpolation
begins. Returns 0.0 if there are no knots. It is the caller's
responsibility to ensure that there are knots before relying on the
answer.
```

<a id="sym-764366"></a>

## Ts_SplineData::GetPostExtrapTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 122 · prototype

```
TsTime Ts_SplineData::GetPostExtrapTime() const
```

Комментарий исходника

```
Return the time at which knot interpolation ends and post-extrapolation
begins. Returns 0.0 if there are no knots. It is the caller's
responsibility to ensure that there are knots before relying on the
answer.
```

<a id="sym-764367"></a>

## Ts_SplineData::GetPreExtrapValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 128 · prototype

```
double Ts_SplineData::GetPreExtrapValue() const
```

Комментарий исходника

```
Return the value from which pre-extrapolation extrapolates (as a double).
This accounts for dual valued knots and inner looping. Returns 0.0 if
there are no knots. It is the caller's responsibility to ensure that
there are knots before relying on the answer.
```

<a id="sym-764368"></a>

## Ts_SplineData::GetPostExtrapValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 134 · prototype

```
double Ts_SplineData::GetPostExtrapValue() const
```

Комментарий исходника

```
Return the value from which post-extrapolation extrapolates (as a
double).  This accounts for inner looping. Returns 0.0 if there are no
knots. It is the caller's responsibility to ensure that there are knots
before relying on the answer.
```

<a id="sym-764369"></a>

## Ts_TypedSplineData::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 182 · prototype

```
TfType Ts_TypedSplineData::GetValueType() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764394)

<a id="sym-764370"></a>

## Ts_TypedSplineData::GetKnotStructSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 183 · prototype

```
size_t Ts_TypedSplineData::GetKnotStructSize() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764395)

<a id="sym-764371"></a>

## Ts_TypedSplineData::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 184 · prototype

```
Ts_SplineData * Ts_TypedSplineData::Clone() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764396)

<a id="sym-764372"></a>

## Ts_TypedSplineData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 186 · prototype

```
bool Ts_TypedSplineData::operator ==(const Ts_SplineData & other) const
```

[Разбор связанной реализации](symbols-0765.md#sym-764397)

<a id="sym-764373"></a>

## Ts_TypedSplineData::ReserveForKnotCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 188 · prototype

```
void Ts_TypedSplineData::ReserveForKnotCount(size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-764374"></a>

## Ts_TypedSplineData::PushKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 189 · prototype

```
void Ts_TypedSplineData::PushKnot(const Ts_KnotData * knotData,const VtDictionary & customData)
```

Реализация для этой записи пока не установлена.

<a id="sym-764375"></a>

## Ts_TypedSplineData::SetKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 197 · prototype

```
size_t Ts_TypedSplineData::SetKnot(const Ts_KnotData * knotData,const VtDictionary & customData)
```

Комментарий исходника

```
void PushKnot(
const Ts_KnotData *knotData,
const VtDictionary &customData,
const double timeOffset,
const double valueOffset) override;
```

<a id="sym-764376"></a>

## Ts_TypedSplineData::SetKnotFromDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 203 · prototype

```
size_t Ts_TypedSplineData::SetKnotFromDouble(const Ts_TypedKnotData<double> * knotData,const VtDictionary & customData)
```

[Разбор связанной реализации](symbols-0765.md#sym-764401)

Комментарий исходника

```
For ease of use while splitting, double knot data to be set
into any type of spline.
```

<a id="sym-764377"></a>

## Ts_TypedSplineData::CloneKnotAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 207 · prototype

```
Ts_KnotData * Ts_TypedSplineData::CloneKnotAtIndex(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764378"></a>

## Ts_TypedSplineData::CloneKnotAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 208 · prototype

```
Ts_KnotData * Ts_TypedSplineData::CloneKnotAtTime(TsTime time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764379"></a>

## Ts_TypedSplineData::GetKnotPtrAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 209 · prototype

```
Ts_KnotData * Ts_TypedSplineData::GetKnotPtrAtIndex(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-764380"></a>

## Ts_TypedSplineData::GetKnotPtrAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 210 · prototype

```
const Ts_KnotData * Ts_TypedSplineData::GetKnotPtrAtIndex(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764381"></a>

## Ts_TypedSplineData::GetKnotDataAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 212 · prototype

```
Ts_TypedKnotData<double> Ts_TypedSplineData::GetKnotDataAsDouble(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764382"></a>

## Ts_TypedSplineData::GetKnotValueAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 213 · prototype

```
double Ts_TypedSplineData::GetKnotValueAsDouble(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764383"></a>

## Ts_TypedSplineData::GetKnotPreValueAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 214 · prototype

```
double Ts_TypedSplineData::GetKnotPreValueAsDouble(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764384"></a>

## Ts_TypedSplineData::ClearKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 216 · prototype

```
void Ts_TypedSplineData::ClearKnots()
```

[Разбор связанной реализации](symbols-0765.md#sym-764411)

<a id="sym-764385"></a>

## Ts_TypedSplineData::RemoveKnotAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 217 · prototype

```
void Ts_TypedSplineData::RemoveKnotAtTime(TsTime time)
```

Реализация для этой записи пока не установлена.

<a id="sym-764386"></a>

## Ts_TypedSplineData::ApplyOffsetAndScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 226 · prototype

```
void Ts_TypedSplineData::ApplyOffsetAndScale(TsTime offset,double scale)
```

Комментарий исходника

```
Apply offset and scale to all spline data.

If \p scale is negative, a coding error is generated. This is because
the spline is not only scaled, but also time-reversed. Doing so can
lead to incorrect evaluation results with any scenario where direction
of time is assumed, like dual-value knots, inner looping,
segment interpolation mode assignment, etc.
```

<a id="sym-764387"></a>

## Ts_TypedSplineData::HasValueBlocks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 230 · prototype

```
bool Ts_TypedSplineData::HasValueBlocks() const
```

[Разбор связанной реализации](symbols-0765.md#sym-764415)

<a id="sym-764388"></a>

## Ts_TypedSplineData::HasValueBlockAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 231 · prototype

```
bool Ts_TypedSplineData::HasValueBlockAtTime(TsTime time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764389"></a>

## Ts_TypedSplineData::UpdateKnotTangentsAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 233 · prototype

```
bool Ts_TypedSplineData::UpdateKnotTangentsAtIndex(size_t index)
```

[Разбор связанной реализации](symbols-0765.md#sym-764417)

<a id="sym-764390"></a>

## Ts_GetSplineData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 245 · prototype

```
Ts_SplineData * Ts_GetSplineData(TsSpline & spline)
```

Реализация для этой записи пока не установлена.

<a id="sym-764391"></a>

## Ts_GetSplineData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 248 · prototype

```
const Ts_SplineData * Ts_GetSplineData(const TsSpline & spline)
```

Реализация для этой записи пока не установлена.

<a id="sym-764392"></a>

## Ts_GetTypedSplineData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 252 · prototype

```
Ts_TypedSplineData<T> * Ts_GetTypedSplineData(TsSpline & spline)
```

[Разбор связанной реализации](symbols-0765.md#sym-764418)

<a id="sym-764393"></a>

## Ts_GetTypedSplineData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 256 · prototype

```
const Ts_TypedSplineData<T> * Ts_GetTypedSplineData(const TsSpline & spline)
```

[Разбор связанной реализации](symbols-0765.md#sym-764419)

<a id="sym-764394"></a>

## Ts_TypedSplineData::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 263 · function

```
TfType Ts_TypedSplineData::GetValueType() const
```

AST · строки 263–271

```
265 Если (!isTyped)
267   Возвращает TfType()
270 Возвращает Ts_GetType<T>()
```

<a id="sym-764395"></a>

## Ts_TypedSplineData::GetKnotStructSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 274 · function

```
size_t Ts_TypedSplineData::GetKnotStructSize() const
```

Возвращает результат sizeof с аргументами Ts_TypedKnotData<T>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает sizeof(Ts_TypedKnotData<T>)
```

<a id="sym-764396"></a>

## Ts_TypedSplineData::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 281 · function

```
Ts_SplineData * Ts_TypedSplineData::Clone() const
```

AST · строки 281–284

```
283 Возвращает new Ts_TypedSplineData<T>(*this)
```

<a id="sym-764397"></a>

## Ts_TypedSplineData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 287 · function

```
bool Ts_TypedSplineData::operator ==(const Ts_SplineData & other) const
```

AST · строки 287–313

```
291 Если (isTyped != other.isTyped || timeValued != other.timeValued || curveType != other.curveType || preExtrapolation != other.preExtrapolation || postExtrapolation != other.postExtrapolation || loopParams != other.loopParams || customData != other.customData)
299   Возвращает false
304 Объявляет — const Ts_TypedSplineData<T>* const typedOther = dynamic_cast<const Ts_TypedSplineData<T>*>(&other);
306 Если (!typedOther)
308   Возвращает false
312 Возвращает knots == typedOther->knots
```

<a id="sym-764398"></a>

## Ts_TypedSplineData::ReserveForKnotCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 316 · function

```
void Ts_TypedSplineData::ReserveForKnotCount(const size_t count)
```

AST · строки 316–321

```
319 Вызывает times.reserve(count)
320 Вызывает knots.reserve(count)
```

<a id="sym-764399"></a>

## Ts_TypedSplineData::PushKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 324 · function

```
void Ts_TypedSplineData::PushKnot(const Ts_KnotData * const knotData,const VtDictionary & customDataIn)
```

AST · строки 324–338

```
328 Объявляет — const Ts_TypedKnotData<T>* const typedKnotData = static_cast<const Ts_TypedKnotData<T>*>(knotData);
331 Вызывает times.push_back(knotData->time)
332 Вызывает knots.push_back(*typedKnotData)
334 Если (!customDataIn.empty())
336   Записывает в customData[knotData->time] значение customDataIn
```

<a id="sym-764400"></a>

## Ts_TypedSplineData::SetKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 380 · function

```
size_t Ts_TypedSplineData::SetKnot(const Ts_KnotData * const knotData,const VtDictionary & customDataIn)
```

AST · строки 380–414

```
384 Объявляет — const Ts_TypedKnotData<T>* const typedKnotData = static_cast<const Ts_TypedKnotData<T>*>(knotData);
388 Объявляет — const auto it = std::lower_bound(times.begin(), times.end(), knotData->time);
390 Объявляет — const size_t idx = it - times.begin();
392 Объявляет — const bool overwrite = (it != times.end() && *it == knotData->time);
396 Если (overwrite)
398   Записывает в times[idx] значение knotData->time
399   Записывает в knots[idx] значение *typedKnotData
401 Иначе
403   Вызывает times.insert(it, knotData->time)
404   Вызывает knots.insert(knots.begin() + idx, *typedKnotData)
408 Если (!customDataIn.empty())
410   Записывает в customData[knotData->time] значение customDataIn
413 Возвращает idx
```

<a id="sym-764401"></a>

## Ts_TypedSplineData::SetKnotFromDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 417 · function

```
size_t Ts_TypedSplineData::SetKnotFromDouble(const Ts_TypedKnotData<double> * knotData,const VtDictionary & customDataIn)
```

AST · строки 417–482

```
422 Если (std::is_same_v<T, double>)
423   Возвращает SetKnot(knotData, customDataIn)
426 Объявляет — Ts_TypedKnotData<T> typedData;
430 Записывает в static_cast<Ts_KnotData&>(typedData) значение static_cast<const Ts_KnotData&>(*knotData)
435 Объявляет — auto _Clamp_cast = [](double v) -> T { if (v >= 0) { return std::min(T(v), std::numeric_limits<T>::max()); } else { return std::max(T(v), std::numeric_limits<T>::lowest()); } };
446 Записывает в typedData.value значение _Clamp_cast(knotData->value)
447 Записывает в typedData.preValue значение _Clamp_cast(knotData->preValue)
453 Объявляет — auto _ConvertTangent = [&_Clamp_cast](double slope, double* width) -> T { T typedSlope = T(slope); // std::isfinite<GfHalf>() is missing so use the helper from // typeHelpers.h instead. if (Ts_IsFinite(typedSlope)) { return typedSlope; } // Convert both the slope and width to values that preserve the // endpoint of the tangent as much as possible. double height = *width * slope; // typedSlope is infinite, clamp it to a finite value. typedSlope = _Clamp_cast(slope); // modify width to preserve the tangent's height. *width = height / typedSlope; return typedSlope; };
476 Записывает в typedData.preTanSlope значение _ConvertTangent(knotData->preTanSlope, &typedData.preTanWidth)
478 Записывает в typedData.postTanSlope значение _ConvertTangent(knotData->postTanSlope, &typedData.postTanWidth)
481 Возвращает SetKnot(&typedData, customDataIn)
```

<a id="sym-764402"></a>

## Ts_TypedSplineData::SetKnotFromDouble::__anon421e0f590102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 437 · function

```
T Ts_TypedSplineData::SetKnotFromDouble::__anon421e0f590102(double v)
```

Лямбда AST · строки 437–443

```
436 Захват лямбды — []
438 Если (v >= 0)
439   Возвращает std::min(T(v), std::numeric_limits<T>::max())
440 Иначе
441   Возвращает std::max(T(v), std::numeric_limits<T>::lowest())
```

<a id="sym-764403"></a>

## Ts_TypedSplineData::SetKnotFromDouble::__anon421e0f590202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 455 · function

```
T Ts_TypedSplineData::SetKnotFromDouble::__anon421e0f590202(double slope, double* width)
```

Лямбда AST · строки 455–474

```
454 Захват лямбды — [&_Clamp_cast]
456 Объявляет — T typedSlope = T(slope);
459 Если (Ts_IsFinite(typedSlope))
460   Возвращает typedSlope
465 Объявляет — double height = *width * slope;
468 Записывает в typedSlope значение _Clamp_cast(slope)
471 Записывает в *width значение height / typedSlope
473 Возвращает typedSlope
```

<a id="sym-764404"></a>

## Ts_TypedSplineData::CloneKnotAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 486 · function

```
Ts_KnotData * Ts_TypedSplineData::CloneKnotAtIndex(const size_t index) const
```

AST · строки 486–490

```
489 Возвращает new Ts_TypedKnotData<T>(knots[index])
```

<a id="sym-764405"></a>

## Ts_TypedSplineData::CloneKnotAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 494 · function

```
Ts_KnotData * Ts_TypedSplineData::CloneKnotAtTime(const TsTime time) const
```

AST · строки 494–505

```
497 Объявляет — const auto it = std::lower_bound(times.begin(), times.end(), time);
498 Если (it == times.end() || *it != time)
500   Возвращает nullptr
503 Объявляет — const auto knotIt = knots.begin() + (it - times.begin());
504 Возвращает new Ts_TypedKnotData<T>(*knotIt)
```

<a id="sym-764406"></a>

## Ts_TypedSplineData::GetKnotPtrAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 509 · function

```
Ts_KnotData * Ts_TypedSplineData::GetKnotPtrAtIndex(const size_t index)
```

AST · строки 509–513

```
512 Возвращает &(knots[index])
```

<a id="sym-764407"></a>

## Ts_TypedSplineData::GetKnotPtrAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 517 · function

```
const Ts_KnotData * Ts_TypedSplineData::GetKnotPtrAtIndex(const size_t index) const
```

AST · строки 517–521

```
520 Возвращает &(knots[index])
```

<a id="sym-764408"></a>

## Ts_TypedSplineData::GetKnotDataAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 526 · function

```
Ts_TypedKnotData<double> Ts_TypedSplineData::GetKnotDataAsDouble(const size_t index) const
```

AST · строки 526–543

```
529 Объявляет — const Ts_TypedKnotData<T> &in = knots[index];
530 Объявляет — Ts_TypedKnotData<double> out;
534 Записывает в static_cast<Ts_KnotData&>(out) значение static_cast<const Ts_KnotData&>(in)
537 Записывает в out.value значение in.value
538 Записывает в out.preValue значение in.preValue
539 Записывает в out.preTanSlope значение in.preTanSlope
540 Записывает в out.postTanSlope значение in.postTanSlope
542 Возвращает out
```

<a id="sym-764409"></a>

## Ts_TypedSplineData::GetKnotValueAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 548 · function

```
double Ts_TypedSplineData::GetKnotValueAsDouble(const size_t index) const
```

AST · строки 548–553

```
551 Объявляет — const Ts_TypedKnotData<T> &typedData = knots[index];
552 Возвращает typedData.value
```

<a id="sym-764410"></a>

## Ts_TypedSplineData::GetKnotPreValueAsDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 558 · function

```
double Ts_TypedSplineData::GetKnotPreValueAsDouble(const size_t index) const
```

AST · строки 558–563

```
561 Объявляет — const Ts_TypedKnotData<T> &typedData = knots[index];
562 Возвращает typedData.GetPreValue()
```

<a id="sym-764411"></a>

## Ts_TypedSplineData::ClearKnots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 566 · function

```
void Ts_TypedSplineData::ClearKnots()
```

AST · строки 566–571

```
568 Вызывает times.clear()
569 Вызывает customData.clear()
570 Вызывает knots.clear()
```

<a id="sym-764412"></a>

## Ts_TypedSplineData::RemoveKnotAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 574 · function

```
void Ts_TypedSplineData::RemoveKnotAtTime(const TsTime time)
```

AST · строки 574–596

```
577 Объявляет — const auto it = std::lower_bound(times.begin(), times.end(), time);
578 Если (it == times.end() || *it != time)
580   Вызывает TF_CODING_ERROR("Cannot remove nonexistent knot from SplineData")
581   Завершает вызов без значения
584 Объявляет — const size_t idx = it - times.begin();
585 Вызывает times.erase(it)
586 Вызывает customData.erase(time)
587 Вызывает knots.erase(knots.begin() + idx)
590 Если (idx > 0)
591   Вызывает UpdateKnotTangentsAtIndex(idx - 1)
593 Если (idx < times.size())
594   Вызывает UpdateKnotTangentsAtIndex(idx)
```

<a id="sym-764413"></a>

## _ApplyOffsetAndScaleToKnot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 599 · function

```
void _ApplyOffsetAndScaleToKnot(Ts_TypedKnotData<T> * const knotData,const TsTime offset,const double scale)
```

AST · строки 599–617

```
605 Вызывает TF_VERIFY(scale > 0)
608 Записывает в knotData->time значение knotData->time * scale + offset
611 Обновляет knotData->preTanWidth операцией *= с scale
612 Обновляет knotData->postTanWidth операцией *= с scale
615 Обновляет knotData->preTanSlope операцией /= с scale
616 Обновляет knotData->postTanSlope операцией /= с scale
```

<a id="sym-764414"></a>

## Ts_TypedSplineData::ApplyOffsetAndScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 620 · function

```
void Ts_TypedSplineData::ApplyOffsetAndScale(const TsTime offset,const double scale)
```

AST · строки 620–693

```
624 Если (scale <= 0)
626   Вызывает TF_CODING_ERROR("Applying zero or negative scale to spline data, " "collapsing/reversing time and spline representation " "is not allowed.")
629   Завершает вызов без значения
639 Если (preExtrapolation.mode == TsExtrapSloped)
641   Обновляет preExtrapolation.slope операцией /= с scale
643 Если (postExtrapolation.mode == TsExtrapSloped)
645   Обновляет postExtrapolation.slope операцией /= с scale
649 Если (loopParams.protoEnd > loopParams.protoStart)
652   Записывает в loopParams.protoStart значение loopParams.protoStart * scale + offset
653   Записывает в loopParams.protoEnd значение loopParams.protoEnd * scale + offset
657 Перебор — for (TsTime &time : times)
658   Записывает в time значение time * scale + offset
664 Если (timeValued)
666   Перебор — for (Ts_TypedKnotData<T> &knotData : knots)
668     Вызывает _ApplyOffsetAndScaleToKnot(&knotData, offset, scale)
671     Записывает в knotData.value значение static_cast<T>(knotData.value * scale + offset)
673     Записывает в knotData.preValue значение static_cast<T>(knotData.preValue * scale + offset)
677 Иначе
679   Перебор — for (Ts_TypedKnotData<T> &knotData : knots)
680     Вызывает _ApplyOffsetAndScaleToKnot(&knotData, offset, scale)
685 Если (!customData.empty())
687   Объявляет — std::unordered_map<TsTime, VtDictionary> newCustomData;
688   Перебор — for (const auto &mapPair : customData)
689     Записывает в newCustomData[mapPair.first * scale + offset] значение mapPair.second
691   Вызывает customData.swap(newCustomData)
```

<a id="sym-764415"></a>

## Ts_TypedSplineData::HasValueBlocks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 696 · function

```
bool Ts_TypedSplineData::HasValueBlocks() const
```

AST · строки 696–718

```
698 Если (knots.empty())
700   Возвращает false
703 Если (preExtrapolation.mode == TsExtrapValueBlock || postExtrapolation.mode == TsExtrapValueBlock)
706   Возвращает true
709 Перебор — for (const Ts_TypedKnotData<T> &knotData : knots)
711   Если (knotData.nextInterp == TsInterpValueBlock)
713     Возвращает true
717 Возвращает false
```

<a id="sym-764416"></a>

## Ts_TypedSplineData::HasValueBlockAtTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 721 · function

```
bool Ts_TypedSplineData::HasValueBlockAtTime(const TsTime time) const
```

AST · строки 721–760

```
725 Если (knots.empty())
727   Возвращает false
731 Объявляет — const auto lbIt = std::lower_bound(times.begin(), times.end(), time);
736 Если (lbIt == times.end())
738   Возвращает postExtrapolation.mode == TsExtrapValueBlock
743 Если (*lbIt == time)
745   Объявляет — const auto knotIt = knots.begin() + (lbIt - times.begin());
746   Возвращает knotIt->nextInterp == TsInterpValueBlock
751 Если (lbIt == times.begin())
753   Возвращает preExtrapolation.mode == TsExtrapValueBlock
758 Объявляет — const auto knotIt = knots.begin() + (lbIt - times.begin());
759 Возвращает (knotIt - 1)->nextInterp == TsInterpValueBlock
```

<a id="sym-764417"></a>

## Ts_TypedSplineData::UpdateKnotTangentsAtIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 763 · function

```
bool Ts_TypedSplineData::UpdateKnotTangentsAtIndex(size_t index)
```

AST · строки 763–780

```
766 Если (!TF_VERIFY(index < knots.size(), "Knot index (%zd) out of range [0 .. %zd)", index, knots.size()))
770   Возвращает false
773 Объявляет — Ts_TypedKnotData<T>* prevKnot = (index > 0 ? &knots[index - 1] : nullptr);
774 Объявляет — Ts_TypedKnotData<T>* knot = &knots[index];
775 Объявляет — Ts_TypedKnotData<T>* nextKnot = (index < knots.size() - 1 ? &knots[index + 1] : nullptr);
779 Возвращает knot->UpdateTangents(prevKnot, nextKnot, curveType)
```

<a id="sym-764418"></a>

## Ts_GetTypedSplineData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 784 · function

```
Ts_TypedSplineData<T> * Ts_GetTypedSplineData(TsSpline & spline)
```

AST · строки 784–788

```
786 Возвращает static_cast<Ts_TypedSplineData<T>*>( Ts_GetSplineData(spline))
```

<a id="sym-764419"></a>

## Ts_GetTypedSplineData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/splineData.h, строка 792 · function

```
const Ts_TypedSplineData<T> * Ts_GetTypedSplineData(const TsSpline & spline)
```

AST · строки 792–796

```
794 Возвращает static_cast<Ts_TypedSplineData<T>*>( Ts_GetSplineData(spline))
```

<a id="sym-764420"></a>

## TsConvertToStandardTangent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 18 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE bool TsConvertToStandardTangent(TsTime widthIn,T slopeOrHeightIn,bool convertHeightToSlope,bool divideValuesByThree,bool negateHeight,TsTime * widthOut,T * slopeOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764421"></a>

## TsConvertToStandardTangent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 28 · prototype

```
TS_API bool TsConvertToStandardTangent(TsTime widthIn,const VtValue & slopeOrHeightIn,bool convertHeightToSlope,bool divideValuesByThree,bool negateHeight,TsTime * widthOut,VtValue * slopeOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764422"></a>

## TsConvertFromStandardTangent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 38 · prototype

```
bool TsConvertFromStandardTangent(TsTime widthIn,T slopeIn,bool convertSlopeToHeight,bool multiplyValuesByThree,bool negateHeight,TsTime * widthOut,T * slopeOrHeightOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764423"></a>

## TsConvertFromStandardTangent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 48 · prototype

```
TS_API bool TsConvertFromStandardTangent(TsTime widthIn,const VtValue & slopeIn,bool convertSlopeToHeight,bool multiplyValuesByThree,bool negateHeight,TsTime * widthOut,VtValue * slopeOrHeightOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764424"></a>

## Ts_ConvertToStandardHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 60 · prototype

```
bool Ts_ConvertToStandardHelper(const TsTime widthIn,const T slopeOrHeightIn,bool convertHeightToSlope,bool divideValuesByThree,bool negateHeight,TsTime * widthOut,T * slopeOut)
```

Комментарий исходника

```

TEMPLATE HELPERS
```

<a id="sym-764425"></a>

## Ts_ConvertFromStandardHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 70 · prototype

```
bool Ts_ConvertFromStandardHelper(TsTime widthIn,T slopeIn,bool convertSlopeToHeight,bool multiplyValuesByThree,bool negateHeight,TsTime * widthOut,T * slopeOrHeightOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-764426"></a>

## TsConvertToStandardTangent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 86 · function

```
bool TsConvertToStandardTangent(const TsTime widthIn,const T slopeOrHeightIn,bool convertHeightToSlope,bool divideValuesByThree,bool negateHeight,TsTime * widthOut,T * slopeOut)
```

AST с фрагментами · строки 86–104

```
95 Операция — using NonVolatileT = typename std::remove_volatile<T>::type;
97 Операция — static_assert(( TF_PP_SEQ_FOR_EACH(_MAKE_CLAUSE, ~, TS_SPLINE_SUPPORTED_VALUE_TYPES) \ false), "Can only use the values supported by the spline system.");
101 Возвращает Ts_ConvertToStandardHelper( widthIn, slopeOrHeightIn, convertHeightToSlope, divideValuesByThree, negateHeight, widthOut, slopeOut)
```

<a id="sym-764427"></a>

## TsConvertFromStandardTangent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/tangentConversions.h, строка 107 · function

```
bool TsConvertFromStandardTangent(const TsTime widthIn,const T slopeIn,bool convertSlopeToHeight,bool multiplyValuesByThree,bool negateHeight,TsTime * widthOut,T * slopeOrHeightOut)
```

AST с фрагментами · строки 107–125

```
116 Операция — using NonVolatileT = typename std::remove_volatile<T>::type;
118 Операция — static_assert(( TF_PP_SEQ_FOR_EACH(_MAKE_CLAUSE, ~, TS_SPLINE_SUPPORTED_VALUE_TYPES) \ false), "Can only use the values supported by the spline system.");
122 Возвращает Ts_ConvertFromStandardHelper( widthIn, slopeIn, convertSlopeToHeight, multiplyValuesByThree, negateHeight, widthOut, slopeOrHeightOut)
```

<a id="sym-764428"></a>

## Ts_GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/typeHelpers.h, строка 26 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TfType Ts_GetType()
```

Комментарий исходника

```
Internal helper to avoid repeated lookups.
```

<a id="sym-764429"></a>

## Ts_GetTypeFromTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/typeHelpers.h, строка 53 · prototype

```
Ts_GetTypeFromTypeName(const std::string & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-764430"></a>

## Ts_GetTypeNameFromType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/typeHelpers.h, строка 58 · prototype

```
TS_API std::string Ts_GetTypeNameFromType(TfType valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764431"></a>

## Ts_IsFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/typeHelpers.h, строка 64 · prototype

```
bool Ts_IsFinite(T value)
```

Комментарий исходника

```
GfHalf doesn't have an overload for std::isfinite, so we provide an adapter.
```

<a id="sym-764432"></a>

## Ts_IsFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/typeHelpers.h, строка 67 · prototype

```
TS_API bool Ts_IsFinite(const GfHalf value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764433"></a>

## Ts_IsFinite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/typeHelpers.h, строка 70 · function

```
bool Ts_IsFinite(const T value)
```

Возвращает результат std::isfinite с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает std::isfinite(value)
```

<a id="sym-764434"></a>

## TsLoopParams::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 203 · prototype

```
TS_API bool TsLoopParams::operator ==(const TsLoopParams & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764435"></a>

## TsLoopParams::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 206 · prototype

```
TS_API bool TsLoopParams::operator !=(const TsLoopParams & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764436"></a>

## TsLoopParams::GetPrototypeInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 210 · prototype

```
TS_API GfInterval TsLoopParams::GetPrototypeInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764437"></a>

## TsLoopParams::GetLoopedInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 214 · prototype

```
TS_API GfInterval TsLoopParams::GetLoopedInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764438"></a>

## TsExtrapolation::TsExtrapolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 227 · prototype

```
TS_API TsExtrapolation::TsExtrapolation()
```

Реализация для этой записи пока не установлена.

<a id="sym-764439"></a>

## TsExtrapolation::TsExtrapolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 230 · prototype

```
TS_API TsExtrapolation::TsExtrapolation(TsExtrapMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-764440"></a>

## TsExtrapolation::TsExtrapolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 233 · prototype

```
TS_API TsExtrapolation::TsExtrapolation(TsExtrapMode mode,double slope)
```

Реализация для этой записи пока не установлена.

<a id="sym-764441"></a>

## TsExtrapolation::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 236 · prototype

```
TS_API bool TsExtrapolation::operator ==(const TsExtrapolation & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764442"></a>

## TsExtrapolation::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 239 · prototype

```
TS_API bool TsExtrapolation::operator !=(const TsExtrapolation & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764443"></a>

## TsExtrapolation::IsLooping

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/types.h, строка 243 · prototype

```
TS_API bool TsExtrapolation::IsLooping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764444"></a>

## TsDispatchToValueTypeTemplate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/ts/valueTypeDispatch.h, строка 47 · function

```
PXR_NAMESPACE_OPEN_SCOPE void TsDispatchToValueTypeTemplate(TfType valueType,Args &&...args)
```

AST с фрагментами · строки 47–58

```
50 Операция — #define _MAKE_CLAUSE(unused, tuple) \ if (valueType == Ts_GetType<TS_SPLINE_VALUE_CPP_TYPE(tuple)>()) \ { \ Cls<TS_SPLINE_VALUE_CPP_TYPE(tuple)>()(std::forward<Args>(args)...); \ return; \ }
56 Вызывает TF_PP_SEQ_FOR_EACH(_MAKE_CLAUSE, ~, TS_SPLINE_SUPPORTED_VALUE_TYPES)
57 Вызывает TF_CODING_ERROR("Unsupported spline value type")
```

<a id="sym-764445"></a>

## Vt_ArrayForeignDataSource::Vt_ArrayForeignDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 42 · function

```
Vt_ArrayForeignDataSource::Vt_ArrayForeignDataSource(void (* detachedFn)(Vt_ArrayForeignDataSource * self)=nullptr,size_t initRefCount=0)
```

AST · строки 42–46

```
45 Инициализирует — : _refCount(initRefCount) , _detachedFn(detachedFn)
46 Пустое тело функции.
```

<a id="sym-764446"></a>

## Vt_ArrayForeignDataSource::_ArraysDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 51 · function

```
void Vt_ArrayForeignDataSource::_ArraysDetached()
```

AST · строки 51–51

```
51 Если (_detachedFn)
51   Вызывает _detachedFn(this)
```

<a id="sym-764447"></a>

## Vt_ArrayBase::Vt_ArrayBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 61 · function

```
Vt_ArrayBase::Vt_ArrayBase()
```

AST · строки 61–61

```
61 Инициализирует — : _shapeData { 0 }, _foreignSource(nullptr)
61 Пустое тело функции.
```

<a id="sym-764448"></a>

## Vt_ArrayBase::Vt_ArrayBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 63 · function

```
Vt_ArrayBase::Vt_ArrayBase(Vt_ArrayForeignDataSource * foreignSrc)
```

AST · строки 63–64

```
64 Инициализирует — : _shapeData { 0 }, _foreignSource(foreignSrc)
64 Пустое тело функции.
```

<a id="sym-764449"></a>

## Vt_ArrayBase::Vt_ArrayBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 66 · prototype

```
Vt_ArrayBase::Vt_ArrayBase(Vt_ArrayBase const & other)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-764450"></a>

## Vt_ArrayBase::Vt_ArrayBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 67 · function

```
Vt_ArrayBase::Vt_ArrayBase(Vt_ArrayBase && other)
```

AST · строки 67–70

```
67 Инициализирует — : Vt_ArrayBase(other)
68 Вызывает other._shapeData.clear()
69 Записывает в other._foreignSource значение nullptr
```

<a id="sym-764451"></a>

## Vt_ArrayBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 72 · prototype

```
Vt_ArrayBase & Vt_ArrayBase::operator =(Vt_ArrayBase const & other)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-764452"></a>

## Vt_ArrayBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 73 · function

```
Vt_ArrayBase & Vt_ArrayBase::operator =(Vt_ArrayBase && other)
```

Границы Ctags · строки 73–80

```
74 Если (this == &other)
75   Возвращает *this
76 Записывает в *this значение other
77 Вызывает other._shapeData.clear()
78 Записывает в other._foreignSource значение nullptr
79 Возвращает *this
```

<a id="sym-764453"></a>

## Vt_ArrayBase::_ControlBlock::_ControlBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 88 · function

```
Vt_ArrayBase::_ControlBlock::_ControlBlock()
```

AST · строки 88–88

```
88 Инициализирует — : nativeRefCount(0), capacity(0)
88 Пустое тело функции.
```

<a id="sym-764454"></a>

## Vt_ArrayBase::_ControlBlock::_ControlBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 89 · function

```
Vt_ArrayBase::_ControlBlock::_ControlBlock(size_t initCount,size_t initCap)
```

AST · строки 89–90

```
90 Инициализирует — : nativeRefCount(initCount), capacity(initCap)
90 Пустое тело функции.
```

<a id="sym-764455"></a>

## Vt_ArrayBase::_GetControlBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 95 · function

```
_ControlBlock & Vt_ArrayBase::_GetControlBlock(void * nativeData)
```

Границы Ctags · строки 95–98

```
96 Вызывает TF_DEV_AXIOM(!_foreignSource)
97 Возвращает *(reinterpret_cast<_ControlBlock *>(nativeData) - 1)
```

<a id="sym-764456"></a>

## Vt_ArrayBase::_GetControlBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 100 · function

```
_ControlBlock const & Vt_ArrayBase::_GetControlBlock(void * nativeData) const
```

Границы Ctags · строки 100–103

```
101 Вызывает TF_DEV_AXIOM(!_foreignSource)
102 Возвращает *(reinterpret_cast<_ControlBlock *>(nativeData) - 1)
```

<a id="sym-764457"></a>

## Vt_ArrayBase::_GetNativeRefCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 106 · function

```
std::atomic<size_t> & Vt_ArrayBase::_GetNativeRefCount(void * nativeData) const
```

Границы Ctags · строки 106–108

```
107 Возвращает _GetControlBlock(nativeData).nativeRefCount
```

<a id="sym-764458"></a>

## Vt_ArrayBase::_GetCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 110 · function

```
size_t & Vt_ArrayBase::_GetCapacity(void * nativeData)
```

Границы Ctags · строки 110–112

```
111 Возвращает _GetControlBlock(nativeData).capacity
```

<a id="sym-764459"></a>

## Vt_ArrayBase::_GetCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 113 · function

```
size_t const & Vt_ArrayBase::_GetCapacity(void * nativeData) const
```

Границы Ctags · строки 113–115

```
114 Возвращает _GetControlBlock(nativeData).capacity
```

<a id="sym-764460"></a>

## Vt_ArrayBase::_DetachCopyHook

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 117 · prototype

```
VT_API void Vt_ArrayBase::_DetachCopyHook(char const * funcName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764461"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 246 · function

```
VtArray::VtArray()
```

AST · строки 246–246

```
246 Инициализирует — : _data(nullptr)
246 Пустое тело функции.
```

<a id="sym-764462"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 261 · function

```
VtArray::VtArray(LegacyInputIterator first,LegacyInputIterator last,std::enable_if_t<!std::is_integral_v<LegacyInputIterator>> * =nullptr)
```

AST · строки 261–266

```
264 Инициализирует — : VtArray()
265 Вызывает assign(first, last)
```

<a id="sym-764463"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 269 · function

```
VtArray::VtArray(Vt_ArrayForeignDataSource * foreignSrc,ElementType * data,size_t size,bool addRef=true)
```

AST · строки 269–277

```
271 Инициализирует — : Vt_ArrayBase(foreignSrc) , _data(data)
273 Если (addRef)
274   Вызывает foreignSrc->_refCount.fetch_add(1, std::memory_order_relaxed)
276 Записывает в _shapeData.totalSize значение size
```

<a id="sym-764464"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 280 · function

```
VtArray::VtArray(VtArray const & other)
```

AST · строки 280–291

```
280 Инициализирует — : Vt_ArrayBase(other) , _data(other._data)
282 Если (!_data)
283   Завершает вызов без значения
285 Если (ARCH_LIKELY(!_foreignSource))
286   Вызывает _GetNativeRefCount(_data).fetch_add(1, std::memory_order_relaxed)
288 Иначе
289   Вызывает _foreignSource->_refCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-764465"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 295 · function

```
VtArray::VtArray(VtArray && other)
```

AST · строки 295–298

```
295 Инициализирует — : Vt_ArrayBase(std::move(other)) , _data(other._data)
297 Записывает в other._data значение nullptr
```

<a id="sym-764466"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 301 · function

```
VtArray::VtArray(std::initializer_list<ELEM> initializerList)
```

AST · строки 301–304

```
302 Инициализирует — : VtArray()
303 Вызывает assign(initializerList)
```

<a id="sym-764467"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 307 · function

```
VtArray::VtArray(size_t n)
```

AST · строки 307–310

```
308 Инициализирует — : VtArray()
309 Вызывает assign(n, value_type())
```

<a id="sym-764468"></a>

## VtArray::VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 313 · function

```
VtArray::VtArray(size_t n,value_type const & value)
```

AST · строки 313–316

```
314 Инициализирует — : VtArray()
315 Вызывает assign(n, value)
```

<a id="sym-764469"></a>

## VtArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 320 · function

```
VtArray & VtArray::operator =(VtArray const & other)
```

Границы Ctags · строки 320–326

```
323 Если (this != &other)
324   Записывает в *this значение VtArray(other)
325 Возвращает *this
```

<a id="sym-764470"></a>

## VtArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 330 · function

```
VtArray & VtArray::operator =(VtArray && other)
```

Границы Ctags · строки 330–338

```
331 Если (this == &other)
332   Возвращает *this
333 Вызывает _DecRef()
334 Записывает в static_cast<Vt_ArrayBase &>(*this) значение std::move(other)
335 Записывает в _data значение other._data
336 Записывает в other._data значение nullptr
337 Возвращает *this
```

<a id="sym-764471"></a>

## VtArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 341 · function

```
VtArray & VtArray::operator =(std::initializer_list<ELEM> initializerList)
```

Границы Ctags · строки 341–344

```
342 Вызывает this->assign(initializerList.begin(), initializerList.end())
343 Возвращает *this
```

<a id="sym-764472"></a>

## VtArray::~VtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 346 · function

```
VtArray::~VtArray()
```

Передаёт управление _DecRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 346–346

```
346 Вызывает _DecRef()
```

<a id="sym-764473"></a>

## VtArray::AsConst

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 356 · function

```
VtArray const & VtArray::AsConst() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 356–358

```
357 Возвращает *this
```

<a id="sym-764474"></a>

## VtArray::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 365 · function

```
iterator VtArray::begin()
```

AST · строки 365–365

```
365 Возвращает iterator(data())
```

<a id="sym-764475"></a>

## VtArray::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 368 · function

```
iterator VtArray::end()
```

AST · строки 368–368

```
368 Возвращает iterator(data() + size())
```

<a id="sym-764476"></a>

## VtArray::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 371 · function

```
const_iterator VtArray::begin() const
```

AST · строки 371–371

```
371 Возвращает const_iterator(data())
```

<a id="sym-764477"></a>

## VtArray::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 373 · function

```
const_iterator VtArray::end() const
```

AST · строки 373–373

```
373 Возвращает const_iterator(data() + size())
```

<a id="sym-764478"></a>

## VtArray::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 376 · function

```
const_iterator VtArray::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–376

```
376 Возвращает begin()
```

<a id="sym-764479"></a>

## VtArray::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 378 · function

```
const_iterator VtArray::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает end()
```

<a id="sym-764480"></a>

## VtArray::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 382 · function

```
reverse_iterator VtArray::rbegin()
```

AST · строки 382–382

```
382 Возвращает reverse_iterator(end())
```

<a id="sym-764481"></a>

## VtArray::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 385 · function

```
reverse_iterator VtArray::rend()
```

AST · строки 385–385

```
385 Возвращает reverse_iterator(begin())
```

<a id="sym-764482"></a>

## VtArray::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 388 · function

```
const_reverse_iterator VtArray::rbegin() const
```

AST · строки 388–390

```
389 Возвращает const_reverse_iterator(end())
```

<a id="sym-764483"></a>

## VtArray::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 392 · function

```
const_reverse_iterator VtArray::rend() const
```

AST · строки 392–394

```
393 Возвращает const_reverse_iterator(begin())
```

<a id="sym-764484"></a>

## VtArray::crbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 397 · function

```
const_reverse_iterator VtArray::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает rbegin()
```

<a id="sym-764485"></a>

## VtArray::crend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 399 · function

```
const_reverse_iterator VtArray::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает rend()
```

<a id="sym-764486"></a>

## VtArray::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 403 · function

```
pointer VtArray::data()
```

AST · строки 403–403

```
403 Вызывает _DetachIfNotUnique()
403 Возвращает _data
```

<a id="sym-764487"></a>

## VtArray::data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 405 · function

```
const_pointer VtArray::data() const
```

AST · строки 405–405

```
405 Возвращает _data
```

<a id="sym-764488"></a>

## VtArray::cdata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 407 · function

```
const_pointer VtArray::cdata() const
```

AST · строки 407–407

```
407 Возвращает _data
```

<a id="sym-764489"></a>

## VtArray::emplace_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 415 · function

```
void VtArray::emplace_back(Args &&...args)
```

AST · строки 415–438

```
417 Если (ARCH_UNLIKELY(_shapeData.otherDims[0]))
418   Вызывает TF_CODING_ERROR("Array rank %u != 1", _shapeData.GetRank())
419   Завершает вызов без значения
422 Объявляет — size_t curSize = size();
423 Если (ARCH_UNLIKELY( _foreignSource || !_IsUnique() || curSize == capacity()))
425   Объявляет — value_type *newData = _AllocateCopy( _data, _CapacityForSize(curSize + 1), curSize);
427   Операция — ::new (static_cast<void*>(newData + curSize)) value_type( std::forward<Args>(args)...)
429   Вызывает _DecRef()
430   Записывает в _data значение newData
432 Иначе
433   Операция — ::new (static_cast<void*>(_data + curSize)) value_type( std::forward<Args>(args)...)
437 Операция — ++_shapeData.totalSize
```

<a id="sym-764490"></a>

## VtArray::push_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 445 · function

```
void VtArray::push_back(ElementType const & element)
```

Передаёт управление emplace_back с аргументами element. Сам вызов записан как отдельная инструкция.

AST · строки 445–447

```
446 Вызывает emplace_back(element)
```

<a id="sym-764491"></a>

## VtArray::push_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 454 · function

```
void VtArray::push_back(ElementType && element)
```

AST · строки 454–456

```
455 Вызывает emplace_back(std::move(element))
```

<a id="sym-764492"></a>

## VtArray::pop_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 460 · function

```
void VtArray::pop_back()
```

AST · строки 460–471

```
462 Если (ARCH_UNLIKELY(_shapeData.otherDims[0]))
463   Вызывает TF_CODING_ERROR("Array rank %u != 1", _shapeData.GetRank())
464   Завершает вызов без значения
466 Вызывает _DetachIfNotUnique()
468 Вызывает (_data + size() - 1)->~value_type()
470 Операция — --_shapeData.totalSize
```

<a id="sym-764493"></a>

## VtArray::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 474 · function

```
size_t VtArray::size() const
```

AST · строки 474–474

```
474 Возвращает _shapeData.totalSize
```

<a id="sym-764494"></a>

## VtArray::capacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 480 · function

```
size_t VtArray::capacity() const
```

AST · строки 480–487

```
481 Если (!_data)
482   Возвращает 0
486 Возвращает ARCH_UNLIKELY(_foreignSource) ? size() : _GetCapacity(_data)
```

<a id="sym-764495"></a>

## VtArray::max_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 492 · function

```
size_t VtArray::max_size() const
```

AST · строки 492–499

```
497 Возвращает (std::numeric_limits<ptrdiff_t>::max() - 1 - sizeof(_ControlBlock)) / sizeof(value_type)
```

<a id="sym-764496"></a>

## VtArray::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 502 · function

```
bool VtArray::empty() const
```

AST · строки 502–502

```
502 Возвращает size() == 0
```

<a id="sym-764497"></a>

## VtArray::reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 507 · function

```
void VtArray::reserve(size_t num)
```

AST · строки 507–516

```
508 Если (num <= capacity())
509   Завершает вызов без значения
511 Объявляет — value_type *newData = _data ? _AllocateCopy(_data, num, size()) : _AllocateNew(num);
514 Вызывает _DecRef()
515 Записывает в _data значение newData
```

<a id="sym-764498"></a>

## VtArray::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 521 · function

```
reference VtArray::front()
```

AST · строки 521–521

```
521 Возвращает *begin()
```

<a id="sym-764499"></a>

## VtArray::front

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 524 · function

```
const_reference VtArray::front() const
```

AST · строки 524–524

```
524 Возвращает *begin()
```

<a id="sym-764500"></a>

## VtArray::cfront

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 527 · function

```
const_reference VtArray::cfront() const
```

AST · строки 527–527

```
527 Возвращает *begin()
```

<a id="sym-764501"></a>

## VtArray::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 532 · function

```
reference VtArray::back()
```

AST · строки 532–532

```
532 Возвращает *rbegin()
```

<a id="sym-764502"></a>

## VtArray::back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 535 · function

```
const_reference VtArray::back() const
```

AST · строки 535–535

```
535 Возвращает *rbegin()
```

<a id="sym-764503"></a>

## VtArray::cback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 538 · function

```
const_reference VtArray::cback() const
```

AST · строки 538–538

```
538 Возвращает *rbegin()
```

<a id="sym-764504"></a>

## VtArray::resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 545 · function

```
void VtArray::resize(size_t newSize)
```

AST · строки 545–547

```
546 Возвращает resize(newSize, value_type())
```

<a id="sym-764505"></a>

## VtArray::resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 551 · function

```
void VtArray::resize(size_t newSize,value_type const & value)
```

AST · строки 551–556

```
552 Возвращает resize(newSize, [&value](pointer b, pointer e) { std::uninitialized_fill(b, e, value); })
```

<a id="sym-764506"></a>

## VtArray::resize::__anonc69a52360102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 553 · function

```
VtArray::resize::__anonc69a52360102(pointer b, pointer e)
```

Лямбда AST · строки 553–555

```
553 Захват лямбды — [&value]
554 Вызывает std::uninitialized_fill(b, e, value)
```

<a id="sym-764507"></a>

## VtArray::resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 560 · function

```
void VtArray::resize(size_t newSize,value_type & value)
```

AST · строки 560–562

```
561 Возвращает resize(newSize, const_cast<value_type const &>(value))
```

<a id="sym-764508"></a>

## VtArray::resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 566 · function

```
void VtArray::resize(size_t newSize,value_type && value)
```

AST · строки 566–568

```
567 Возвращает resize(newSize, const_cast<value_type const &>(value))
```

<a id="sym-764509"></a>

## VtArray::resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 575 · function

```
void VtArray::resize(size_t newSize,FillElemsFn && fillElems)
```

AST · строки 575–627

```
576 Объявляет — const size_t oldSize = size();
577 Если (oldSize == newSize)
578   Завершает вызов без значения
580 Если (newSize == 0)
581   Вызывает clear()
582   Завершает вызов без значения
585 Объявляет — const bool growing = newSize > oldSize;
586 Объявляет — value_type *newData = _data;
588 Если (!_data)
590   Записывает в newData значение _AllocateNew(newSize)
591   Вызывает std::forward<FillElemsFn>(fillElems)(newData, newData + newSize)
593 Иначе
593   Если (_IsUnique())
594     Если (growing)
595       Если (newSize > _GetCapacity(_data))
596         Записывает в newData значение _AllocateCopy(_data, newSize, oldSize)
599       Вызывает std::forward<FillElemsFn>(fillElems)(newData + oldSize, newData + newSize)
602     Иначе
604       Цикл — for (auto *cur = newData + newSize, *end = newData + oldSize; cur != end; ++cur)
606         Вызывает cur->~value_type()
610   Иначе
611     Записывает в newData значение _AllocateCopy(_data, newSize, growing ? oldSize : newSize)
613     Если (growing)
615       Вызывает std::forward<FillElemsFn>(fillElems)(newData + oldSize, newData + newSize)
621 Если (newData != _data)
622   Вызывает _DecRef()
623   Записывает в _data значение newData
626 Записывает в _shapeData.totalSize значение newSize
```

<a id="sym-764510"></a>

## VtArray::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 630 · function

```
void VtArray::clear()
```

AST · строки 630–644

```
631 Если (!_data)
632   Завершает вызов без значения
633 Если (_IsUnique())
635   Цикл — for (value_type *p = _data, *e = _data + size(); p != e; ++p)
636     Вызывает p->~value_type()
639 Иначе
641   Вызывает _DecRef()
643 Вызывает _shapeData.clear()
```

<a id="sym-764511"></a>

## VtArray::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 648 · function

```
iterator VtArray::insert(const_iterator pos,value_type const & value)
```

AST · строки 648–661

```
652 Объявляет — const const_pointer valuePtr = std::addressof(value);
653 Если (std::less_equal<const_pointer>{}(cdata(), valuePtr) && std::less<const_pointer>{}(valuePtr, cdata() + size()))
655   Объявляет — value_type tmp { value };
656   Возвращает insert(pos, std::make_move_iterator(std::addressof(tmp)), std::make_move_iterator(std::addressof(tmp) + 1))
660 Возвращает insert(pos, valuePtr, valuePtr + 1)
```

<a id="sym-764512"></a>

## VtArray::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 665 · function

```
iterator VtArray::insert(const_iterator pos,value_type && value)
```

AST · строки 665–680

```
669 Объявляет — const const_pointer valuePtr = std::addressof(value);
670 Если (std::less_equal<const_pointer>{}(cdata(), valuePtr) && std::less<const_pointer>{}(valuePtr, cdata() + size()))
672   Объявляет — value_type tmp { std::move(value) };
673   Возвращает insert(pos, std::make_move_iterator(std::addressof(tmp)), std::make_move_iterator(std::addressof(tmp) + 1))
677 Возвращает insert(pos, std::make_move_iterator(valuePtr), std::make_move_iterator(valuePtr + 1))
```

<a id="sym-764513"></a>

## VtArray::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 685 · function

```
iterator VtArray::insert(const_iterator pos,size_t count,value_type const & fill)
```

AST · строки 685–700

```
689 Объявляет — const const_pointer fillPtr = std::addressof(fill);
690 Если (std::less_equal<const_pointer>{}(cdata(), fillPtr) && std::less<const_pointer>{}(fillPtr, cdata() + size()))
692   Объявляет — value_type tmp { fill };
693   Возвращает insert(pos, count, [&tmp](pointer b, pointer e) { std::uninitialized_fill(b, e, tmp); })
697 Возвращает insert(pos, count, [&fill](pointer b, pointer e) { std::uninitialized_fill(b, e, fill); })
```

<a id="sym-764514"></a>

## VtArray::insert::__anonc69a52360202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 693 · function

```
VtArray::insert::__anonc69a52360202(pointer b, pointer e)
```

Лямбда AST · строки 693–695

```
693 Захват лямбды — [&tmp]
694 Вызывает std::uninitialized_fill(b, e, tmp)
```

<a id="sym-764515"></a>

## VtArray::insert::__anonc69a52360302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 697 · function

```
VtArray::insert::__anonc69a52360302(pointer b, pointer e)
```

Лямбда AST · строки 697–699

```
697 Захват лямбды — [&fill]
698 Вызывает std::uninitialized_fill(b, e, fill)
```

<a id="sym-764516"></a>

## VtArray::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 705 · function

```
iterator VtArray::insert(const_iterator pos,std::initializer_list<ELEM> ilist)
```

AST · строки 705–707

```
706 Возвращает insert(pos, ilist.begin(), ilist.end())
```

<a id="sym-764517"></a>

## VtArray::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 716 · function

```
std::enable_if_t<!std::is_integral_v<LegacyInputIterator>,iterator> VtArray::insert(const_iterator pos,LegacyInputIterator first,LegacyInputIterator last)
```

AST · строки 716–723

```
719 Возвращает insert(pos, std::distance(first, last), [&first, &last](pointer b, pointer e) { std::uninitialized_copy(first, last, b); })
```

<a id="sym-764518"></a>

## VtArray::insert::__anonc69a52360402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 720 · function

```
VtArray::insert::__anonc69a52360402(pointer b, pointer e)
```

Лямбда AST · строки 720–722

```
720 Захват лямбды — [&first, &last]
721 Вызывает std::uninitialized_copy(first, last, b)
```

<a id="sym-764519"></a>

## VtArray::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 735 · function

```
std::enable_if_t<!std::is_integral_v<std::decay_t<FillElemsFn>>,iterator> VtArray::insert(const_iterator pos,size_t count,FillElemsFn && fillElems)
```

AST · строки 735–800

```
736 Если (count == 0)
737   Возвращает begin() + std::distance(cbegin(), pos)
739 Если (empty())
740   Вызывает resize(count, std::forward<FillElemsFn>(fillElems))
741   Возвращает begin()
744 Объявляет — const size_t newSize = size() + count;
745 Если (_IsUnique())
746   Если (newSize <= capacity())
748     Объявляет — iterator ncpos = begin() + std::distance(cbegin(), pos);
749     Объявляет — iterator iend = end();
750     Если (pos != cend())
753       Вызывает std::uninitialized_copy( std::make_move_iterator(iend-count), std::make_move_iterator(iend), iend)
756       Вызывает std::move_backward(ncpos, iend-count, iend)
759     Объявляет — value_type *p = std::addressof(*ncpos);
760     Вызывает std::forward<FillElemsFn>(fillElems)(p, p + count)
762     Записывает в _shapeData.totalSize значение newSize
763     Возвращает ncpos
765   Иначе
767     Объявляет — value_type* newData = _AllocateNew(newSize);
768     Объявляет — size_t posOffset = std::distance(cbegin(), pos);
769     Вызывает std::uninitialized_copy( std::make_move_iterator(begin()), std::make_move_iterator(begin() + posOffset), newData)
772     Вызывает std::uninitialized_copy( std::make_move_iterator(begin() + posOffset), std::make_move_iterator(end()), newData + posOffset + count)
777     Вызывает _DecRef()
778     Записывает в _data значение newData
779     Записывает в _shapeData.totalSize значение newSize
780     Вызывает std::forward<FillElemsFn>(fillElems)( newData + posOffset, newData + posOffset + count)
782     Возвращает begin() + posOffset
785 Иначе
787   Объявляет — value_type* newData = _AllocateNew(newSize);
788   Объявляет — size_t posOffset = std::distance(cbegin(), pos);
789   Вызывает std::uninitialized_copy(cbegin(), pos, newData)
790   Вызывает std::uninitialized_copy(pos, cend(), newData + posOffset + count)
792   Вызывает _DecRef()
793   Записывает в _data значение newData
794   Записывает в _shapeData.totalSize значение newSize
795   Вызывает std::forward<FillElemsFn>(fillElems)( newData + posOffset, newData + posOffset + count)
797   Возвращает begin() + posOffset
```

<a id="sym-764520"></a>

## VtArray::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 814 · function

```
iterator VtArray::erase(const_iterator pos)
```

AST · строки 814–817

```
815 Вызывает TF_DEV_AXIOM(pos != cend())
816 Возвращает erase(pos, pos+1)
```

<a id="sym-764521"></a>

## VtArray::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 834 · function

```
iterator VtArray::erase(const_iterator first,const_iterator last)
```

AST · строки 834–877

```
835 Если (first == last)
836   Возвращает std::next(begin(), std::distance(cbegin(), last))
838 Если ((first == cbegin()) && (last == cend()))
839   Вызывает clear()
840   Возвращает end()
845 Объявляет — value_type* removeStart = std::next(_data, std::distance(cbegin(), first));
847 Объявляет — value_type* removeEnd = std::next(_data, std::distance(cbegin(), last));
848 Объявляет — value_type* endIt = std::next(_data, size());
849 Объявляет — size_t newSize = size() - std::distance(first, last);
850 Если (_IsUnique())
853   Объявляет — value_type* deleteIt = std::move(removeEnd, endIt, removeStart);
854   Цикл — for (; deleteIt != endIt; ++deleteIt)
855     Вызывает deleteIt->~value_type()
857   Записывает в _shapeData.totalSize значение newSize
858   Возвращает iterator(removeStart)
859 Иначе
864   Объявляет — value_type* newData = _AllocateNew(newSize);
865   Объявляет — value_type* newMiddle = std::uninitialized_copy( _data, removeStart, newData);
867   Объявляет — value_type* newEnd = std::uninitialized_copy( removeEnd, endIt, newMiddle);
869   Вызывает TF_DEV_AXIOM(newEnd == std::next(newData, newSize))
870   Вызывает TF_DEV_AXIOM(std::distance(newData, newMiddle) == std::distance(_data, removeStart))
872   Вызывает _DecRef()
873   Записывает в _data значение newData
874   Записывает в _shapeData.totalSize значение newSize
875   Возвращает iterator(newMiddle)
```

<a id="sym-764522"></a>

## VtArray::assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 887 · function

```
std::enable_if<!std::is_integral<ForwardIter>::value>::type VtArray::assign(ForwardIter first,ForwardIter last)
```

AST · строки 887–896

```
888 Операция — struct _Copier { void operator()(pointer b, pointer e) const { std::uninitialized_copy(first, last, b); } ForwardIter const &first, &last; }
894 Вызывает clear()
895 Вызывает resize(std::distance(first, last), _Copier { first, last })
```

<a id="sym-764523"></a>

## VtArray::assign::_Copier::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 889 · function

```
void VtArray::assign::_Copier::operator ()(pointer b,pointer e) const
```

Передаёт управление std::uninitialized_copy с аргументами first, last, b. Сам вызов записан как отдельная инструкция.

AST · строки 889–891

```
890 Вызывает std::uninitialized_copy(first, last, b)
```

<a id="sym-764524"></a>

## VtArray::assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 904 · function

```
void VtArray::assign(size_t n,const value_type & fill)
```

AST · строки 904–913

```
905 Операция — struct _Filler { void operator()(pointer b, pointer e) const { std::uninitialized_fill(b, e, fill); } const value_type &fill; }
911 Вызывает clear()
912 Вызывает resize(n, _Filler { fill })
```

<a id="sym-764525"></a>

## VtArray::assign::_Filler::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 906 · function

```
void VtArray::assign::_Filler::operator ()(pointer b,pointer e) const
```

Передаёт управление std::uninitialized_fill с аргументами b, e, fill. Сам вызов записан как отдельная инструкция.

AST · строки 906–908

```
907 Вызывает std::uninitialized_fill(b, e, fill)
```

<a id="sym-764526"></a>

## VtArray::assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 920 · function

```
void VtArray::assign(std::initializer_list<ELEM> initializerList)
```

AST · строки 920–922

```
921 Вызывает assign(initializerList.begin(), initializerList.end())
```

<a id="sym-764527"></a>

## VtArray::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 925 · function

```
void VtArray::swap(VtArray & other)
```

AST · строки 925–929

```
926 Вызывает std::swap(_data, other._data)
927 Вызывает std::swap(_shapeData, other._shapeData)
928 Вызывает std::swap(_foreignSource, other._foreignSource)
```

<a id="sym-764528"></a>

## VtArray::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 934 · function

```
ElementType & VtArray::operator [](size_t index)
```

Границы Ctags · строки 934–936

```
935 Возвращает data()[index]
```

<a id="sym-764529"></a>

## VtArray::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 939 · function

```
ElementType const & VtArray::operator [](size_t index) const
```

Границы Ctags · строки 939–941

```
940 Возвращает data()[index]
```

<a id="sym-764530"></a>

## VtArray::IsIdentical

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 945 · function

```
bool VtArray::IsIdentical(VtArray const & other) const
```

AST · строки 945–950

```
946 Возвращает _data == other._data && _shapeData == other._shapeData && _foreignSource == other._foreignSource
```

<a id="sym-764531"></a>

## VtArray::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 953 · function

```
bool VtArray::operator ==(VtArray const & other) const
```

AST · строки 953–957

```
954 Возвращает IsIdentical(other) || (*_GetShapeData() == *other._GetShapeData() && std::equal(cbegin(), cend(), other.cbegin()))
```

<a id="sym-764532"></a>

## VtArray::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 960 · function

```
bool VtArray::operator !=(VtArray const & other) const
```

AST · строки 960–962

```
961 Возвращает !(*this == other)
```

<a id="sym-764533"></a>

## VtArray::MakeUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 971 · function

```
bool VtArray::MakeUnique()
```

Возвращает результат _DetachIfNotUnique с аргументами /*invokeHook=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–973

```
972 Возвращает _DetachIfNotUnique(/*invokeHook=*/false)
```

<a id="sym-764534"></a>

## VtArray::_GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 977 · function

```
Vt_ShapeData const * VtArray::_GetShapeData() const
```

Применяет унарный оператор & к _shapeData и возвращает результат.

AST · строки 977–979

```
978 Возвращает &_shapeData
```

<a id="sym-764535"></a>

## VtArray::_GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 980 · function

```
Vt_ShapeData * VtArray::_GetShapeData()
```

Применяет унарный оператор & к _shapeData и возвращает результат.

AST · строки 980–982

```
981 Возвращает &_shapeData
```

<a id="sym-764536"></a>

## VtArray::_Streamer::_Streamer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 987 · function

```
VtArray::_Streamer::_Streamer(const_pointer data)
```

AST · строки 987–987

```
987 Инициализирует — : _p(data)
987 Пустое тело функции.
```

<a id="sym-764537"></a>

## VtArray::_Streamer::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 988 · function

```
void VtArray::_Streamer::operator ()(std::ostream & out) const
```

Передаёт управление VtStreamOut с аргументами *_p++, out. Сам вызов записан как отдельная инструкция.

AST · строки 988–990

```
989 Вызывает VtStreamOut(*_p++, out)
```

<a id="sym-764538"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 998 · function

```
std::ostream & operator <<(std::ostream & out,const VtArray & self)
```

Границы Ctags · строки 998–1002

```
999 Объявляет — VtArray::_Streamer streamer(self.cdata());
1000 Вызывает VtStreamOutArray(out, self._GetShapeData(), streamer)
1001 Возвращает out
```

<a id="sym-764539"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1005 · function

```
void swap(VtArray & lhs,VtArray & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1005–1007

```
1006 Вызывает lhs.swap(rhs)
```

<a id="sym-764540"></a>

## VtArray::_DetachIfNotUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1009 · function

```
bool VtArray::_DetachIfNotUnique(bool invokeHook=true)
```

AST · строки 1009–1021

```
1010 Если (_IsUnique())
1011   Возвращает false
1014 Если (invokeHook)
1015   Вызывает _DetachCopyHook(__ARCH_PRETTY_FUNCTION__)
1017 Объявляет — auto *newData = _AllocateCopy(_data, size(), size());
1018 Вызывает _DecRef()
1019 Записывает в _data значение newData
1020 Возвращает true
```

<a id="sym-764541"></a>

## VtArray::_IsUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1023 · function

```
bool VtArray::_IsUnique() const
```

AST · строки 1023–1026

```
1024 Возвращает !_data || (ARCH_LIKELY(!_foreignSource) && _GetNativeRefCount(_data) == 1)
```

<a id="sym-764542"></a>

## VtArray::_CapacityForSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1028 · function

```
size_t VtArray::_CapacityForSize(size_t sz) const
```

AST · строки 1028–1035

```
1030 Объявляет — size_t cap = 1;
1031 Цикл с условием — while (cap < sz)
1032   Обновляет cap операцией += с cap
1034 Возвращает cap
```

<a id="sym-764543"></a>

## VtArray::_AllocateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1037 · function

```
value_type * VtArray::_AllocateNew(size_t capacity)
```

AST · строки 1037–1052

```
1038 Объявляет — TfAutoMallocTag2 tag("VtArray::_AllocateNew", __ARCH_PRETTY_FUNCTION__);
1043 Объявляет — size_t numBytes = (capacity <= max_size()) ? sizeof(_ControlBlock) + capacity * sizeof(value_type) : std::numeric_limits<size_t>::max();
1046 Объявляет — void *data = ::operator new(numBytes);
1048 Операция — ::new (data) _ControlBlock(/*count=*/1, capacity)
1050 Возвращает reinterpret_cast<value_type *>( static_cast<_ControlBlock *>(data) + 1)
```

<a id="sym-764544"></a>

## VtArray::_AllocateCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1054 · function

```
value_type * VtArray::_AllocateCopy(value_type * src,size_t newCapacity,size_t numToCopy)
```

AST · строки 1054–1060

```
1057 Объявляет — value_type *newData = _AllocateNew(newCapacity);
1058 Вызывает std::uninitialized_copy(src, src + numToCopy, newData)
1059 Возвращает newData
```

<a id="sym-764545"></a>

## VtArray::_DecRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1062 · function

```
void VtArray::_DecRef()
```

AST · строки 1062–1089

```
1063 Если (!_data)
1064   Завершает вызов без значения
1065 Если (ARCH_LIKELY(!_foreignSource))
1067   Если (_GetNativeRefCount(_data).fetch_sub( 1, std::memory_order_release) == 1)
1069     Вызывает std::atomic_thread_fence(std::memory_order_acquire)
1070     Цикл — for (value_type *p = _data, *e = _data + _shapeData.totalSize; p != e; ++p)
1072       Вызывает p->~value_type()
1074     Вызывает ::operator delete(static_cast<void *>( std::addressof(_GetControlBlock(_data))))
1078 Иначе
1081   Если (_foreignSource->_refCount.fetch_sub( 1, std::memory_order_release) == 1)
1083     Вызывает std::atomic_thread_fence(std::memory_order_acquire)
1084     Вызывает _foreignSource->_ArraysDetached()
1087 Записывает в _foreignSource значение nullptr
1088 Записывает в _data значение nullptr
```

<a id="sym-764546"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1107 · function

```
TfHashAppend(HashState & h,VtArray<ELEM> const & array)
```

AST · строки 1107–1111

```
1109 Вызывает h.Append(array.size())
1110 Вызывает h.AppendContiguous(array.cdata(), array.size())
```

<a id="sym-764547"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1115 · function

```
std::enable_if<VtIsHashable<ELEM> (),size_t>::type hash_value(VtArray<ELEM> const & array)
```

AST · строки 1115–1117

```
1116 Возвращает TfHash()(array)
```

<a id="sym-764548"></a>

## Vt_ArrayOpHelp::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1125 · function

```
T Vt_ArrayOpHelp::Add(T l,T r)
```

AST · строки 1125–1125

```
1125 Возвращает l + r
```

<a id="sym-764549"></a>

## Vt_ArrayOpHelp::Sub

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1126 · function

```
T Vt_ArrayOpHelp::Sub(T l,T r)
```

AST · строки 1126–1126

```
1126 Возвращает l - r
```

<a id="sym-764550"></a>

## Vt_ArrayOpHelp::Mul

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1127 · function

```
T Vt_ArrayOpHelp::Mul(T l,T r)
```

AST · строки 1127–1127

```
1127 Возвращает l * r
```

<a id="sym-764551"></a>

## Vt_ArrayOpHelp::Div

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1128 · function

```
T Vt_ArrayOpHelp::Div(T l,T r)
```

AST · строки 1128–1128

```
1128 Возвращает l / r
```

<a id="sym-764552"></a>

## Vt_ArrayOpHelp::Mod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1129 · function

```
T Vt_ArrayOpHelp::Mod(T l,T r)
```

AST · строки 1129–1129

```
1129 Возвращает l % r
```

<a id="sym-764553"></a>

## Vt_ArrayOpHelpScalar::Mul

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1134 · function

```
T Vt_ArrayOpHelpScalar::Mul(T l,double r)
```

AST · строки 1134–1134

```
1134 Возвращает l * r
```

<a id="sym-764554"></a>

## Vt_ArrayOpHelpScalar::Mul

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1135 · function

```
T Vt_ArrayOpHelpScalar::Mul(double l,T r)
```

AST · строки 1135–1135

```
1135 Возвращает l * r
```

<a id="sym-764555"></a>

## Vt_ArrayOpHelpScalar::Div

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1136 · function

```
T Vt_ArrayOpHelpScalar::Div(T l,double r)
```

AST · строки 1136–1136

```
1136 Возвращает l / r
```

<a id="sym-764556"></a>

## Vt_ArrayOpHelpScalar::Div

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1137 · function

```
T Vt_ArrayOpHelpScalar::Div(double l,T r)
```

AST · строки 1137–1137

```
1137 Возвращает l / r
```

<a id="sym-764557"></a>

## Vt_ArrayOpHelp::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1144 · function

```
bool Vt_ArrayOpHelp::Add(bool l,bool r)
```

AST · строки 1144–1144

```
1144 Возвращает l | r
```

<a id="sym-764558"></a>

## Vt_ArrayOpHelp::Sub

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1145 · function

```
bool Vt_ArrayOpHelp::Sub(bool l,bool r)
```

AST · строки 1145–1145

```
1145 Возвращает l ^ r
```

<a id="sym-764559"></a>

## Vt_ArrayOpHelp::Mul

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1146 · function

```
bool Vt_ArrayOpHelp::Mul(bool l,bool r)
```

AST · строки 1146–1146

```
1146 Возвращает l & r
```

<a id="sym-764560"></a>

## Vt_ArrayOpHelp::Div

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1147 · function

```
bool Vt_ArrayOpHelp::Div(bool l,bool r)
```

AST · строки 1147–1147

```
1147 Возвращает l
```

<a id="sym-764561"></a>

## Vt_ArrayOpHelp::Mod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1148 · function

```
bool Vt_ArrayOpHelp::Mod(bool l,bool r)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1148–1148

```
1148 Возвращает false
```

<a id="sym-764562"></a>

## Vt_ArrayOpHelpScalar::Mul

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1153 · function

```
bool Vt_ArrayOpHelpScalar::Mul(bool l,double r)
```

AST · строки 1153–1153

```
1153 Возвращает l && (r != 0.0)
```

<a id="sym-764563"></a>

## Vt_ArrayOpHelpScalar::Mul

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1154 · function

```
bool Vt_ArrayOpHelpScalar::Mul(double l,bool r)
```

AST · строки 1154–1154

```
1154 Возвращает (l != 0.0) && r
```

<a id="sym-764564"></a>

## Vt_ArrayOpHelpScalar::Div

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1155 · function

```
bool Vt_ArrayOpHelpScalar::Div(bool l,double r)
```

AST · строки 1155–1155

```
1155 Возвращает (r == 0.0) || l
```

<a id="sym-764565"></a>

## Vt_ArrayOpHelpScalar::Div

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1156 · function

```
bool Vt_ArrayOpHelpScalar::Div(double l,bool r)
```

AST · строки 1156–1156

```
1156 Возвращает !r || (l != 0.0)
```

<a id="sym-764566"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1205 · function

```
VtArray<T> operator -(VtArray<T> const & a)
```

AST · строки 1205–1210

```
1206 Объявляет — VtArray<T> ret(a.size());
1207 Вызывает std::transform(a.begin(), a.end(), ret.begin(), [](T const &x) { return -x; })
1209 Возвращает ret
```

<a id="sym-764567"></a>

## operator -::__anonc69a52360502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/array.h, строка 1208 · function

```
operator -::__anonc69a52360502(T const &x)
```

Лямбда AST · строки 1208–1208

```
1208 Захват лямбды — []
1208 Возвращает -x
```

<a id="sym-764568"></a>

## VtArrayEdit::VtArrayEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 61 · prototype

```
VtArrayEdit::VtArrayEdit()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-764569"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 64 · function

```
bool operator ==(VtArrayEdit const & x,VtArrayEdit const & y)
```

AST · строки 64–66

```
65 Возвращает std::tie(x._literals, x._ops) == std::tie(y._literals, y._ops)
```

<a id="sym-764570"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 68 · function

```
bool operator !=(VtArrayEdit const & x,VtArrayEdit const & y)
```

AST · строки 68–70

```
69 Возвращает !(x == y)
```

<a id="sym-764571"></a>

## VtArrayEdit::IsIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 75 · function

```
bool VtArrayEdit::IsIdentity() const
```

Возвращает результат _ops.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–77

```
76 Возвращает _ops.IsEmpty()
```

<a id="sym-764572"></a>

## VtArrayEdit::GetLiterals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 80 · function

```
TfSpan<const ElementType> VtArrayEdit::GetLiterals() const
```

AST · строки 80–82

```
81 Возвращает _literals
```

<a id="sym-764573"></a>

## VtArrayEdit::GetMutableLiterals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 87 · function

```
TfSpan<ElementType> VtArrayEdit::GetMutableLiterals()
```

AST · строки 87–89

```
88 Возвращает _literals
```

<a id="sym-764574"></a>

## VtArrayEdit::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 96 · function

```
VtArrayEdit VtArrayEdit::ComposeOver(VtArrayEdit const & weaker)
```

AST · строки 96–101

```
97 Если (IsIdentity())
98   Возвращает weaker
100 Возвращает _ComposeEdits(weaker)
```

<a id="sym-764575"></a>

## VtArrayEdit::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 104 · function

```
VtArrayEdit VtArrayEdit::ComposeOver(VtArrayEdit && weaker)
```

AST · строки 104–109

```
105 Если (IsIdentity())
106   Возвращает std::move(weaker)
108 Возвращает _ComposeEdits(std::move(weaker))
```

<a id="sym-764576"></a>

## VtArrayEdit::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 112 · function

```
VtArrayEdit VtArrayEdit::ComposeOver(VtArrayEdit const & weaker) const
```

AST · строки 112–117

```
113 Если (IsIdentity())
114   Возвращает weaker
116 Возвращает _ComposeEdits(weaker)
```

<a id="sym-764577"></a>

## VtArrayEdit::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 120 · function

```
VtArrayEdit VtArrayEdit::ComposeOver(VtArrayEdit && weaker) const
```

AST · строки 120–125

```
121 Если (IsIdentity())
122   Возвращает std::move(weaker)
124 Возвращает _ComposeEdits(std::move(weaker))
```

<a id="sym-764578"></a>

## VtArrayEdit::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 128 · function

```
Array VtArrayEdit::ComposeOver(Array const & weaker) const
```

AST · строки 128–133

```
129 Если (IsIdentity())
130   Возвращает weaker
132 Возвращает _ApplyEdits(weaker)
```

<a id="sym-764579"></a>

## VtArrayEdit::ComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 136 · function

```
Array VtArrayEdit::ComposeOver(Array && weaker) const
```

AST · строки 136–141

```
137 Если (IsIdentity())
138   Возвращает std::move(weaker)
140 Возвращает _ApplyEdits(weaker)
```

<a id="sym-764580"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 170 · function

```
std::ostream & operator <<(std::ostream & out,const VtArrayEdit self)
```

AST · строки 170–176

```
171 Объявляет — auto streamElem = [&](int64_t index) -> std::ostream & { return VtStreamOut(self._literals[index], out); };
174 Возвращает Vt_ArrayEditStreamImpl( self._ops, self._literals.size(), streamElem, out)
```

<a id="sym-764581"></a>

## VtArrayEdit::operator <<::__anon88de493c0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 171 · function

```
std::ostream & VtArrayEdit::operator <<::__anon88de493c0102(int64_t index)
```

Лямбда AST · строки 171–173

```
171 Захват лямбды — [&]
172 Возвращает VtStreamOut(self._literals[index], out)
```

<a id="sym-764582"></a>

## VtArrayEdit::StreamCustom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 185 · function

```
std::ostream & VtArrayEdit::StreamCustom(std::ostream & out,UnaryOp && unaryOp) const
```

AST · строки 185–192

```
186 Объявляет — auto streamElem = [&](int64_t index) -> std::ostream & { return VtStreamOut( std::forward<UnaryOp>(unaryOp)(_literals[index]), out); };
191 Возвращает Vt_ArrayEditStreamImpl(_ops, _literals.size(), streamElem, out)
```

<a id="sym-764583"></a>

## VtArrayEdit::StreamCustom::__anon88de493c0202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 186 · function

```
std::ostream & VtArrayEdit::StreamCustom::__anon88de493c0202(int64_t index)
```

Лямбда AST · строки 186–190

```
186 Захват лямбды — [&]
187 Возвращает VtStreamOut( std::forward<UnaryOp>(unaryOp)(_literals[index]), out)
```

<a id="sym-764584"></a>

## VtArrayEdit::_ApplyEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 206 · prototype

```
Array VtArrayEdit::_ApplyEdits(Array && weaker) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764585"></a>

## VtArrayEdit::_ApplyEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 207 · function

```
Array VtArrayEdit::_ApplyEdits(Array const & weaker) const
```

Возвращает результат _ApplyEdits с аргументами Array {weaker}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–209

```
208 Возвращает _ApplyEdits(Array {weaker})
```

<a id="sym-764586"></a>

## VtArrayEdit::_ComposeEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 211 · prototype

```
VtArrayEdit VtArrayEdit::_ComposeEdits(VtArrayEdit && weaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-764587"></a>

## VtArrayEdit::_ComposeEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 212 · prototype

```
VtArrayEdit VtArrayEdit::_ComposeEdits(VtArrayEdit const & weaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-764588"></a>

## VtArrayEdit::_ComposeEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 214 · function

```
VtArrayEdit VtArrayEdit::_ComposeEdits(VtArrayEdit && weaker) const
```

AST · строки 214–216

```
215 Возвращает VtArrayEdit(*this)._ComposeEdits(std::move(weaker))
```

<a id="sym-764589"></a>

## VtArrayEdit::_ComposeEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 217 · function

```
VtArrayEdit VtArrayEdit::_ComposeEdits(VtArrayEdit const & weaker) const
```

AST · строки 217–219

```
218 Возвращает VtArrayEdit(*this)._ComposeEdits(weaker)
```

<a id="sym-764590"></a>

## Vt_ArrayEditStreamImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 226 · prototype

```
VT_API std::ostream & Vt_ArrayEditStreamImpl(Vt_ArrayEditOps const & ops,size_t literalsSize,TfFunctionRef<std::ostream & (int64_t index)> streamElem,std::ostream & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-764591"></a>

## Vt_ArrayEditHashAccess::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 234 · function

```
void Vt_ArrayEditHashAccess::Append(HashState & h,Edit const & edit)
```

Передаёт управление h.Append с аргументами edit._literals, edit._ops. Сам вызов записан как отдельная инструкция.

AST · строки 234–236

```
235 Вызывает h.Append(edit._literals, edit._ops)
```

<a id="sym-764592"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 241 · function

```
std::enable_if_t<VtIsHashable<ELEM> ()> TfHashAppend(HashState & h,VtArrayEdit<ELEM> const & edit)
```

Передаёт управление Vt_ArrayEditHashAccess::Append с аргументами h, edit. Сам вызов записан как отдельная инструкция.

AST · строки 241–243

```
242 Вызывает Vt_ArrayEditHashAccess::Append(h, edit)
```

<a id="sym-764593"></a>

## VtArrayEdit::_ApplyEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 247 · function

```
VtArray<ELEM> VtArrayEdit::_ApplyEdits(Array && weaker) const
```

AST · строки 247–306

```
249 Вызывает TRACE_FUNCTION()
252 Объявляет — Array result = std::move(weaker);
253 Объявляет — Array const &cresult = result;
255 Объявляет — Array const &literals = _literals;
256 Объявляет — const auto numLiterals = literals.size();
264 Вызывает _ops.ForEachValid(numLiterals, cresult.size(), [&](_Ops::Op op, int64_t a1, int64_t a2) { switch (op) { case _Ops::OpWriteLiteral: result[a2] = literals[a1]; break; case _Ops::OpWriteRef: // a1: result index -> a2: result index. result[a2] = cresult[a1]; break; case _Ops::OpInsertLiteral: // a1: literal index -> a2: result index. result.insert(result.cbegin() + a2, literals[a1]); break; case _Ops::OpInsertRef: // a1: result index -> a2: result index. result.insert(result.cbegin() + a2, cresult[a1]); break; case _Ops::OpEraseRef: // a1: result index, (a2: unused) result.erase(result.cbegin() + a1); break; case _Ops::OpMinSize: // a1: minimum size, (a2: unused) if (result.size() < static_cast<size_t>(a1)) { result.resize(a1); } break; case _Ops::OpMinSizeFill: // a1: minimum size, a2: literal index. if (result.size() < static_cast<size_t>(a1)) { result.resize(a1, literals[a2]); } break; case _Ops::OpSetSize: // a1: explicit size, (a2: unused) result.resize(a1); break; case _Ops::OpSetSizeFill: // a1: explicit size, a2: literal index. result.resize(a1, literals[a2]); break; case _Ops::OpMaxSize: // a1: maximum size, a2: unused if (result.size() > static_cast<size_t>(a1)) { result.resize(a1); } break; }; })
305 Возвращает result
```

<a id="sym-764594"></a>

## VtArrayEdit::_ApplyEdits::__anon88de493c0302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 265 · function

```
VtArrayEdit::_ApplyEdits::__anon88de493c0302(_Ops::Op op, int64_t a1, int64_t a2)
```

Лямбда AST · строки 265–304

```
265 Захват лямбды — [&]
266 Выбор ветви — switch (op)
267   Ветка _Ops::OpWriteLiteral
268     Записывает в result[a2] значение literals[a1]
269     Выходит из ближайшего цикла или switch — break;
270   Ветка _Ops::OpWriteRef
271     Записывает в result[a2] значение cresult[a1]
272     Выходит из ближайшего цикла или switch — break;
273   Ветка _Ops::OpInsertLiteral
274     Вызывает result.insert(result.cbegin() + a2, literals[a1])
275     Выходит из ближайшего цикла или switch — break;
276   Ветка _Ops::OpInsertRef
277     Вызывает result.insert(result.cbegin() + a2, cresult[a1])
278     Выходит из ближайшего цикла или switch — break;
279   Ветка _Ops::OpEraseRef
280     Вызывает result.erase(result.cbegin() + a1)
281     Выходит из ближайшего цикла или switch — break;
282   Ветка _Ops::OpMinSize
283     Если (result.size() < static_cast<size_t>(a1))
284       Вызывает result.resize(a1)
286     Выходит из ближайшего цикла или switch — break;
287   Ветка _Ops::OpMinSizeFill
288     Если (result.size() < static_cast<size_t>(a1))
289       Вызывает result.resize(a1, literals[a2])
291     Выходит из ближайшего цикла или switch — break;
292   Ветка _Ops::OpSetSize
293     Вызывает result.resize(a1)
294     Выходит из ближайшего цикла или switch — break;
295   Ветка _Ops::OpSetSizeFill
296     Вызывает result.resize(a1, literals[a2])
297     Выходит из ближайшего цикла или switch — break;
298   Ветка _Ops::OpMaxSize
299     Если (result.size() > static_cast<size_t>(a1))
300       Вызывает result.resize(a1)
302     Выходит из ближайшего цикла или switch — break;
303 Операция — ;
```

<a id="sym-764595"></a>

## VtArrayEdit::_ComposeEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 310 · function

```
VtArrayEdit<ELEM> VtArrayEdit::_ComposeEdits(VtArrayEdit const & weaker)
```

AST · строки 310–349

```
312 Вызывает TRACE_FUNCTION()
322 Объявляет — VtArrayEdit result = std::move(*this);
327 Вызывает result._literals.insert( result._literals.begin(), weaker._literals.begin(), weaker._literals.end())
333 Объявляет — const auto numWeakerLiterals = weaker._literals.size();
334 Вызывает result._ops.ModifyEach([&](_Ops::Op op, int64_t &a1, int64_t) { switch (op) { case _Ops::OpWriteLiteral: // a1: literal index -> a2: result index. case _Ops::OpInsertLiteral: a1 += numWeakerLiterals; default: break; }; })
344 Вызывает result._ops._ins.insert(result._ops._ins.begin(), weaker._ops._ins.begin(), weaker._ops._ins.end())
348 Возвращает result
```

<a id="sym-764596"></a>

## VtArrayEdit::_ComposeEdits::__anon88de493c0402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 334 · function

```
VtArrayEdit::_ComposeEdits::__anon88de493c0402(_Ops::Op op, int64_t &a1, int64_t)
```

Лямбда AST · строки 334–342

```
334 Захват лямбды — [&]
335 Выбор ветви — switch (op)
336   Ветка _Ops::OpWriteLiteral
337   Ветка _Ops::OpInsertLiteral
338     Обновляет a1 операцией += с numWeakerLiterals
339   Ветка default
340     Выходит из ближайшего цикла или switch — break;
341 Операция — ;
```

<a id="sym-764597"></a>

## VtArrayEdit::_ComposeEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 353 · function

```
VtArrayEdit<ELEM> VtArrayEdit::_ComposeEdits(VtArrayEdit && weaker)
```

AST · строки 353–394

```
355 Вызывает TRACE_FUNCTION()
365 Объявляет — VtArrayEdit result = std::move(*this);
367 Объявляет — const auto numWeakerLiterals = weaker._literals.size();
370 Вызывает weaker._literals.insert( weaker._literals.end(), std::make_move_iterator(result._literals.begin()), std::make_move_iterator(result._literals.end()))
377 Вызывает result._ops.ModifyEach([&](_Ops::Op op, int64_t &a1, int64_t) { switch (op) { case _Ops::OpWriteLiteral: // a1: literal index -> a2: result index. case _Ops::OpInsertLiteral: a1 += numWeakerLiterals; default: break; }; })
388 Вызывает weaker._ops._ins.insert( weaker._ops._ins.end(), std::make_move_iterator(result._ops._ins.begin()), std::make_move_iterator(result._ops._ins.end()))
393 Возвращает std::move(weaker)
```

<a id="sym-764598"></a>

## VtArrayEdit::_ComposeEdits::__anon88de493c0502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEdit.h, строка 377 · function

```
VtArrayEdit::_ComposeEdits::__anon88de493c0502(_Ops::Op op, int64_t &a1, int64_t)
```

Лямбда AST · строки 377–385

```
377 Захват лямбды — [&]
378 Выбор ветви — switch (op)
379   Ветка _Ops::OpWriteLiteral
380   Ветка _Ops::OpInsertLiteral
381     Обновляет a1 операцией += с numWeakerLiterals
382   Ветка default
383     Выходит из ближайшего цикла или switch — break;
384 Операция — ;
```

<a id="sym-764599"></a>

## Vt_ArrayEditOpsBuilder::AddOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 35 · prototype

```
VT_API void Vt_ArrayEditOpsBuilder::AddOp(Ops::Op op,int64_t a1,int64_t a2)
```

[Одноимённые определения макроса](macros.md#macro-38)

<a id="sym-764600"></a>

## Vt_ArrayEditOpsBuilder::AddOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 38 · prototype

```
VT_API void Vt_ArrayEditOpsBuilder::AddOp(Ops::Op op,int64_t a1)
```

[Одноимённые определения макроса](macros.md#macro-38)

<a id="sym-764601"></a>

## Vt_ArrayEditOpsBuilder::_AddOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 44 · prototype

```
void Vt_ArrayEditOpsBuilder::_AddOp(Ops::Op op)
```

Реализация для этой записи пока не установлена.

<a id="sym-764602"></a>

## Vt_ArrayEditOpsBuilder::_IssueArityError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 46 · prototype

```
void Vt_ArrayEditOpsBuilder::_IssueArityError(Ops::Op op,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-764603"></a>

## Vt_ArrayEditOpsBuilder::_IssueNegativeSizeError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 47 · prototype

```
void Vt_ArrayEditOpsBuilder::_IssueNegativeSizeError(Ops::Op op,int64_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-764604"></a>

## Vt_ArrayEditOpsBuilder::_CheckArity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 49 · prototype

```
bool Vt_ArrayEditOpsBuilder::_CheckArity(Ops::Op op,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-764605"></a>

## VtArrayEditBuilder::VtArrayEditBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 79 · prototype

```
VtArrayEditBuilder::VtArrayEditBuilder()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-764606"></a>

## VtArrayEditBuilder::Write

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 85 · function

```
Self & VtArrayEditBuilder::Write(ElementType const & elem,int64_t index)
```

Границы Ctags · строки 85–88

```
86 Вызывает _opsBuilder.AddOp(Ops::OpWriteLiteral, _FindOrAddLiteral(elem), index)
87 Возвращает *this
```

<a id="sym-764607"></a>

## VtArrayEditBuilder::WriteRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 94 · function

```
Self & VtArrayEditBuilder::WriteRef(int64_t srcIndex,int64_t dstIndex)
```

Границы Ctags · строки 94–97

```
95 Вызывает _opsBuilder.AddOp(Ops::OpWriteRef, srcIndex, dstIndex)
96 Возвращает *this
```

<a id="sym-764608"></a>

## VtArrayEditBuilder::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 104 · function

```
Self & VtArrayEditBuilder::Insert(ElementType const & elem,int64_t index)
```

Границы Ctags · строки 104–107

```
105 Вызывает _opsBuilder.AddOp(Ops::OpInsertLiteral, _FindOrAddLiteral(elem), index)
106 Возвращает *this
```

<a id="sym-764609"></a>

## VtArrayEditBuilder::InsertRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 115 · function

```
Self & VtArrayEditBuilder::InsertRef(int64_t srcIndex,int64_t dstIndex)
```

Границы Ctags · строки 115–118

```
116 Вызывает _opsBuilder.AddOp(Ops::OpInsertRef, srcIndex, dstIndex)
117 Возвращает *this
```

<a id="sym-764610"></a>

## VtArrayEditBuilder::Prepend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 121 · function

```
Self & VtArrayEditBuilder::Prepend(ElementType const & elem)
```

Границы Ctags · строки 121–124

```
122 Вызывает _opsBuilder.AddOp(Ops::OpInsertLiteral, _FindOrAddLiteral(elem), 0)
123 Возвращает *this
```

<a id="sym-764611"></a>

## VtArrayEditBuilder::PrependRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 127 · function

```
Self & VtArrayEditBuilder::PrependRef(int64_t srcIndex)
```

Границы Ctags · строки 127–130

```
128 Вызывает _opsBuilder.AddOp(Ops::OpInsertRef, srcIndex, 0)
129 Возвращает *this
```

<a id="sym-764612"></a>

## VtArrayEditBuilder::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 133 · function

```
Self & VtArrayEditBuilder::Append(ElementType const & elem)
```

Границы Ctags · строки 133–137

```
134 Вызывает _opsBuilder.AddOp( Ops::OpInsertLiteral, _FindOrAddLiteral(elem), EndIndex)
136 Возвращает *this
```

<a id="sym-764613"></a>

## VtArrayEditBuilder::AppendRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 140 · function

```
Self & VtArrayEditBuilder::AppendRef(int64_t srcIndex)
```

Границы Ctags · строки 140–143

```
141 Вызывает _opsBuilder.AddOp(Ops::OpInsertRef, srcIndex, EndIndex)
142 Возвращает *this
```

<a id="sym-764614"></a>

## VtArrayEditBuilder::EraseRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 149 · function

```
Self & VtArrayEditBuilder::EraseRef(int64_t index)
```

Границы Ctags · строки 149–152

```
150 Вызывает _opsBuilder.AddOp(Ops::OpEraseRef, index)
151 Возвращает *this
```

<a id="sym-764615"></a>

## VtArrayEditBuilder::MinSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 156 · function

```
Self & VtArrayEditBuilder::MinSize(int64_t size)
```

Границы Ctags · строки 156–159

```
157 Вызывает _opsBuilder.AddOp(Ops::OpMinSize, size)
158 Возвращает *this
```

<a id="sym-764616"></a>

## VtArrayEditBuilder::MinSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 163 · function

```
Self & VtArrayEditBuilder::MinSize(int64_t size,ElementType const & fill)
```

Границы Ctags · строки 163–166

```
164 Вызывает _opsBuilder.AddOp(Ops::OpMinSizeFill, size, _FindOrAddLiteral(fill))
165 Возвращает *this
```

<a id="sym-764617"></a>

## VtArrayEditBuilder::MaxSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 170 · function

```
Self & VtArrayEditBuilder::MaxSize(int64_t size)
```

Границы Ctags · строки 170–173

```
171 Вызывает _opsBuilder.AddOp(Ops::OpMaxSize, size)
172 Возвращает *this
```

<a id="sym-764618"></a>

## VtArrayEditBuilder::SetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 178 · function

```
Self & VtArrayEditBuilder::SetSize(int64_t size)
```

Границы Ctags · строки 178–181

```
179 Вызывает _opsBuilder.AddOp(Ops::OpSetSize, size)
180 Возвращает *this
```

<a id="sym-764619"></a>

## VtArrayEditBuilder::SetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 187 · function

```
Self & VtArrayEditBuilder::SetSize(int64_t size,ElementType const & fill)
```

Границы Ctags · строки 187–190

```
188 Вызывает _opsBuilder.AddOp(Ops::OpSetSizeFill, size, _FindOrAddLiteral(fill))
189 Возвращает *this
```

<a id="sym-764620"></a>

## VtArrayEditBuilder::FinalizeAndReset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 195 · function

```
VtArrayEdit<ELEM> VtArrayEditBuilder::FinalizeAndReset()
```

AST · строки 195–201

```
196 Объявляет — VtArrayEdit<ELEM> result;
197 Записывает в result._literals значение std::move(_literals)
198 Записывает в result._ops._ins значение std::move(_opsBuilder._ins)
199 Записывает в *this значение {}
200 Возвращает result
```

<a id="sym-764621"></a>

## VtArrayEditBuilder::Optimize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 206 · prototype

```
VtArrayEdit<ELEM> VtArrayEditBuilder::Optimize(VtArrayEdit<ELEM> && in)
```

[Разбор связанной реализации](symbols-0765.md#sym-764625)

Комментарий исходника

```
Given a VtArrayEdit that may have been composed from several, attempt to
produce a smaller, optimized edit that acts identically.  If \p in is
the identity, return it unmodified.
```

<a id="sym-764622"></a>

## VtArrayEditBuilder::GetSerializationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 214 · function

```
void VtArrayEditBuilder::GetSerializationData(VtArrayEdit<ELEM> const & edit,VtArray<ELEM> * valuesOut,std::vector<int64_t> * indexesOut)
```

AST · строки 214–221

```
217 Если (TF_VERIFY(valuesOut) && TF_VERIFY(indexesOut))
218   Записывает в *valuesOut значение edit._literals
219   Записывает в *indexesOut значение edit._ops._ins
```

<a id="sym-764623"></a>

## VtArrayEditBuilder::CreateFromSerializationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 229 · function

```
VtArrayEdit<ELEM> VtArrayEditBuilder::CreateFromSerializationData(VtArray<ELEM> const & values,TfSpan<int64_t> indexes)
```

AST · строки 229–235

```
231 Объявляет — VtArrayEdit<ELEM> result;
232 Записывает в result._literals значение values
233 Записывает в result._ops._ins значение std::vector<int64_t>(indexes.begin(), indexes.end())
234 Возвращает result
```

<a id="sym-764624"></a>

## VtArrayEditBuilder::_FindOrAddLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 238 · function

```
int64_t VtArrayEditBuilder::_FindOrAddLiteral(ElementType const & elem)
```

AST · строки 238–244

```
239 Объявляет — auto iresult = _literalToIndex.emplace(elem, _literals.size());
240 Если (iresult.second)
241   Вызывает _literals.push_back(elem)
243 Возвращает iresult.first->second
```

<a id="sym-764625"></a>

## VtArrayEditBuilder::Optimize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 254 · function

```
VtArrayEdit<ELEM> VtArrayEditBuilder::Optimize(VtArrayEdit<ELEM> && in)
```

AST · строки 254–306

```
256 Если (in.IsIdentity())
257   Возвращает std::move(in)
260 Объявляет — VtArrayEditBuilder builder;
263 Объявляет — const Array literals = std::move(in._literals);
264 Объявляет — const auto numLiterals = literals.size();
265 Объявляет — Ops ops = std::move(in._ops);
267 Вызывает in._literals.clear()
268 Записывает в in._ops значение {}
270 Вызывает ops.ForEach([&](Ops::Op op, int64_t a1, int64_t a2) { switch (op) { case Ops::OpWriteLiteral: // Ignore out-of-range literal indexes. if (a1 >= 0 && static_cast<size_t>(a1) < numLiterals) { builder.Write(literals[a1], a2); } break; case Ops::OpInsertLiteral: // Ignore out-of-range literal indexes. if (a1 >= 0 && static_cast<size_t>(a1) < numLiterals) { builder.Insert(literals[a1], a2); } break; case Ops::OpWriteRef: builder.WriteRef(a1, a2); break; case Ops::OpInsertRef: builder.InsertRef(a1, a2); break; case Ops::OpEraseRef: builder.EraseRef(a1); break; case Ops::OpMinSize: builder.MinSize(a1); break; case Ops::OpSetSize: builder.SetSize(a1); break; case Ops::OpMaxSize: builder.MaxSize(a1); break; case Ops::OpMinSizeFill: // Ignore out-of-range literal indexes. if (a1 >= 0 && static_cast<size_t>(a1) < numLiterals) { builder.MinSize(a1, literals[a2]); } break; case Ops::OpSetSizeFill: // Ignore out-of-range literal indexes. if (a1 >= 0 && static_cast<size_t>(a1) < numLiterals) { builder.SetSize(a1, literals[a2]); } break; }; })
305 Возвращает builder.FinalizeAndReset()
```

<a id="sym-764626"></a>

## VtArrayEditBuilder::Optimize::__anonf72ba0430102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditBuilder.h, строка 270 · function

```
VtArrayEditBuilder::Optimize::__anonf72ba0430102(Ops::Op op, int64_t a1, int64_t a2)
```

Лямбда AST · строки 270–303

```
270 Захват лямбды — [&]
271 Выбор ветви — switch (op)
272   Ветка Ops::OpWriteLiteral
274     Если (a1 >= 0 && static_cast<size_t>(a1) < numLiterals)
275       Вызывает builder.Write(literals[a1], a2)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка Ops::OpInsertLiteral
280     Если (a1 >= 0 && static_cast<size_t>(a1) < numLiterals)
281       Вызывает builder.Insert(literals[a1], a2)
283     Выходит из ближайшего цикла или switch — break;
284   Ветка Ops::OpWriteRef
284     Вызывает builder.WriteRef(a1, a2)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка Ops::OpInsertRef
285     Вызывает builder.InsertRef(a1, a2)
285     Выходит из ближайшего цикла или switch — break;
286   Ветка Ops::OpEraseRef
286     Вызывает builder.EraseRef(a1)
286     Выходит из ближайшего цикла или switch — break;
287   Ветка Ops::OpMinSize
287     Вызывает builder.MinSize(a1)
287     Выходит из ближайшего цикла или switch — break;
288   Ветка Ops::OpSetSize
288     Вызывает builder.SetSize(a1)
288     Выходит из ближайшего цикла или switch — break;
289   Ветка Ops::OpMaxSize
289     Вызывает builder.MaxSize(a1)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка Ops::OpMinSizeFill
292     Если (a1 >= 0 && static_cast<size_t>(a1) < numLiterals)
293       Вызывает builder.MinSize(a1, literals[a2])
295     Выходит из ближайшего цикла или switch — break;
296   Ветка Ops::OpSetSizeFill
298     Если (a1 >= 0 && static_cast<size_t>(a1) < numLiterals)
299       Вызывает builder.SetSize(a1, literals[a2])
301     Выходит из ближайшего цикла или switch — break;
302 Операция — ;
```

<a id="sym-764627"></a>

## Vt_ArrayEditOps::IsValidOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 52 · function

```
bool Vt_ArrayEditOps::IsValidOp(Op op)
```

AST · строки 52–54

```
53 Возвращает op >= static_cast<Op>(0) && op < NumOps
```

<a id="sym-764628"></a>

## Vt_ArrayEditOps::GetArity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 56 · function

```
int Vt_ArrayEditOps::GetArity(Op op)
```

AST · строки 56–63

```
57 Если (op == OpWriteLiteral || op == OpWriteRef || op == OpInsertLiteral || op == OpInsertRef || op == OpMinSizeFill || op == OpSetSizeFill)
60   Возвращает 2
62 Возвращает 1
```

<a id="sym-764629"></a>

## Vt_ArrayEditOps::ForEachValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 76 · function

```
void Vt_ArrayEditOps::ForEachValid(size_t numLiterals,size_t initialSize,Fn && fn) const
```

AST · строки 76–78

```
77 Возвращает _ForEachImpl(numLiterals, initialSize, std::forward<Fn>(fn))
```

<a id="sym-764630"></a>

## Vt_ArrayEditOps::ForEach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 83 · function

```
void Vt_ArrayEditOps::ForEach(Fn && fn) const
```

AST · строки 83–85

```
84 Возвращает _ForEachImpl(-1, -1, std::forward<Fn>(fn))
```

<a id="sym-764631"></a>

## Vt_ArrayEditOps::ModifyEach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 92 · function

```
void Vt_ArrayEditOps::ModifyEach(Fn && fn)
```

AST · строки 92–94

```
93 Возвращает _ModifyImpl(std::forward<Fn>(fn))
```

<a id="sym-764632"></a>

## Vt_ArrayEditOps::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 97 · function

```
bool Vt_ArrayEditOps::IsEmpty() const
```

Возвращает результат _ins.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает _ins.empty()
```

<a id="sym-764633"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 111 · function

```
void TfHashAppend(HashState & h,Vt_ArrayEditOps const & self)
```

Передаёт управление h.Append с аргументами self._ins. Сам вызов записан как отдельная инструкция.

AST · строки 111–113

```
112 Вызывает h.Append(self._ins)
```

<a id="sym-764634"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 116 · function

```
bool operator ==(Vt_ArrayEditOps const & l,Vt_ArrayEditOps const & r)
```

Результат определяет оператор == для левого операнда l._ins и правого операнда r._ins.

AST · строки 116–118

```
117 Возвращает l._ins == r._ins
```

<a id="sym-764635"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 120 · function

```
bool operator !=(Vt_ArrayEditOps const & l,Vt_ArrayEditOps const & r)
```

AST · строки 120–122

```
121 Возвращает !(l == r)
```

<a id="sym-764636"></a>

## Vt_ArrayEditOps::_ToOpAndCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 124 · function

```
OpAndCount Vt_ArrayEditOps::_ToOpAndCount(int64_t i64)
```

AST · строки 124–128

```
125 Объявляет — OpAndCount oc;
126 Вызывает memcpy(&oc, &i64, sizeof(oc))
127 Возвращает oc
```

<a id="sym-764637"></a>

## Vt_ArrayEditOps::_ToInt64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 130 · function

```
int64_t Vt_ArrayEditOps::_ToInt64(OpAndCount oc)
```

AST · строки 130–134

```
131 Объявляет — int64_t i64;
132 Вызывает memcpy(&i64, &oc, sizeof(i64))
133 Возвращает i64
```

<a id="sym-764638"></a>

## Vt_ArrayEditOps::_IssueInvalidInsError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 139 · prototype

```
VT_API void Vt_ArrayEditOps::_IssueInvalidInsError(OpAndCount oc,size_t offset,size_t required,size_t actual) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764639"></a>

## Vt_ArrayEditOps::_IssueInvalidOpError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 143 · prototype

```
VT_API void Vt_ArrayEditOps::_IssueInvalidOpError(OpAndCount oc,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764640"></a>

## Vt_ArrayEditOps::_LiteralOutOfBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 145 · prototype

```
VT_API void Vt_ArrayEditOps::_LiteralOutOfBounds(int64_t idx,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-764641"></a>

## Vt_ArrayEditOps::_ReferenceOutOfBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 146 · prototype

```
VT_API void Vt_ArrayEditOps::_ReferenceOutOfBounds(int64_t idx,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-764642"></a>

## Vt_ArrayEditOps::_InsertOutOfBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 147 · prototype

```
VT_API void Vt_ArrayEditOps::_InsertOutOfBounds(int64_t idx,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-764643"></a>

## Vt_ArrayEditOps::_NegativeSizeArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 148 · prototype

```
VT_API void Vt_ArrayEditOps::_NegativeSizeArg(Op op,int64_t idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-764644"></a>

## Vt_ArrayEditOps::_CheckLiteralIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 150 · function

```
bool Vt_ArrayEditOps::_CheckLiteralIndex(int64_t idx,size_t size)
```

AST · строки 150–157

```
151 Если (size == _DisableBoundsCheck || (idx >= 0 && static_cast<size_t>(idx) < size))
153   Возвращает true
155 Вызывает _LiteralOutOfBounds(idx, size)
156 Возвращает false
```

<a id="sym-764645"></a>

## Vt_ArrayEditOps::_NormalizeAndCheckRefIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 159 · function

```
bool Vt_ArrayEditOps::_NormalizeAndCheckRefIndex(int64_t & idx,size_t size)
```

AST · строки 159–171

```
160 Если (size == _DisableBoundsCheck)
161   Возвращает true
163 Если (idx < 0)
164   Обновляет idx операцией += с size
166 Если (idx >= 0 && static_cast<size_t>(idx) < size)
167   Возвращает true
169 Вызывает _ReferenceOutOfBounds(idx, size)
170 Возвращает false
```

<a id="sym-764646"></a>

## Vt_ArrayEditOps::_NormalizeAndCheckInsertIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 173 · function

```
bool Vt_ArrayEditOps::_NormalizeAndCheckInsertIndex(int64_t & idx,size_t size)
```

AST · строки 173–188

```
174 Если (size == _DisableBoundsCheck)
175   Возвращает true
177 Если (idx == EndIndex)
178   Записывает в idx значение size
180 Если (idx < 0)
181   Обновляет idx операцией += с size
183 Если (idx >= 0 && static_cast<size_t>(idx) <= size)
184   Возвращает true
186 Вызывает _InsertOutOfBounds(idx, size)
187 Возвращает false
```

<a id="sym-764647"></a>

## Vt_ArrayEditOps::_CheckSizeArg

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 190 · function

```
bool Vt_ArrayEditOps::_CheckSizeArg(Op op,int64_t arg)
```

AST · строки 190–196

```
191 Если (arg < 0)
192   Вызывает _NegativeSizeArg(op, arg)
193   Возвращает false
195 Возвращает true
```

<a id="sym-764648"></a>

## Vt_ArrayEditOps::_UpdateWorkingSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 198 · function

```
void Vt_ArrayEditOps::_UpdateWorkingSize(size_t & workingSize,size_t newSize)
```

AST · строки 198–203

```
199 Если (workingSize == _DisableBoundsCheck)
200   Завершает вызов без значения
202 Записывает в workingSize значение newSize
```

<a id="sym-764649"></a>

## Vt_ArrayEditOps::_ForEachImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 206 · function

```
void Vt_ArrayEditOps::_ForEachImpl(size_t numLiterals,size_t initialSize,Fn && fn) const
```

AST · строки 206–312

```
209 Объявляет — const auto begin = std::begin(_ins);
210 Объявляет — auto iter = std::begin(_ins);
211 Объявляет — const auto end = std::end(_ins);
213 Цикл с условием — while (iter != end)
214   Объявляет — OpAndCount oc = _ToOpAndCount(*iter);
216   Если (!IsValidOp(oc.op))
217     Вызывает _IssueInvalidOpError(oc, std::distance(begin, iter))
218     Завершает вызов без значения
221   Объявляет — const int arity = GetArity(oc.op);
224   Если (std::distance(++iter, end) < oc.count * arity)
225     Вызывает _IssueInvalidInsError( oc, std::distance(begin, iter), oc.count * arity, std::distance(iter, end))
231   Цикл — for (; oc.count--; iter += arity)
232     Объявляет — int64_t a1 = iter[0];
233     Объявляет — int64_t a2 = arity > 1 ? iter[1] : -1;
236     Выбор ветви — switch (oc.op)
237       Ветка default
238         Вызывает _IssueInvalidOpError(oc, std::distance(begin, iter))
239         Завершает вызов без значения
240       Ветка OpWriteLiteral
241         Если (!_CheckLiteralIndex(a1, numLiterals) || !_NormalizeAndCheckRefIndex(a2, initialSize))
243           Переходит к следующей итерации — continue;
245         Выходит из ближайшего цикла или switch — break;
246       Ветка OpWriteRef
247         Если (!_NormalizeAndCheckRefIndex(a1, initialSize) || !_NormalizeAndCheckRefIndex(a2, initialSize))
249           Переходит к следующей итерации — continue;
251         Выходит из ближайшего цикла или switch — break;
252       Ветка OpInsertLiteral
253         Если (!_CheckLiteralIndex(a1, numLiterals) || !_NormalizeAndCheckInsertIndex(a2, initialSize))
255           Переходит к следующей итерации — continue;
257         Вызывает _UpdateWorkingSize(initialSize, initialSize + 1)
258         Выходит из ближайшего цикла или switch — break;
259       Ветка OpInsertRef
260         Если (!_NormalizeAndCheckRefIndex(a1, initialSize) || !_NormalizeAndCheckInsertIndex(a2, initialSize))
262           Переходит к следующей итерации — continue;
264         Вызывает _UpdateWorkingSize(initialSize, initialSize + 1)
265         Выходит из ближайшего цикла или switch — break;
266       Ветка OpEraseRef
267         Если (!_NormalizeAndCheckRefIndex(a1, initialSize))
268           Переходит к следующей итерации — continue;
270         Вызывает _UpdateWorkingSize(initialSize, initialSize - 1)
271         Выходит из ближайшего цикла или switch — break;
273       Ветка OpMinSizeFill
274         Если (!_CheckLiteralIndex(a2, numLiterals))
275           Переходит к следующей итерации — continue;
277       Ветка OpMinSize
278         Если (!_CheckSizeArg(oc.op, a1))
279           Переходит к следующей итерации — continue;
281         Вызывает _UpdateWorkingSize( initialSize, std::max(initialSize, static_cast<size_t>(a1)))
284         Выходит из ближайшего цикла или switch — break;
286       Ветка OpSetSizeFill
287         Если (!_CheckLiteralIndex(a2, numLiterals))
288           Переходит к следующей итерации — continue;
290       Ветка OpSetSize
291         Если (!_CheckSizeArg(oc.op, a1))
292           Переходит к следующей итерации — continue;
294         Вызывает _UpdateWorkingSize(initialSize, a1)
295         Выходит из ближайшего цикла или switch — break;
297       Ветка OpMaxSize
298         Если (!_CheckSizeArg(oc.op, a1))
299           Переходит к следующей итерации — continue;
301         Вызывает _UpdateWorkingSize( initialSize, std::min(initialSize, static_cast<size_t>(a1)))
304         Выходит из ближайшего цикла или switch — break;
306     Операция — ;
309     Вызывает std::forward<Fn>(fn)(oc.op, a1, a2)
```

<a id="sym-764650"></a>

## Vt_ArrayEditOps::_ModifyImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayEditOps.h, строка 315 · function

```
void Vt_ArrayEditOps::_ModifyImpl(Fn && fn)
```

AST · строки 315–349

```
318 Объявляет — const auto begin = std::begin(_ins);
319 Объявляет — auto iter = std::begin(_ins);
320 Объявляет — const auto end = std::end(_ins);
322 Цикл с условием — while (iter != end)
323   Объявляет — OpAndCount oc = _ToOpAndCount(*iter);
325   Если (!IsValidOp(oc.op))
326     Вызывает _IssueInvalidOpError(oc, std::distance(begin, iter))
327     Завершает вызов без значения
330   Объявляет — const int arity = GetArity(oc.op);
333   Если (std::distance(++iter, end) < oc.count * arity)
334     Вызывает _IssueInvalidInsError( oc, std::distance(begin, iter), oc.count * arity, std::distance(iter, end))
340   Цикл — for (; oc.count--; iter += arity)
341     Объявляет — int64_t invalid = -1;
342     Объявляет — int64_t &a1 = iter[0];
343     Объявляет — int64_t &a2 = arity > 1 ? iter[1] : invalid;
346     Вызывает std::forward<Fn>(fn)(oc.op, a1, a2)
```

<a id="sym-764651"></a>

## VtArrayFromPyBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/arrayPyBuffer.h, строка 27 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE std::optional<VtArray<T>> VtArrayFromPyBuffer(TfPyObjWrapper const & obj,std::string * err=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-764652"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/debugCodes.h, строка 13 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(VT_ARRAY_EDIT_BOUNDS)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-764653"></a>

## VT_VALUE_TYPE_CAN_COMPOSE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 33 · prototype

```
VT_VALUE_TYPE_CAN_COMPOSE(VtDictionary)
```

[Одноимённые определения макроса](macros.md#macro-2028)

<a id="sym-764654"></a>

## VT_VALUE_TYPE_CAN_TRANSFORM

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 34 · prototype

```
VT_VALUE_TYPE_CAN_TRANSFORM(VtDictionary)
```

[Одноимённые определения макроса](macros.md#macro-2029)

<a id="sym-764655"></a>

## VtDictionary::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 78 · prototype

```
VtDictionary::Iterator::Iterator()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-764656"></a>

## VtDictionary::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 82 · function

```
VtDictionary::Iterator::Iterator(Iterator<OtherUnderlyingMapPtr,OtherUnderlyingIterator> const & other)
```

AST · строки 82–85

```
84 Инициализирует — : _underlyingIterator(other._underlyingIterator), _underlyingMap(other._underlyingMap)
85 Пустое тело функции.
```

<a id="sym-764657"></a>

## VtDictionary::Iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 87 · function

```
reference VtDictionary::Iterator::operator *() const
```

AST · строки 87–87

```
87 Возвращает *_underlyingIterator
```

<a id="sym-764658"></a>

## VtDictionary::Iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 88 · function

```
pointer VtDictionary::Iterator::operator ->() const
```

AST с фрагментами · строки 88–88

```
88 Возвращает _underlyingIterator.operator->()
```

<a id="sym-764659"></a>

## VtDictionary::Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 90 · function

```
Iterator & VtDictionary::Iterator::operator ++()
```

Границы Ctags · строки 90–93

```
91 Вызывает increment()
92 Возвращает *this
```

<a id="sym-764660"></a>

## VtDictionary::Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 95 · function

```
Iterator VtDictionary::Iterator::operator ++(int)
```

AST · строки 95–99

```
96 Объявляет — Iterator result = *this;
97 Вызывает increment()
98 Возвращает result
```

<a id="sym-764661"></a>

## VtDictionary::Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 101 · function

```
Iterator & VtDictionary::Iterator::operator --()
```

Границы Ctags · строки 101–104

```
102 Операция — --_underlyingIterator
103 Возвращает *this
```

<a id="sym-764662"></a>

## VtDictionary::Iterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 106 · function

```
Iterator VtDictionary::Iterator::operator --(int)
```

AST · строки 106–110

```
107 Объявляет — Iterator result = *this;
108 Операция — --_underlyingIterator
109 Возвращает result
```

<a id="sym-764663"></a>

## VtDictionary::Iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 113 · function

```
bool VtDictionary::Iterator::operator ==(const Iterator<OtherUnderlyingMapPtr,OtherUnderlyingIterator> & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает equal(other)
```

<a id="sym-764664"></a>

## VtDictionary::Iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 119 · function

```
bool VtDictionary::Iterator::operator !=(const Iterator<OtherUnderlyingMapPtr,OtherUnderlyingIterator> & other) const
```

AST · строки 119–122

```
121 Возвращает !equal(other)
```

<a id="sym-764665"></a>

## VtDictionary::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 128 · function

```
VtDictionary::Iterator::Iterator(UnderlyingMapPtr m,UnderlyingIterator i)
```

AST · строки 128–133

```
129 Инициализирует — : _underlyingIterator(i), _underlyingMap(m)
131 Если (m && i == m->end())
132   Записывает в _underlyingMap значение nullptr
```

<a id="sym-764666"></a>

## VtDictionary::Iterator::GetUnderlyingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 137 · function

```
UnderlyingIterator VtDictionary::Iterator::GetUnderlyingIterator(UnderlyingMapPtr map) const
```

AST · строки 137–141

```
139 Вызывает TF_AXIOM(!_underlyingMap || _underlyingMap == map)
140 Возвращает (!_underlyingMap) ? map->end() : _underlyingIterator
```

<a id="sym-764667"></a>

## VtDictionary::Iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 149 · function

```
void VtDictionary::Iterator::increment()
```

AST · строки 149–158

```
150 Если (!_underlyingMap)
151   Вызывает TF_FATAL_ERROR("Attempted invalid increment operation on a " "VtDictionary iterator")
153   Завершает вызов без значения
155 Если (++_underlyingIterator == _underlyingMap->end())
156   Записывает в _underlyingMap значение nullptr
```

<a id="sym-764668"></a>

## VtDictionary::Iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 168 · function

```
bool VtDictionary::Iterator::equal(Iterator<OtherUnderlyingMapPtr,OtherUnderlyingIterator> const & other) const
```

AST · строки 168–175

```
170 Если (_underlyingMap == other._underlyingMap)
171   Если (!_underlyingMap || (_underlyingIterator == other._underlyingIterator))
173     Возвращает true
174 Возвращает false
```

<a id="sym-764669"></a>

## VtDictionary::VtDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 193 · function

```
VtDictionary::VtDictionary()
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-764670"></a>

## VtDictionary::VtDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 196 · function

```
VtDictionary::VtDictionary(int size)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-764671"></a>

## VtDictionary::VtDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 200 · function

```
VtDictionary::VtDictionary(_InputIterator f,_InputIterator l)
```

AST · строки 200–203

```
201 Объявляет — TfAutoMallocTag2 tag("Vt", "VtDictionary::VtDictionary (range)");
202 Вызывает insert(f, l)
```

<a id="sym-764672"></a>

## VtDictionary::VtDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 207 · prototype

```
VT_API VtDictionary::VtDictionary(VtDictionary const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764673"></a>

## VtDictionary::VtDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 211 · prototype

```
VT_API VtDictionary::VtDictionary(VtDictionary && other)
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-764674"></a>

## VtDictionary::VtDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 215 · prototype

```
VT_API VtDictionary::VtDictionary(std::initializer_list<value_type> init)
```

Реализация для этой записи пока не установлена.

<a id="sym-764675"></a>

## VtDictionary::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 219 · prototype

```
VT_API VtDictionary & VtDictionary::operator =(VtDictionary const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764676"></a>

## VtDictionary::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 223 · prototype

```
VT_API VtDictionary & VtDictionary::operator =(VtDictionary && other)
```

Явное объявление · строки 223–223

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-764677"></a>

## VtDictionary::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 228 · prototype

```
VT_API VtValue & VtDictionary::operator [](const std::string & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-764678"></a>

## VtDictionary::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 232 · prototype

```
VT_API size_type VtDictionary::count(const std::string & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764679"></a>

## VtDictionary::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 236 · prototype

```
VT_API size_type VtDictionary::count(const char * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764680"></a>

## VtDictionary::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 240 · prototype

```
VT_API size_type VtDictionary::erase(const std::string & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-764681"></a>

## VtDictionary::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 244 · prototype

```
VT_API iterator VtDictionary::erase(iterator it)
```

Реализация для этой записи пока не установлена.

<a id="sym-764682"></a>

## VtDictionary::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 248 · prototype

```
VT_API iterator VtDictionary::erase(iterator f,iterator l)
```

Реализация для этой записи пока не установлена.

<a id="sym-764683"></a>

## VtDictionary::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 252 · prototype

```
VT_API void VtDictionary::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-764684"></a>

## VtDictionary::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 256 · prototype

```
VT_API iterator VtDictionary::find(const std::string & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-764685"></a>

## VtDictionary::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 260 · prototype

```
VT_API iterator VtDictionary::find(const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-764686"></a>

## VtDictionary::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 264 · prototype

```
VT_API const_iterator VtDictionary::find(const std::string & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764687"></a>

## VtDictionary::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 268 · prototype

```
VT_API const_iterator VtDictionary::find(const char * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764688"></a>

## VtDictionary::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 272 · prototype

```
VT_API iterator VtDictionary::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-764689"></a>

## VtDictionary::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 276 · prototype

```
VT_API const_iterator VtDictionary::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764690"></a>

## VtDictionary::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 280 · prototype

```
VT_API iterator VtDictionary::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-764691"></a>

## VtDictionary::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 284 · prototype

```
VT_API const_iterator VtDictionary::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764692"></a>

## VtDictionary::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 288 · prototype

```
VT_API size_type VtDictionary::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764693"></a>

## VtDictionary::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 292 · prototype

```
VT_API bool VtDictionary::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764694"></a>

## VtDictionary::swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 296 · prototype

```
VT_API void VtDictionary::swap(VtDictionary & dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-764695"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 299 · function

```
void swap(VtDictionary & lhs,VtDictionary & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 299–301

```
300 Вызывает lhs.swap(rhs)
```

<a id="sym-764696"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 303 · function

```
size_t hash_value(VtDictionary const & dict)
```

AST · строки 303–309

```
305 Если (dict.empty())
306   Возвращает 0
308 Возвращает TfHash()(*dict._dictMap)
```

<a id="sym-764697"></a>

## VtDictionary::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 313 · function

```
void VtDictionary::insert(_InputIterator f,_InputIterator l)
```

AST · строки 313–319

```
314 Объявляет — TfAutoMallocTag2 tag("Vt", "VtDictionary::insert (range)");
315 Если (f != l)
316   Вызывает _CreateDictIfNeeded()
317   Вызывает _dictMap->insert(f, l)
```

<a id="sym-764698"></a>

## VtDictionary::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 323 · prototype

```
VT_API std::pair<iterator,bool> VtDictionary::insert(const value_type & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-764699"></a>

## VtDictionary::GetValueAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 332 · prototype

```
VT_API VtValue const * VtDictionary::GetValueAtPath(std::string const & keyPath,char const * delimiters=":") const
```

Реализация для этой записи пока не установлена.

<a id="sym-764700"></a>

## VtDictionary::GetValueAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 340 · prototype

```
VT_API VtValue const * VtDictionary::GetValueAtPath(std::vector<std::string> const & keyPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764701"></a>

## VtDictionary::SetValueAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 349 · prototype

```
VT_API void VtDictionary::SetValueAtPath(std::string const & keyPath,VtValue const & value,char const * delimiters=":")
```

Реализация для этой записи пока не установлена.

<a id="sym-764702"></a>

## VtDictionary::SetValueAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 357 · prototype

```
VT_API void VtDictionary::SetValueAtPath(std::vector<std::string> const & keyPath,VtValue const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764703"></a>

## VtDictionary::EraseValueAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 366 · prototype

```
VT_API void VtDictionary::EraseValueAtPath(std::string const & keyPath,char const * delimiters=":")
```

Реализация для этой записи пока не установлена.

<a id="sym-764704"></a>

## VtDictionary::EraseValueAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 373 · prototype

```
VT_API void VtDictionary::EraseValueAtPath(std::vector<std::string> const & keyPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-764705"></a>

## VtDictionary::_SetValueAtPathImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 377 · prototype

```
void VtDictionary::_SetValueAtPathImpl(std::vector<std::string>::const_iterator curKeyElem,std::vector<std::string>::const_iterator keyElemEnd,VtValue const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-764706"></a>

## VtDictionary::_EraseValueAtPathImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 381 · prototype

```
void VtDictionary::_EraseValueAtPathImpl(std::vector<std::string>::const_iterator curKeyElem,std::vector<std::string>::const_iterator keyElemEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-764707"></a>

## VtDictionary::_CreateDictIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 385 · prototype

```
void VtDictionary::_CreateDictIfNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-764708"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 390 · prototype

```
VT_API bool operator ==(VtDictionary const &,VtDictionary const &)
```

Комментарий исходника

```
Equality comparison.
```

<a id="sym-764709"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 391 · prototype

```
VT_API bool operator !=(VtDictionary const &,VtDictionary const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764710"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 395 · prototype

```
VT_API std::ostream & operator <<(std::ostream &,VtDictionary const &)
```

Комментарий исходника

```
Write the contents of a VtDictionary to a stream, formatted like "{ 'key1':
value1, 'key2': value2 }".
```

<a id="sym-764711"></a>

## VtGetEmptyDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 400 · prototype

```
VT_API VtDictionary const & VtGetEmptyDictionary()
```

Комментарий исходника

```

Return a const reference to an empty VtDictionary.
```

<a id="sym-764712"></a>

## VtDictionaryIsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 408 · function

```
bool VtDictionaryIsHolding(const VtDictionary & dictionary,const std::string & key)
```

AST · строки 408–417

```
411 Объявляет — VtDictionary::const_iterator i = dictionary.find(key);
412 Если ( i == dictionary.end() )
413   Возвращает false
416 Возвращает i->second.IsHolding<T>()
```

<a id="sym-764713"></a>

## VtDictionaryIsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 422 · function

```
bool VtDictionaryIsHolding(const VtDictionary & dictionary,const char * key)
```

AST · строки 422–431

```
425 Объявляет — VtDictionary::const_iterator i = dictionary.find(key);
426 Если ( i == dictionary.end() )
427   Возвращает false
430 Возвращает i->second.IsHolding<T>()
```

<a id="sym-764714"></a>

## VtDictionaryGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 446 · function

```
const T & VtDictionaryGet(const VtDictionary & dictionary,const std::string & key)
```

AST · строки 446–456

```
449 Объявляет — VtDictionary::const_iterator i = dictionary.find(key);
450 Если (ARCH_UNLIKELY(i == dictionary.end()))
451   Вызывает TF_FATAL_ERROR("Attempted to get value for key '" + key + "', which is not in the dictionary.")
455 Возвращает i->second.Get<T>()
```

<a id="sym-764715"></a>

## VtDictionaryGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 461 · function

```
const T & VtDictionaryGet(const VtDictionary & dictionary,const char * key)
```

AST · строки 461–471

```
464 Объявляет — VtDictionary::const_iterator i = dictionary.find(key);
465 Если (ARCH_UNLIKELY(i == dictionary.end()))
466   Вызывает TF_FATAL_ERROR("Attempted to get value for key '%s', " "which is not in the dictionary.", key)
470 Возвращает i->second.Get<T>()
```

<a id="sym-764716"></a>

## Vt_DefaultHolder::Vt_DefaultHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 478 · function

```
Vt_DefaultHolder::Vt_DefaultHolder(T const & t)
```

AST · строки 478–478

```
478 Инициализирует — : val(t)
478 Пустое тело функции.
```

<a id="sym-764717"></a>

## Vt_DefaultGenerator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 487 · function

```
Vt_DefaultHolder<T> Vt_DefaultGenerator::operator =(T const & t)
```

AST · строки 487–489

```
488 Возвращает Vt_DefaultHolder<T>(t)
```

<a id="sym-764718"></a>

## VtDictionaryGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 509 · function

```
T VtDictionaryGet(const VtDictionary & dictionary,const std::string & key,Vt_DefaultHolder<U> const & def)
```

AST · строки 509–517

```
513 Объявляет — VtDictionary::const_iterator i = dictionary.find(key);
514 Если (i == dictionary.end() || !i->second.IsHolding<T>())
515   Возвращает def.val
516 Возвращает i->second.UncheckedGet<T>()
```

<a id="sym-764719"></a>

## VtDictionaryGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 521 · function

```
T VtDictionaryGet(const VtDictionary & dictionary,const char * key,Vt_DefaultHolder<U> const & def)
```

AST · строки 521–529

```
525 Объявляет — VtDictionary::const_iterator i = dictionary.find(key);
526 Если (i == dictionary.end() || !i->second.IsHolding<T>())
527   Возвращает def.val
528 Возвращает i->second.UncheckedGet<T>()
```

<a id="sym-764720"></a>

## VtDictionaryOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 545 · prototype

```
VT_API VtDictionary VtDictionaryOver(const VtDictionary & strong,const VtDictionary & weak,bool coerceToWeakerOpinionType=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-764721"></a>

## VtDictionaryOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 560 · prototype

```
VT_API void VtDictionaryOver(VtDictionary * strong,const VtDictionary & weak,bool coerceToWeakerOpinionType=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-764722"></a>

## VtDictionaryOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 575 · prototype

```
VT_API void VtDictionaryOver(const VtDictionary & strong,VtDictionary * weak,bool coerceToWeakerOpinionType=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-764723"></a>

## VtDictionaryOverRecursive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 593 · prototype

```
VT_API VtDictionary VtDictionaryOverRecursive(const VtDictionary & strong,const VtDictionary & weak)
```

Реализация для этой записи пока не установлена.

<a id="sym-764724"></a>

## VtDictionaryOverRecursive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 609 · prototype

```
VT_API void VtDictionaryOverRecursive(VtDictionary * strong,const VtDictionary & weak)
```

Реализация для этой записи пока не установлена.

<a id="sym-764725"></a>

## VtDictionaryOverRecursive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 628 · prototype

```
VT_API void VtDictionaryOverRecursive(const VtDictionary & strong,VtDictionary * weak)
```

Реализация для этой записи пока не установлена.

<a id="sym-764726"></a>

## VtDictionaryHash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/dictionary.h, строка 631 · function

```
size_t VtDictionaryHash::operator ()(VtDictionary const & dict) const
```

Возвращает результат hash_value с аргументами dict. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–633

```
632 Возвращает hash_value(dict)
```

<a id="sym-764727"></a>

## Vt_HashDetail::_IssueUnimplementedHashError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/hash.h, строка 21 · prototype

```
VT_API void Vt_HashDetail::_IssueUnimplementedHashError(std::type_info const & t)
```

Комментарий исходника

```
Issue a coding error when we attempt to hash a t.
```

<a id="sym-764728"></a>

## Vt_HashDetail::_IsHashable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/hash.h, строка 25 · function

```
bool Vt_HashDetail::_IsHashable(long)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-764729"></a>

## Vt_HashDetail::_IsHashable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/hash.h, строка 27 · function

```
bool Vt_HashDetail::_IsHashable(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-764730"></a>

## Vt_HashDetail::_HashValueImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/hash.h, строка 34 · function

```
size_t Vt_HashDetail::_HashValueImpl(T const & val,long)
```

AST · строки 34–37

```
36 Возвращает TfHash()(val)
```

<a id="sym-764731"></a>

## Vt_HashDetail::_HashValueImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/hash.h, строка 41 · function

```
size_t Vt_HashDetail::_HashValueImpl(T const & val,...)
```

AST · строки 41–45

```
43 Вызывает Vt_HashDetail::_IssueUnimplementedHashError(typeid(T))
44 Возвращает 0
```

<a id="sym-764732"></a>

## VtIsHashable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/hash.h, строка 54 · function

```
bool VtIsHashable()
```

AST · строки 54–56

```
55 Возвращает Vt_HashDetail::_IsHashable<T>(0)
```

<a id="sym-764733"></a>

## VtHashValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/hash.h, строка 61 · function

```
size_t VtHashValue(T const & val)
```

Возвращает результат Vt_HashDetail::_HashValueImpl с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Vt_HashDetail::_HashValueImpl(val, 0)
```

<a id="sym-764734"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__add__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 19 · function

```
T __anond81f01ff0111::_ArrayPyOpHelp::__add__(T l,T r)
```

AST · строки 19–19

```
19 Возвращает l + r
```

<a id="sym-764735"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__sub__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 20 · function

```
T __anond81f01ff0111::_ArrayPyOpHelp::__sub__(T l,T r)
```

AST · строки 20–20

```
20 Возвращает l - r
```

<a id="sym-764736"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__mul__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 21 · function

```
T __anond81f01ff0111::_ArrayPyOpHelp::__mul__(T l,T r)
```

AST · строки 21–21

```
21 Возвращает l * r
```

<a id="sym-764737"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__div__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 22 · function

```
T __anond81f01ff0111::_ArrayPyOpHelp::__div__(T l,T r)
```

AST · строки 22–22

```
22 Возвращает l / r
```

<a id="sym-764738"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__mod__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 23 · function

```
T __anond81f01ff0111::_ArrayPyOpHelp::__mod__(T l,T r)
```

AST · строки 23–23

```
23 Возвращает l % r
```

<a id="sym-764739"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__add__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 30 · function

```
bool __anond81f01ff0111::_ArrayPyOpHelp::__add__(bool l,bool r)
```

AST · строки 30–30

```
30 Возвращает l | r
```

<a id="sym-764740"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__sub__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 31 · function

```
bool __anond81f01ff0111::_ArrayPyOpHelp::__sub__(bool l,bool r)
```

AST · строки 31–31

```
31 Возвращает l ^ r
```

<a id="sym-764741"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__mul__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 32 · function

```
bool __anond81f01ff0111::_ArrayPyOpHelp::__mul__(bool l,bool r)
```

AST · строки 32–32

```
32 Возвращает l & r
```

<a id="sym-764742"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__div__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 33 · function

```
bool __anond81f01ff0111::_ArrayPyOpHelp::__div__(bool l,bool r)
```

AST · строки 33–33

```
33 Возвращает l
```

<a id="sym-764743"></a>

## __anond81f01ff0111::_ArrayPyOpHelp::__mod__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/pyOperators.h, строка 34 · function

```
bool __anond81f01ff0111::_ArrayPyOpHelp::__mod__(bool l,bool r)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-764744"></a>

## Vt_StreamOutGeneric

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE VT_API std::ostream & Vt_StreamOutGeneric(std::type_info const & type,void const * addr,std::ostream & stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-764745"></a>

## Vt_StreamOutImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 32 · function

```
decltype(stream<<obj) Vt_StreamOutImpl(T const & obj,std::ostream & stream,int)
```

AST · строки 32–36

```
35 Возвращает stream << obj
```

<a id="sym-764746"></a>

## Vt_StreamOutImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 41 · function

```
std::ostream & Vt_StreamOutImpl(T const & obj,std::ostream & stream,long)
```

AST · строки 41–45

```
43 Возвращает Vt_StreamOutGeneric( typeid(T), static_cast<void const *>(&obj), stream)
```

<a id="sym-764747"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 52 · function

```
std::enable_if<!std::is_enum<T>::value,std::ostream &>::type VtStreamOut(T const & obj,std::ostream & stream)
```

Возвращает результат Vt_StreamOutImpl с аргументами obj, stream, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–57

```
56 Возвращает Vt_StreamOutImpl(obj, stream, 0)
```

<a id="sym-764748"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 60 · function

```
std::enable_if<std::is_enum<EnumT>::value,std::ostream &>::type VtStreamOut(EnumT const & e,std::ostream & stream)
```

AST · строки 60–63

```
62 Возвращает VtStreamOut(TfEnum::GetName(e), stream)
```

<a id="sym-764749"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 64 · prototype

```
VT_API std::ostream & VtStreamOut(bool const &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764750"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 65 · prototype

```
VT_API std::ostream & VtStreamOut(char const &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764751"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 66 · prototype

```
VT_API std::ostream & VtStreamOut(unsigned char const &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764752"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 67 · prototype

```
VT_API std::ostream & VtStreamOut(signed char const &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764753"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 68 · prototype

```
VT_API std::ostream & VtStreamOut(float const &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764754"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 69 · prototype

```
VT_API std::ostream & VtStreamOut(double const &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764755"></a>

## VtStreamOutArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 73 · prototype

```
VT_API void VtStreamOutArray(std::ostream &,const Vt_ShapeData *,TfFunctionRef<void (std::ostream &)>)
```

Реализация для этой записи пока не установлена.

<a id="sym-764756"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/streamOut.h, строка 77 · prototype

```
VT_API std::ostream & VtStreamOut(class TfPyObjWrapper const &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764757"></a>

## VtGetProxiedObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/traits.h, строка 105 · function

```
T const & VtGetProxiedObject(T const & nonProxy)
```

AST · строки 105–107

```
106 Возвращает nonProxy
```

<a id="sym-764758"></a>

## VT_TYPE_IS_CHEAP_TO_COPY

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 31 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE VT_TYPE_IS_CHEAP_TO_COPY(TfToken)
```

[Одноимённые определения макроса](macros.md#macro-2026)

Комментарий исходника

```
Help ensure TfToken is stored in local storage in VtValue by indicating it is
cheap to copy (just refcount operations).
```

<a id="sym-764759"></a>

## Vt_KnownValueTypeDetail::GetIndexImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 227 · function

```
int Vt_KnownValueTypeDetail::GetIndexImpl(TfMetaList<>)
```

AST · строки 227–229

```
228 Возвращает -1
```

<a id="sym-764760"></a>

## Vt_KnownValueTypeDetail::GetIndexImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 233 · function

```
int Vt_KnownValueTypeDetail::GetIndexImpl(Typelist)
```

AST · строки 233–245

```
234 Если (std::is_same_v<T, TfMetaApply<TfMetaHead, Typelist>>)
235   Возвращает 0
237 Иначе
237   Если (const int indexOfTail = GetIndexImpl<T>(TfMetaApply<TfMetaTail, Typelist>{}); indexOfTail >= 0)
240     Возвращает 1 + indexOfTail
242   Иначе
243     Возвращает -1
```

<a id="sym-764761"></a>

## Vt_KnownValueTypeDetail::GetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 249 · function

```
int Vt_KnownValueTypeDetail::GetIndex()
```

AST · строки 249–251

```
250 Возвращает GetIndexImpl<T>(Vt_ValueTypeList{})
```

<a id="sym-764762"></a>

## VtGetNumKnownValueTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 257 · function

```
int VtGetNumKnownValueTypes()
```

AST · строки 257–259

```
258 Возвращает TfMetaApply<TfMetaLength, Vt_ValueTypeList>::value
```

<a id="sym-764763"></a>

## VtGetKnownValueTypeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 276 · function

```
int VtGetKnownValueTypeIndex()
```

AST · строки 276–281

```
278 Объявляет — constexpr int index = Vt_KnownValueTypeDetail::GetIndex<T>();
279 Операция — static_assert(index != -1, "T is not one of the known VT_VALUE_TYPES.");
280 Возвращает index
```

<a id="sym-764764"></a>

## VtIsKnownValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 286 · function

```
bool VtIsKnownValueType()
```

AST · строки 286–289

```
288 Возвращает Vt_KnownValueTypeDetail::GetIndex<T>() != -1
```

<a id="sym-764765"></a>

## VT_FOR_EACH_VALUE_TYPE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 310 · prototype

```
VT_FOR_EACH_VALUE_TYPE(VT_SPECIALIZE_IS_VALUE_PROXY)
```

[Одноимённые определения макроса](macros.md#macro-2025)

<a id="sym-764766"></a>

## Vt_ShapeData::GetRank

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 323 · function

```
unsigned int Vt_ShapeData::GetRank() const
```

AST · строки 323–328

```
324 Возвращает otherDims[0] == 0 ? 1 : otherDims[1] == 0 ? 2 : otherDims[2] == 0 ? 3 : 4
```

<a id="sym-764767"></a>

## Vt_ShapeData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 329 · function

```
bool Vt_ShapeData::operator ==(Vt_ShapeData const & other) const
```

AST · строки 329–337

```
330 Если (totalSize != other.totalSize)
331   Возвращает false
332 Объявляет — unsigned int thisRank = GetRank(), otherRank = other.GetRank();
333 Если (thisRank != otherRank)
334   Возвращает false
335 Возвращает std::equal(otherDims, otherDims + GetRank() - 1, other.otherDims)
```

<a id="sym-764768"></a>

## Vt_ShapeData::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 338 · function

```
bool Vt_ShapeData::operator !=(Vt_ShapeData const & other) const
```

AST · строки 338–340

```
339 Возвращает !(*this == other)
```

<a id="sym-764769"></a>

## Vt_ShapeData::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/types.h, строка 341 · function

```
void Vt_ShapeData::clear()
```

AST · строки 341–343

```
342 Вызывает memset(this, 0, sizeof(*this))
```

<a id="sym-764770"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 50 · prototype

```
VT_API std::ostream & VtStreamOut(std::vector<VtValue> const & val,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-764771"></a>

## VtValue::_Counted::_Counted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 99 · function

```
VtValue::_Counted::_Counted(T const & obj)
```

AST · строки 99–101

```
99 Инициализирует — : _obj(obj)
100 Записывает в _refCount значение 0
```

<a id="sym-764772"></a>

## VtValue::_Counted::IsUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 102 · function

```
bool VtValue::_Counted::IsUnique() const
```

Результат определяет оператор == для левого операнда _refCount и правого операнда 1.

AST · строки 102–102

```
102 Возвращает _refCount == 1
```

<a id="sym-764773"></a>

## VtValue::_Counted::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 103 · function

```
T const & VtValue::_Counted::Get() const
```

Границы Ctags · строки 103–103

```
103 Возвращает _obj
```

<a id="sym-764774"></a>

## VtValue::_Counted::GetMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 104 · function

```
T & VtValue::_Counted::GetMutable()
```

Границы Ctags · строки 104–104

```
104 Возвращает _obj
```

<a id="sym-764775"></a>

## VtValue::TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 110 · function

```
void VtValue::TfDelegatedCountIncrement(_Counted const * d)
```

Передаёт управление d->_refCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает d->_refCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-764776"></a>

## VtValue::TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 113 · function

```
void VtValue::TfDelegatedCountDecrement(_Counted const * d)
```

AST · строки 113–118

```
114 Если (d->_refCount.fetch_sub(1, std::memory_order_release) == 1)
115   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
116   Операция — delete d
```

<a id="sym-764777"></a>

## VtValue::_TypeInfo::_TypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 175 · function

```
VtValue::_TypeInfo::_TypeInfo(const std::type_info & ti,const std::type_info & elementTi,int knownTypeIndex,bool isArray,bool isHashable,bool isProxy,bool canComposeOver,bool canTransform,_CopyInitFunc copyInit,_DestroyFunc destroy,_MoveFunc move,_CanHashFunc canHash,_HashFunc hash,_EqualFunc equal,_EqualPtrFunc equalPtr,_MakeMutableFunc makeMutable,_GetPyObjFunc getPyObj,_GetValueRefFunc getValueRef,_StreamOutFunc streamOut,_GetTypeidFunc getTypeid,_IsArrayValuedFunc isArrayValued,_GetElementTypeidFunc getElementTypeid,_GetShapeDataFunc getShapeData,_GetNumElementsFunc getNumElements,_ProxyHoldsTypeFunc proxyHoldsType,_GetProxiedTypeFunc getProxiedType,_GetProxiedTypeidFunc getProxiedTypeid,_GetProxiedObjPtrFunc getProxiedObjPtr,_GetProxiedAsVtValueFunc getProxiedAsVtValue)
```

AST · строки 175–234

```
204 Инициализирует — : typeInfo(ti) , elementTypeInfo(elementTi) , knownTypeIndex(knownTypeIndex) , isProxy(isProxy) , isArray(isArray) , isHashable(isHashable) , canComposeOver(canComposeOver) , canTransform(canTransform) // Function table , _copyInit(copyInit) , _destroy(destroy) , _move(move) , _canHash(canHash) , _hash(hash) , _equal(equal) , _equalPtr(equalPtr) , _makeMutable(makeMutable) , _getPyObj(getPyObj) , _getValueRef(getValueRef) , _streamOut(streamOut) , _getTypeid(getTypeid) , _isArrayValued(isArrayValued) , _getElementTypeid(getElementTypeid) , _getShapeData(getShapeData) , _getNumElements(getNumElements) , _proxyHoldsType(proxyHoldsType) , _getProxiedType(getProxiedType) , _getProxiedTypeid(getProxiedTypeid) , _getProxiedObjPtr(getProxiedObjPtr) , _getProxiedAsVtValue(getProxiedAsVtValue)
234 Пустое тело функции.
```

<a id="sym-764778"></a>

## VtValue::_TypeInfo::CopyInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 237 · function

```
void VtValue::_TypeInfo::CopyInit(_Storage const & src,_Storage & dst) const
```

Передаёт управление _copyInit с аргументами src, dst. Сам вызов записан как отдельная инструкция.

AST · строки 237–239

```
238 Вызывает _copyInit(src, dst)
```

<a id="sym-764779"></a>

## VtValue::_TypeInfo::Destroy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 240 · function

```
void VtValue::_TypeInfo::Destroy(_Storage & storage) const
```

Передаёт управление _destroy с аргументами storage. Сам вызов записан как отдельная инструкция.

AST · строки 240–242

```
241 Вызывает _destroy(storage)
```

<a id="sym-764780"></a>

## VtValue::_TypeInfo::Move

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 243 · function

```
void VtValue::_TypeInfo::Move(_Storage & src,_Storage & dst) const
```

Передаёт управление _move с аргументами src, dst. Сам вызов записан как отдельная инструкция.

AST · строки 243–245

```
244 Вызывает _move(src, dst)
```

<a id="sym-764781"></a>

## VtValue::_TypeInfo::CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 246 · function

```
bool VtValue::_TypeInfo::CanHash(_Storage const & storage) const
```

Возвращает результат _canHash с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает _canHash(storage)
```

<a id="sym-764782"></a>

## VtValue::_TypeInfo::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 249 · function

```
size_t VtValue::_TypeInfo::Hash(_Storage const & storage) const
```

Возвращает результат _hash с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает _hash(storage)
```

<a id="sym-764783"></a>

## VtValue::_TypeInfo::Equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 252 · function

```
bool VtValue::_TypeInfo::Equal(_Storage const & lhs,_Storage const & rhs) const
```

Возвращает результат _equal с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает _equal(lhs, rhs)
```

<a id="sym-764784"></a>

## VtValue::_TypeInfo::EqualPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 255 · function

```
bool VtValue::_TypeInfo::EqualPtr(_Storage const & lhs,void const * rhs) const
```

Возвращает результат _equalPtr с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает _equalPtr(lhs, rhs)
```

<a id="sym-764785"></a>

## VtValue::_TypeInfo::MakeMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 258 · function

```
void VtValue::_TypeInfo::MakeMutable(_Storage & storage) const
```

Передаёт управление _makeMutable с аргументами storage. Сам вызов записан как отдельная инструкция.

AST · строки 258–260

```
259 Вызывает _makeMutable(storage)
```

<a id="sym-764786"></a>

## VtValue::_TypeInfo::GetPyObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 261 · function

```
TfPyObjWrapper VtValue::_TypeInfo::GetPyObj(_Storage const & storage) const
```

Возвращает результат _getPyObj с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–263

```
262 Возвращает _getPyObj(storage)
```

<a id="sym-764787"></a>

## VtValue::_TypeInfo::GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 264 · prototype

```
VtValueRef VtValue::_TypeInfo::GetValueRef(_Storage const & storage,bool rvalue) const
```

[Разбор связанной реализации](symbols-0765.md#sym-764970)

<a id="sym-764788"></a>

## VtValue::_TypeInfo::StreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 266 · function

```
std::ostream & VtValue::_TypeInfo::StreamOut(_Storage const & storage,std::ostream & out) const
```

Возвращает результат _streamOut с аргументами storage, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–269

```
268 Возвращает _streamOut(storage, out)
```

<a id="sym-764789"></a>

## VtValue::_TypeInfo::IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 270 · function

```
bool VtValue::_TypeInfo::IsArrayValued(_Storage const & storage) const
```

Возвращает результат _isArrayValued с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–272

```
271 Возвращает _isArrayValued(storage)
```

<a id="sym-764790"></a>

## VtValue::_TypeInfo::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 273 · function

```
std::type_info const & VtValue::_TypeInfo::GetElementTypeid(_Storage const & storage) const
```

Возвращает результат _getElementTypeid с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 273–275

```
274 Возвращает _getElementTypeid(storage)
```

<a id="sym-764791"></a>

## VtValue::_TypeInfo::GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 276 · function

```
std::type_info const & VtValue::_TypeInfo::GetTypeid(_Storage const & storage) const
```

Возвращает результат _getTypeid с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–278

```
277 Возвращает _getTypeid(storage)
```

<a id="sym-764792"></a>

## VtValue::_TypeInfo::GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 279 · function

```
const Vt_ShapeData * VtValue::_TypeInfo::GetShapeData(_Storage const & storage) const
```

Возвращает результат _getShapeData с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает _getShapeData(storage)
```

<a id="sym-764793"></a>

## VtValue::_TypeInfo::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 282 · function

```
size_t VtValue::_TypeInfo::GetNumElements(_Storage const & storage) const
```

Возвращает результат _getNumElements с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–284

```
283 Возвращает _getNumElements(storage)
```

<a id="sym-764794"></a>

## VtValue::_TypeInfo::ProxyHoldsType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 285 · function

```
bool VtValue::_TypeInfo::ProxyHoldsType(_Storage const & storage,std::type_info const & t) const
```

Возвращает результат _proxyHoldsType с аргументами storage, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает _proxyHoldsType(storage, t)
```

<a id="sym-764795"></a>

## VtValue::_TypeInfo::GetProxiedType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 289 · function

```
TfType VtValue::_TypeInfo::GetProxiedType(_Storage const & storage) const
```

Возвращает результат _getProxiedType с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–291

```
290 Возвращает _getProxiedType(storage)
```

<a id="sym-764796"></a>

## VtValue::_TypeInfo::GetProxiedTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 292 · function

```
std::type_info const & VtValue::_TypeInfo::GetProxiedTypeid(_Storage const & storage) const
```

Возвращает результат _getProxiedTypeid с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 292–294

```
293 Возвращает _getProxiedTypeid(storage)
```

<a id="sym-764797"></a>

## VtValue::_TypeInfo::GetProxiedAsVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 295 · function

```
VtValue VtValue::_TypeInfo::GetProxiedAsVtValue(_Storage const & storage) const
```

Возвращает результат _getProxiedAsVtValue с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–297

```
296 Возвращает _getProxiedAsVtValue(storage)
```

<a id="sym-764798"></a>

## VtValue::_TypeInfo::GetProxiedObjPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 298 · function

```
void const * VtValue::_TypeInfo::GetProxiedObjPtr(_Storage const & storage) const
```

Возвращает результат _getProxiedObjPtr с аргументами storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–300

```
299 Возвращает _getProxiedObjPtr(storage)
```

<a id="sym-764799"></a>

## VtValue::_NonArrayHelper::GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 342 · function

```
const Vt_ShapeData * VtValue::_NonArrayHelper::GetShapeData(T const &)
```

AST · строки 342–342

```
342 Возвращает NULL
```

<a id="sym-764800"></a>

## VtValue::_NonArrayHelper::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 343 · function

```
size_t VtValue::_NonArrayHelper::GetNumElements(T const &)
```

AST · строки 343–343

```
343 Возвращает 0
```

<a id="sym-764801"></a>

## VtValue::_NonArrayHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 344 · function

```
std::type_info const & VtValue::_NonArrayHelper::GetElementTypeid()
```

Возвращает результат typeid с аргументами void. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 344–346

```
345 Возвращает typeid(void)
```

<a id="sym-764802"></a>

## VtValue::_IsArrayHelper::GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 352 · function

```
const Vt_ShapeData * VtValue::_IsArrayHelper::GetShapeData(Array const & obj)
```

Возвращает результат obj._GetShapeData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–354

```
353 Возвращает obj._GetShapeData()
```

<a id="sym-764803"></a>

## VtValue::_IsArrayHelper::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 355 · function

```
size_t VtValue::_IsArrayHelper::GetNumElements(Array const & obj)
```

Возвращает результат obj.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–357

```
356 Возвращает obj.size()
```

<a id="sym-764804"></a>

## VtValue::_IsArrayHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 358 · function

```
std::type_info const & VtValue::_IsArrayHelper::GetElementTypeid()
```

Возвращает результат typeid с аргументами typename Array::ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 358–360

```
359 Возвращает typeid(typename Array::ElementType)
```

<a id="sym-764805"></a>

## VtValue::_IsArrayEditHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 367 · function

```
std::type_info const & VtValue::_IsArrayEditHelper::GetElementTypeid()
```

Возвращает результат typeid с аргументами typename ArrayEdit::ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags с фрагментами · строки 367–369

```
368 Возвращает typeid(typename ArrayEdit::ElementType)
```

<a id="sym-764806"></a>

## VtValue::_TypedProxyEqualityImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 385 · function

```
decltype(a==b) VtValue::_TypedProxyEqualityImpl(T const & a,T const & b,int)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 385–387

```
386 Возвращает a == b
```

<a id="sym-764807"></a>

## VtValue::_TypedProxyEqualityImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 391 · function

```
bool VtValue::_TypedProxyEqualityImpl(NoEqual const & a,NoEqual const & b,long)
```

AST · строки 391–393

```
392 Возвращает VtGetProxiedObject(a) == VtGetProxiedObject(b)
```

<a id="sym-764808"></a>

## VtValue::_ErasedProxyEqualityImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 397 · function

```
decltype(a==b) VtValue::_ErasedProxyEqualityImpl(T const & a,T const & b,int)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 397–399

```
398 Возвращает a == b
```

<a id="sym-764809"></a>

## VtValue::_ErasedProxyEqualityImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 403 · function

```
bool VtValue::_ErasedProxyEqualityImpl(NoEqual const & a,NoEqual const & b,long)
```

AST · строки 403–405

```
404 Возвращает *VtGetErasedProxiedVtValue(a) == *VtGetErasedProxiedVtValue(b)
```

<a id="sym-764810"></a>

## VtValue::_TypedProxyHelper::CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 413 · function

```
bool VtValue::_TypedProxyHelper::CanHash(T const &)
```

AST · строки 413–413

```
413 Возвращает VtIsHashable<ProxiedType>()
```

<a id="sym-764811"></a>

## VtValue::_TypedProxyHelper::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 414 · function

```
size_t VtValue::_TypedProxyHelper::Hash(T const & obj)
```

AST · строки 414–416

```
415 Возвращает VtHashValue(VtGetProxiedObject(obj))
```

<a id="sym-764812"></a>

## VtValue::_TypedProxyHelper::Equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 417 · function

```
bool VtValue::_TypedProxyHelper::Equal(T const & a,T const & b)
```

Возвращает результат _TypedProxyEqualityImpl с аргументами a, b, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–423

```
422 Возвращает _TypedProxyEqualityImpl(a, b, 0)
```

<a id="sym-764813"></a>

## VtValue::_TypedProxyHelper::GetPyObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 424 · function

```
TfPyObjWrapper VtValue::_TypedProxyHelper::GetPyObj(T const & obj)
```

AST · строки 424–432

```
425 Ветка препроцессора — #ifdef PXR_PYTHON_SUPPORT_ENABLED
426   Объявляет — ProxiedType const &p = VtGetProxiedObject(obj);
427   Объявляет — TfPyLock lock;
428   Возвращает pxr_boost::python::api::object(p)
429   Ветка препроцессора — #else
430     Возвращает {}
```

<a id="sym-764814"></a>

## VtValue::_TypedProxyHelper::GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 433 · prototype

```
VtValueRef VtValue::_TypedProxyHelper::GetValueRef(T const & obj)
```

[Разбор связанной реализации](symbols-0765.md#sym-764971)

<a id="sym-764815"></a>

## VtValue::_TypedProxyHelper::StreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 434 · function

```
std::ostream & VtValue::_TypedProxyHelper::StreamOut(T const & obj,std::ostream & out)
```

Границы Ctags · строки 434–436

```
435 Возвращает VtStreamOut(VtGetProxiedObject(obj), out)
```

<a id="sym-764816"></a>

## VtValue::_TypedProxyHelper::GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 437 · function

```
Vt_ShapeData const * VtValue::_TypedProxyHelper::GetShapeData(T const & obj)
```

AST · строки 437–440

```
438 Возвращает _ArrayHelper<ProxiedType>::GetShapeData( VtGetProxiedObject(obj))
```

<a id="sym-764817"></a>

## VtValue::_TypedProxyHelper::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 441 · function

```
size_t VtValue::_TypedProxyHelper::GetNumElements(T const & obj)
```

AST · строки 441–444

```
442 Возвращает _ArrayHelper<ProxiedType>::GetNumElements( VtGetProxiedObject(obj))
```

<a id="sym-764818"></a>

## VtValue::_TypedProxyHelper::IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 445 · function

```
bool VtValue::_TypedProxyHelper::IsArrayValued(T const &)
```

AST · строки 445–447

```
446 Возвращает VtIsArray<ProxiedType>::value
```

<a id="sym-764819"></a>

## VtValue::_TypedProxyHelper::GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 448 · function

```
std::type_info const & VtValue::_TypedProxyHelper::GetTypeid(T const &)
```

Возвращает результат typeid с аргументами ProxiedType. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 448–450

```
449 Возвращает typeid(ProxiedType)
```

<a id="sym-764820"></a>

## VtValue::_TypedProxyHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 451 · function

```
std::type_info const & VtValue::_TypedProxyHelper::GetElementTypeid(T const &)
```

Границы Ctags · строки 451–453

```
452 Возвращает _ArrayHelper<ProxiedType>::GetElementTypeid()
```

<a id="sym-764821"></a>

## VtValue::_TypedProxyHelper::GetProxiedAsVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 454 · function

```
VtValue VtValue::_TypedProxyHelper::GetProxiedAsVtValue(T const & obj)
```

AST · строки 454–456

```
455 Возвращает VtValue(VtGetProxiedObject(obj))
```

<a id="sym-764822"></a>

## VtValue::_TypedProxyHelper::HoldsType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 457 · function

```
bool VtValue::_TypedProxyHelper::HoldsType(T const & tp,std::type_info const & query)
```

AST · строки 457–459

```
458 Возвращает TfSafeTypeCompare(typeid(ProxiedType), query)
```

<a id="sym-764823"></a>

## VtValue::_TypedProxyHelper::GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 460 · function

```
TfType VtValue::_TypedProxyHelper::GetTfType(T const & tp)
```

AST · строки 460–462

```
461 Возвращает TfType::Find<ProxiedType>()
```

<a id="sym-764824"></a>

## VtValue::_TypedProxyHelper::GetObjPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 463 · function

```
void const * VtValue::_TypedProxyHelper::GetObjPtr(T const & tp)
```

AST · строки 463–465

```
464 Возвращает static_cast<void const *>(&VtGetProxiedObject(tp))
```

<a id="sym-764825"></a>

## VtValue::_ErasedProxyHelper::CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 472 · function

```
bool VtValue::_ErasedProxyHelper::CanHash(ErasedProxy const & proxy)
```

AST · строки 472–474

```
473 Возвращает VtGetErasedProxiedVtValue(proxy)->CanHash()
```

<a id="sym-764826"></a>

## VtValue::_ErasedProxyHelper::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 475 · function

```
size_t VtValue::_ErasedProxyHelper::Hash(ErasedProxy const & proxy)
```

AST · строки 475–477

```
476 Возвращает VtGetErasedProxiedVtValue(proxy)->GetHash()
```

<a id="sym-764827"></a>

## VtValue::_ErasedProxyHelper::Equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 478 · function

```
bool VtValue::_ErasedProxyHelper::Equal(ErasedProxy const & a,ErasedProxy const & b)
```

Возвращает результат _ErasedProxyEqualityImpl с аргументами a, b, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–484

```
483 Возвращает _ErasedProxyEqualityImpl(a, b, 0)
```

<a id="sym-764828"></a>

## VtValue::_ErasedProxyHelper::GetPyObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 485 · function

```
TfPyObjWrapper VtValue::_ErasedProxyHelper::GetPyObj(ErasedProxy const & obj)
```

AST · строки 485–493

```
486 Ветка препроцессора — #ifdef PXR_PYTHON_SUPPORT_ENABLED
487   Объявляет — VtValue const *val = VtGetErasedProxiedVtValue(obj);
488   Объявляет — TfPyLock lock;
489   Возвращает pxr_boost::python::api::object(*val)
490   Ветка препроцессора — #else
491     Возвращает {}
```

<a id="sym-764829"></a>

## VtValue::_ErasedProxyHelper::GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 494 · prototype

```
VtValueRef VtValue::_ErasedProxyHelper::GetValueRef(ErasedProxy const & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-764830"></a>

## VtValue::_ErasedProxyHelper::StreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 496 · function

```
std::ostream & VtValue::_ErasedProxyHelper::StreamOut(ErasedProxy const & obj,std::ostream & out)
```

Возвращает результат VtStreamOut с аргументами obj, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–498

```
497 Возвращает VtStreamOut(obj, out)
```

<a id="sym-764831"></a>

## VtValue::_ErasedProxyHelper::GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 499 · function

```
Vt_ShapeData const * VtValue::_ErasedProxyHelper::GetShapeData(ErasedProxy const & obj)
```

AST · строки 499–501

```
500 Возвращает VtGetErasedProxiedVtValue(obj)->_GetShapeData()
```

<a id="sym-764832"></a>

## VtValue::_ErasedProxyHelper::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 502 · function

```
size_t VtValue::_ErasedProxyHelper::GetNumElements(ErasedProxy const & obj)
```

AST · строки 502–504

```
503 Возвращает VtGetErasedProxiedVtValue(obj)->_GetNumElements()
```

<a id="sym-764833"></a>

## VtValue::_ErasedProxyHelper::IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 505 · function

```
bool VtValue::_ErasedProxyHelper::IsArrayValued(ErasedProxy const & obj)
```

AST · строки 505–507

```
506 Возвращает VtGetErasedProxiedVtValue(obj)->IsArrayValued()
```

<a id="sym-764834"></a>

## VtValue::_ErasedProxyHelper::GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 508 · function

```
std::type_info const & VtValue::_ErasedProxyHelper::GetTypeid(ErasedProxy const & obj)
```

Границы Ctags · строки 508–510

```
509 Возвращает VtGetErasedProxiedVtValue(obj)->GetTypeid()
```

<a id="sym-764835"></a>

## VtValue::_ErasedProxyHelper::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 511 · function

```
std::type_info const & VtValue::_ErasedProxyHelper::GetElementTypeid(ErasedProxy const & obj)
```

Границы Ctags · строки 511–513

```
512 Возвращает VtGetErasedProxiedVtValue(obj)->GetElementTypeid()
```

<a id="sym-764836"></a>

## VtValue::_ErasedProxyHelper::GetProxiedAsVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 514 · function

```
VtValue VtValue::_ErasedProxyHelper::GetProxiedAsVtValue(ErasedProxy const & ep)
```

AST · строки 514–516

```
515 Возвращает *VtGetErasedProxiedVtValue(ep)
```

<a id="sym-764837"></a>

## VtValue::_ErasedProxyHelper::HoldsType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 518 · function

```
bool VtValue::_ErasedProxyHelper::HoldsType(ErasedProxy const & ep,std::type_info const & query)
```

Возвращает результат VtErasedProxyHoldsType с аргументами ep, query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–520

```
519 Возвращает VtErasedProxyHoldsType(ep, query)
```

<a id="sym-764838"></a>

## VtValue::_ErasedProxyHelper::GetTfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 521 · function

```
TfType VtValue::_ErasedProxyHelper::GetTfType(ErasedProxy const & ep)
```

Возвращает результат VtGetErasedProxiedTfType с аргументами ep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–523

```
522 Возвращает VtGetErasedProxiedTfType(ep)
```

<a id="sym-764839"></a>

## VtValue::_ErasedProxyHelper::GetObjPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 524 · function

```
void const * VtValue::_ErasedProxyHelper::GetObjPtr(ErasedProxy const & ep)
```

AST · строки 524–527

```
525 Объявляет — VtValue const *val = VtGetErasedProxiedVtValue(ep);
526 Возвращает val ? val->_GetProxiedObjPtr() : nullptr
```

<a id="sym-764840"></a>

## VtValue::_TypeInfoImpl::_TypeInfoImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 546 · function

```
VtValue::_TypeInfoImpl::_TypeInfoImpl()
```

AST · строки 546–581

```
547 Инициализирует — : _TypeInfo(typeid(T), _ArrayHelper<T>::GetElementTypeid(), Vt_KnownValueTypeDetail::GetIndex<T>(), VtIsArray<T>::value, VtIsHashable<T>(), IsProxy, VtValueTypeCanCompose<T>::value, VtValueTypeCanTransform<T>::value, &This::_CopyInit, &This::_Destroy, &This::_Move, &This::_CanHash, &This::_Hash, &This::_Equal, &This::_EqualPtr, &This::_MakeMutable, &This::_GetPyObj, &This::_GetValueRef, &This::_StreamOut, &This::_GetTypeid, // Array support. &This::_IsArrayValued, &This::_GetElementTypeid, &This::_GetShapeData, &This::_GetNumElements, // Proxy support. &This::_ProxyHoldsType, &This::_GetProxiedType, &This::_GetProxiedTypeid, &This::_GetProxiedObjPtr, &This::_GetProxiedAsVtValue)
581 Пустое тело функции.
```

<a id="sym-764841"></a>

## VtValue::_TypeInfoImpl::GetObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 585 · function

```
T const & VtValue::_TypeInfoImpl::GetObj(_Storage const & storage)
```

Границы Ctags · строки 585–587

```
586 Возвращает Derived::_GetObj(_Container(storage))
```

<a id="sym-764842"></a>

## VtValue::_TypeInfoImpl::GetMutableObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 589 · function

```
T & VtValue::_TypeInfoImpl::GetMutableObj(_Storage & storage)
```

Границы Ctags · строки 589–591

```
590 Возвращает Derived::_GetMutableObj(_Container(storage))
```

<a id="sym-764843"></a>

## VtValue::_TypeInfoImpl::CopyInitObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 593 · function

```
void VtValue::_TypeInfoImpl::CopyInitObj(T const & objSrc,_Storage & dst)
```

AST · строки 593–595

```
594 Вызывает Derived::_PlaceCopy(&_Container(dst), objSrc)
```

<a id="sym-764844"></a>

## VtValue::_TypeInfoImpl::_CopyInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 603 · function

```
void VtValue::_TypeInfoImpl::_CopyInit(_Storage const & src,_Storage & dst)
```

AST · строки 603–605

```
604 Операция — new (&_Container(dst)) Container(_Container(src))
```

<a id="sym-764845"></a>

## VtValue::_TypeInfoImpl::_Destroy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 607 · function

```
void VtValue::_TypeInfoImpl::_Destroy(_Storage & storage)
```

AST · строки 607–609

```
608 Вызывает _Container(storage).~Container()
```

<a id="sym-764846"></a>

## VtValue::_TypeInfoImpl::_CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 611 · function

```
bool VtValue::_TypeInfoImpl::_CanHash(_Storage const & storage)
```

AST · строки 611–613

```
612 Возвращает ProxyHelper::CanHash(GetObj(storage))
```

<a id="sym-764847"></a>

## VtValue::_TypeInfoImpl::_Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 615 · function

```
size_t VtValue::_TypeInfoImpl::_Hash(_Storage const & storage)
```

AST · строки 615–617

```
616 Возвращает ProxyHelper::Hash(GetObj(storage))
```

<a id="sym-764848"></a>

## VtValue::_TypeInfoImpl::_Equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 619 · function

```
bool VtValue::_TypeInfoImpl::_Equal(_Storage const & lhs,_Storage const & rhs)
```

AST · строки 619–624

```
623 Возвращает ProxyHelper::Equal(GetObj(lhs), GetObj(rhs))
```

<a id="sym-764849"></a>

## VtValue::_TypeInfoImpl::_EqualPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 626 · function

```
bool VtValue::_TypeInfoImpl::_EqualPtr(_Storage const & lhs,void const * rhs)
```

AST · строки 626–632

```
630 Возвращает ProxyHelper::Equal( GetObj(lhs), *static_cast<T const *>(rhs))
```

<a id="sym-764850"></a>

## VtValue::_TypeInfoImpl::_Move

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 634 · function

```
void VtValue::_TypeInfoImpl::_Move(_Storage & src,_Storage & dst)
```

AST · строки 634–637

```
635 Операция — new (&_Container(dst)) Container(std::move(_Container(src)))
636 Вызывает _Destroy(src)
```

<a id="sym-764851"></a>

## VtValue::_TypeInfoImpl::_MakeMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 639 · function

```
void VtValue::_TypeInfoImpl::_MakeMutable(_Storage & storage)
```

Передаёт управление GetMutableObj с аргументами storage. Сам вызов записан как отдельная инструкция.

AST · строки 639–641

```
640 Вызывает GetMutableObj(storage)
```

<a id="sym-764852"></a>

## VtValue::_TypeInfoImpl::_GetPyObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 643 · function

```
TfPyObjWrapper VtValue::_TypeInfoImpl::_GetPyObj(_Storage const & storage)
```

AST · строки 643–645

```
644 Возвращает ProxyHelper::GetPyObj(GetObj(storage))
```

<a id="sym-764853"></a>

## VtValue::_TypeInfoImpl::_GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 647 · prototype

```
VtValueRef VtValue::_TypeInfoImpl::_GetValueRef(_Storage const & storage,bool rvalue)
```

[Разбор связанной реализации](symbols-0765.md#sym-764973)

<a id="sym-764854"></a>

## VtValue::_TypeInfoImpl::_StreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 649 · function

```
std::ostream & VtValue::_TypeInfoImpl::_StreamOut(_Storage const & storage,std::ostream & out)
```

Границы Ctags · строки 649–652

```
651 Возвращает ProxyHelper::StreamOut(GetObj(storage), out)
```

<a id="sym-764855"></a>

## VtValue::_TypeInfoImpl::_GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 654 · function

```
std::type_info const & VtValue::_TypeInfoImpl::_GetTypeid(_Storage const & storage)
```

Границы Ctags · строки 654–656

```
655 Возвращает ProxyHelper::GetTypeid(GetObj(storage))
```

<a id="sym-764856"></a>

## VtValue::_TypeInfoImpl::_IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 658 · function

```
bool VtValue::_TypeInfoImpl::_IsArrayValued(_Storage const & storage)
```

AST · строки 658–660

```
659 Возвращает ProxyHelper::IsArrayValued(GetObj(storage))
```

<a id="sym-764857"></a>

## VtValue::_TypeInfoImpl::_GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 663 · function

```
std::type_info const & VtValue::_TypeInfoImpl::_GetElementTypeid(_Storage const & storage)
```

AST · строки 663–665

```
664 Возвращает ProxyHelper::GetElementTypeid(GetObj(storage))
```

<a id="sym-764858"></a>

## VtValue::_TypeInfoImpl::_GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 667 · function

```
const Vt_ShapeData * VtValue::_TypeInfoImpl::_GetShapeData(_Storage const & storage)
```

AST · строки 667–669

```
668 Возвращает ProxyHelper::GetShapeData(GetObj(storage))
```

<a id="sym-764859"></a>

## VtValue::_TypeInfoImpl::_GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 671 · function

```
size_t VtValue::_TypeInfoImpl::_GetNumElements(_Storage const & storage)
```

AST · строки 671–673

```
672 Возвращает ProxyHelper::GetNumElements(GetObj(storage))
```

<a id="sym-764860"></a>

## VtValue::_TypeInfoImpl::_ProxyHoldsType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 676 · function

```
bool VtValue::_TypeInfoImpl::_ProxyHoldsType(_Storage const & storage,std::type_info const & t)
```

AST · строки 676–678

```
677 Возвращает ProxyHelper::HoldsType(GetObj(storage), t)
```

<a id="sym-764861"></a>

## VtValue::_TypeInfoImpl::_GetProxiedType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 681 · function

```
TfType VtValue::_TypeInfoImpl::_GetProxiedType(_Storage const & storage)
```

AST · строки 681–683

```
682 Возвращает ProxyHelper::GetTfType(GetObj(storage))
```

<a id="sym-764862"></a>

## VtValue::_TypeInfoImpl::_GetProxiedTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 686 · function

```
std::type_info const & VtValue::_TypeInfoImpl::_GetProxiedTypeid(_Storage const & storage)
```

AST · строки 686–688

```
687 Возвращает ProxyHelper::GetTypeid(GetObj(storage))
```

<a id="sym-764863"></a>

## VtValue::_TypeInfoImpl::_GetProxiedObjPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 691 · function

```
void const * VtValue::_TypeInfoImpl::_GetProxiedObjPtr(_Storage const & storage)
```

AST · строки 691–693

```
692 Возвращает ProxyHelper::GetObjPtr(GetObj(storage))
```

<a id="sym-764864"></a>

## VtValue::_TypeInfoImpl::_GetProxiedAsVtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 696 · function

```
VtValue VtValue::_TypeInfoImpl::_GetProxiedAsVtValue(_Storage const & storage)
```

AST · строки 696–698

```
697 Возвращает ProxyHelper::GetProxiedAsVtValue(GetObj(storage))
```

<a id="sym-764865"></a>

## VtValue::_TypeInfoImpl::_Container

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 703 · function

```
Container & VtValue::_TypeInfoImpl::_Container(_Storage & storage)
```

Границы Ctags · строки 703–706

```
705 Возвращает *reinterpret_cast<Container *>(&storage)
```

<a id="sym-764866"></a>

## VtValue::_TypeInfoImpl::_Container

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 707 · function

```
Container const & VtValue::_TypeInfoImpl::_Container(_Storage const & storage)
```

Границы Ctags · строки 707–710

```
709 Возвращает *reinterpret_cast<Container const *>(&storage)
```

<a id="sym-764867"></a>

## VtValue::_LocalTypeInfo::_LocalTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 723 · function

```
VtValue::_LocalTypeInfo::_LocalTypeInfo()
```

AST · строки 723–725

```
724 Инициализирует — : _TypeInfoImpl<T, T, _LocalTypeInfo<T>>()
725 Пустое тело функции.
```

<a id="sym-764868"></a>

## VtValue::_LocalTypeInfo::_GetMutableObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 728 · function

```
T & VtValue::_LocalTypeInfo::_GetMutableObj(T & obj)
```

Границы Ctags · строки 728–728

```
728 Возвращает obj
```

<a id="sym-764869"></a>

## VtValue::_LocalTypeInfo::_GetObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 729 · function

```
T const & VtValue::_LocalTypeInfo::_GetObj(T const & obj)
```

Границы Ctags · строки 729–729

```
729 Возвращает obj
```

<a id="sym-764870"></a>

## VtValue::_LocalTypeInfo::_PlaceCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 731 · function

```
void VtValue::_LocalTypeInfo::_PlaceCopy(T * dst,T const & src)
```

AST · строки 731–731

```
731 Операция — new (dst) T(src)
```

<a id="sym-764871"></a>

## VtValue::_RemoteTypeInfo::_RemoteTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 744 · function

```
VtValue::_RemoteTypeInfo::_RemoteTypeInfo()
```

AST · строки 744–747

```
745 Инициализирует — : _TypeInfoImpl< T, TfDelegatedCountPtr<_Counted<T>>, _RemoteTypeInfo<T>>()
747 Пустое тело функции.
```

<a id="sym-764872"></a>

## VtValue::_RemoteTypeInfo::_GetMutableObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 751 · function

```
T & VtValue::_RemoteTypeInfo::_GetMutableObj(Ptr & ptr)
```

Границы Ctags · строки 751–756

```
752 Если (!ptr->IsUnique())
753   Записывает в ptr значение TfMakeDelegatedCountPtr<_Counted<T>>(ptr->Get())
755 Возвращает ptr->GetMutable()
```

<a id="sym-764873"></a>

## VtValue::_RemoteTypeInfo::_GetObj

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 757 · function

```
T const & VtValue::_RemoteTypeInfo::_GetObj(Ptr const & ptr)
```

Возвращает результат ptr->Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 757–757

```
757 Возвращает ptr->Get()
```

<a id="sym-764874"></a>

## VtValue::_RemoteTypeInfo::_PlaceCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 759 · function

```
void VtValue::_RemoteTypeInfo::_PlaceCopy(Ptr * dst,T const & src)
```

AST · строки 759–761

```
760 Операция — new (dst) Ptr(TfDelegatedCountIncrementTag, new _Counted<T>(src))
```

<a id="sym-764875"></a>

## VtValue::_HoldAside::_HoldAside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 778 · function

```
VtValue::_HoldAside::_HoldAside(VtValue * val)
```

AST · строки 778–783

```
779 Инициализирует — : info((val->IsEmpty() || val->_IsLocalAndTriviallyCopyable()) ? static_cast<_TypeInfo const *>(NULL) : val->_info.Get())
781 Если (info)
782   Вызывает info->Move(val->_storage, storage)
```

<a id="sym-764876"></a>

## VtValue::_HoldAside::~_HoldAside

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 784 · function

```
VtValue::_HoldAside::~_HoldAside()
```

AST · строки 784–787

```
785 Если (info)
786   Вызывает info->Destroy(storage)
```

<a id="sym-764877"></a>

## VtValue::_Init::_GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 800 · function

```
TfPointerAndBits<const _TypeInfo> VtValue::_Init::_GetTypeInfo()
```

AST · строки 800–807

```
801 Объявляет — static const TypeInfo ti;
802 Объявляет — static constexpr unsigned int flags = (TypeInfo::IsLocal ? _LocalFlag : 0) | (TypeInfo::HasTrivialCopy ? _TrivialCopyFlag : 0) | (TypeInfo::IsProxy ? _ProxyFlag : 0);
806 Возвращает TfPointerAndBits<const _TypeInfo>(&ti, flags)
```

<a id="sym-764878"></a>

## VtValue::_Init::Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 809 · function

```
void VtValue::_Init::Init(VtValue * val,T const & obj)
```

AST · строки 809–817

```
810 Записывает в val->_info значение _GetTypeInfo()
811 Если (std::is_same_v<T, StoredType>)
812   Вызывает TypeInfo::CopyInitObj(obj, val->_storage)
814 Иначе
815   Вызывает TypeInfo::CopyInitObj(StoredType {obj}, val->_storage)
```

<a id="sym-764879"></a>

## VtValue::VtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 823 · function

```
VtValue::VtValue()
```

AST · строки 823–823

```
823 Пустое тело функции.
```

<a id="sym-764880"></a>

## VtValue::VtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 826 · function

```
VtValue::VtValue(VtValue const & other)
```

Передаёт управление _Copy с аргументами other, *this. Сам вызов записан как отдельная инструкция.

AST · строки 826–828

```
827 Вызывает _Copy(other, *this)
```

<a id="sym-764881"></a>

## VtValue::VtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 831 · function

```
VtValue::VtValue(VtValue && other)
```

Передаёт управление _Move с аргументами other, *this. Сам вызов записан как отдельная инструкция.

AST · строки 831–833

```
832 Вызывает _Move(other, *this)
```

<a id="sym-764882"></a>

## VtValue::VtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 841 · function

```
VtValue::VtValue(T const & obj)
```

AST · строки 841–843

```
842 Вызывает _Init<T>::Init(this, obj)
```

<a id="sym-764883"></a>

## VtValue::VtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 847 · prototype

```
VT_API VtValue::VtValue(VtValueRef ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-764884"></a>

## VtValue::Take

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 869 · function

```
VtValue VtValue::Take(T & obj)
```

AST · строки 869–873

```
870 Объявляет — VtValue ret;
871 Вызывает ret.Swap(obj)
872 Возвращает ret
```

<a id="sym-764885"></a>

## VtValue::~VtValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 876 · function

```
VtValue::~VtValue()
```

Передаёт управление _Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 876–876

```
876 Вызывает _Clear()
```

<a id="sym-764886"></a>

## VtValue::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 879 · function

```
VtValue & VtValue::operator =(VtValue const & other)
```

Границы Ctags · строки 879–883

```
880 Если (ARCH_LIKELY(this != &other))
881   Вызывает _Copy(other, *this)
882 Возвращает *this
```

<a id="sym-764887"></a>

## VtValue::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 886 · function

```
VtValue & VtValue::operator =(VtValue && other)
```

Границы Ctags · строки 886–890

```
887 Если (ARCH_LIKELY(this != &other))
888   Вызывает _Move(other, *this)
889 Возвращает *this
```

<a id="sym-764888"></a>

## VtValue::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 894 · prototype

```
VT_API VtValue & VtValue::operator =(VtValueRef ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-764889"></a>

## VtValue::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 898 · prototype

```
VtValue & VtValue::operator =(T const & obj)
```

Комментарий исходника

```
Assignment operator from any type.
```

<a id="sym-764890"></a>

## VtValue::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 901 · function

```
VtValue & VtValue::Swap(VtValue & rhs)
```

Границы Ctags · строки 901–910

```
903 Если (!IsEmpty() || !rhs.IsEmpty())
904   Объявляет — VtValue tmp;
905   Вызывает _Move(*this, tmp)
906   Вызывает _Move(rhs, *this)
907   Вызывает _Move(tmp, rhs)
909 Возвращает *this
```

<a id="sym-764891"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 913 · function

```
void swap(VtValue & lhs,VtValue & rhs)
```

Передаёт управление lhs.Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 913–913

```
913 Вызывает lhs.Swap(rhs)
```

<a id="sym-764892"></a>

## VtValue::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 921 · function

```
void VtValue::Swap(T & rhs)
```

AST · строки 921–927

```
922 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValue::Swap with a type T that stores as T");
924 Если (!IsHolding<T>())
925   Записывает в *this значение T()
926 Вызывает UncheckedSwap(rhs)
```

<a id="sym-764893"></a>

## VtValue::UncheckedSwap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 935 · function

```
void VtValue::UncheckedSwap(T & rhs)
```

AST · строки 935–940

```
936 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValue::Swap with a type T that stores as T");
938 Объявляет — using std::swap;
939 Вызывает swap(_GetMutable<T>(), rhs)
```

<a id="sym-764894"></a>

## VtValue::UncheckedSwap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 943 · function

```
void VtValue::UncheckedSwap(VtValue & rhs)
```

Передаёт управление Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 943–943

```
943 Вызывает Swap(rhs)
```

<a id="sym-764895"></a>

## VtValue::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 949 · function

```
T VtValue::Remove()
```

AST · строки 949–954

```
950 Объявляет — T result;
951 Вызывает Swap(result)
952 Вызывает _Clear()
953 Возвращает result
```

<a id="sym-764896"></a>

## VtValue::UncheckedRemove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 960 · function

```
T VtValue::UncheckedRemove()
```

AST · строки 960–965

```
961 Объявляет — T result;
962 Вызывает UncheckedSwap(result)
963 Вызывает _Clear()
964 Возвращает result
```

<a id="sym-764897"></a>

## VtValue::Mutate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 972 · function

```
bool VtValue::Mutate(Fn && mutateFn)
```

AST · строки 972–980

```
973 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValue::Mutate a type T that stores as T");
975 Если (!IsHolding<T>())
976   Возвращает false
978 Вызывает UncheckedMutate<T>(std::forward<Fn>(mutateFn))
979 Возвращает true
```

<a id="sym-764898"></a>

## VtValue::UncheckedMutate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 987 · function

```
void VtValue::UncheckedMutate(Fn && mutateFn)
```

AST · строки 987–997

```
988 Операция — static_assert(std::is_same_v<T, typename Vt_ValueGetStored<T>::Type>, "Can only VtValue::Mutate a type T that stores as T");
993 Объявляет — T &stored =_GetMutable<T>();
994 Объявляет — T tmp = std::move(stored);
995 Вызывает std::forward<Fn>(mutateFn)(tmp)
996 Записывает в stored значение std::move(tmp)
```

<a id="sym-764899"></a>

## VtValue::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1002 · function

```
bool VtValue::IsHolding() const
```

AST · строки 1002–1004

```
1003 Возвращает _info.GetLiteral() && _TypeIs<T>()
```

<a id="sym-764900"></a>

## VtValue::IsArrayValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1007 · prototype

```
VT_API bool VtValue::IsArrayValued() const
```

Комментарий исходника

```
Return true if this holds a VtArray instance, false otherwise.
```

<a id="sym-764901"></a>

## VtValue::IsArrayEditValued

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1010 · prototype

```
VT_API bool VtValue::IsArrayEditValued() const
```

Комментарий исходника

```
Return true if this holds a VtArrayEdit instance, false otherwise.
```

<a id="sym-764902"></a>

## VtValue::GetArraySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1014 · function

```
size_t VtValue::GetArraySize() const
```

Возвращает результат _GetNumElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1014–1014

```
1014 Возвращает _GetNumElements()
```

<a id="sym-764903"></a>

## VtValue::GetTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1017 · prototype

```
VT_API std::type_info const & VtValue::GetTypeid() const
```

Комментарий исходника

```
Return the typeid of the type held by this value.
```

<a id="sym-764904"></a>

## VtValue::GetElementTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1022 · prototype

```
VT_API std::type_info const & VtValue::GetElementTypeid() const
```

Комментарий исходника

```
If this value holds a VtArray or VtArrayEdit instance, return the typeid
of its element type.  For example, if this value holds a VtIntArray or a
VtIntArrayEdit, return typeid(int).  Otherwise return typeid(void).
```

<a id="sym-764905"></a>

## VtValue::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1025 · prototype

```
VT_API TfType VtValue::GetType() const
```

Комментарий исходника

```
Returns the TfType of the type held by this value.
```

<a id="sym-764906"></a>

## VtValue::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1028 · prototype

```
VT_API std::string VtValue::GetTypeName() const
```

Комментарий исходника

```
Return the type name of the held typeid.
```

<a id="sym-764907"></a>

## VtValue::GetKnownValueTypeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1034 · function

```
int VtValue::GetKnownValueTypeIndex() const
```

AST · строки 1034–1040

```
1035 Если (ARCH_UNLIKELY(_IsProxy()))
1036   Возвращает _info->GetProxiedAsVtValue( _storage).GetKnownValueTypeIndex()
1039 Возвращает _info.GetLiteral() ? _info->knownTypeIndex : -1
```

<a id="sym-764908"></a>

## VtValue::UncheckedGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1046 · function

```
T const & VtValue::UncheckedGet() const
```

Границы Ctags · строки 1046–1046

```
1046 Возвращает _Get<T>()
```

<a id="sym-764909"></a>

## VtValue::UncheckedGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1052 · function

```
T VtValue::UncheckedGet()
```

AST · строки 1052–1052

```
1052 Возвращает UncheckedRemove<T>()
```

<a id="sym-764910"></a>

## VtValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1063 · function

```
T const & VtValue::Get() const
```

Границы Ctags · строки 1063–1074

```
1064 Операция — typedef Vt_DefaultValueFactory<T> Factory;
1068 Если (ARCH_UNLIKELY(!IsHolding<T>()))
1069   Возвращает *(static_cast<T const *>( _FailGet(Factory::Invoke, typeid(T))))
1073 Возвращает _Get<T>()
```

<a id="sym-764911"></a>

## VtValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1080 · function

```
T VtValue::Get()
```

AST · строки 1080–1091

```
1081 Операция — typedef Vt_DefaultValueFactory<T> Factory;
1085 Если (ARCH_UNLIKELY(!IsHolding<T>()))
1086   Возвращает *(static_cast<T const *>( _FailGet(Factory::Invoke, typeid(T))))
1090 Возвращает UncheckedRemove<T>()
```

<a id="sym-764912"></a>

## VtValue::GetWithDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1098 · function

```
T VtValue::GetWithDefault(T const & def=T ()) const
```

AST · строки 1098–1100

```
1099 Возвращает IsHolding<T>() ? UncheckedGet<T>() : def
```

<a id="sym-764913"></a>

## VtValue::RegisterCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1104 · function

```
void VtValue::RegisterCast(VtValue (* castFn)(VtValue const &))
```

AST · строки 1104–1106

```
1105 Вызывает _RegisterCast(typeid(From), typeid(To), castFn)
```

<a id="sym-764914"></a>

## VtValue::RegisterSimpleCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1111 · function

```
void VtValue::RegisterSimpleCast()
```

AST · строки 1111–1113

```
1112 Вызывает _RegisterCast(typeid(From), typeid(To), _SimpleCast<From, To>)
```

<a id="sym-764915"></a>

## VtValue::RegisterSimpleBidirectionalCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1118 · function

```
void VtValue::RegisterSimpleBidirectionalCast()
```

AST · строки 1118–1121

```
1119 Вызывает RegisterSimpleCast<From, To>()
1120 Вызывает RegisterSimpleCast<To, From>()
```

<a id="sym-764916"></a>

## VtValue::Cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1131 · function

```
VtValue VtValue::Cast(VtValue const & val)
```

AST · строки 1131–1135

```
1132 Объявляет — VtValue ret = val;
1133 Вызывает ret.Cast<T>()
1134 Возвращает ret
```

<a id="sym-764917"></a>

## VtValue::CastToTypeOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1145 · prototype

```
VT_API VtValue VtValue::CastToTypeOf(VtValue const & val,VtValue const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-764918"></a>

## VtValue::CastToTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1155 · prototype

```
VT_API VtValue VtValue::CastToTypeid(VtValue const & val,std::type_info const & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-764919"></a>

## VtValue::CanCastFromTypeidToTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1160 · function

```
bool VtValue::CanCastFromTypeidToTypeid(std::type_info const & from,std::type_info const & to)
```

Возвращает результат _CanCast с аргументами from, to. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1160–1163

```
1162 Возвращает _CanCast(from, to)
```

<a id="sym-764920"></a>

## VtValue::Cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1173 · function

```
VtValue & VtValue::Cast()
```

Границы Ctags · строки 1173–1177

```
1174 Если (IsHolding<T>())
1175   Возвращает *this
1176 Возвращает *this = _PerformCast(typeid(T), *this)
```

<a id="sym-764921"></a>

## VtValue::CastToTypeOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1186 · function

```
VtValue & VtValue::CastToTypeOf(VtValue const & other)
```

Границы Ctags · строки 1186–1188

```
1187 Возвращает CastToTypeid(other.GetTypeid())
```

<a id="sym-764922"></a>

## VtValue::CastToTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1197 · function

```
VtValue & VtValue::CastToTypeid(std::type_info const & type)
```

Границы Ctags · строки 1197–1202

```
1198 Если (!TfSafeTypeCompare(GetTypeid(), type))
1199   Записывает в *this значение _PerformCast(type, *this)
1201 Возвращает *this
```

<a id="sym-764923"></a>

## VtValue::CanCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1208 · function

```
bool VtValue::CanCast() const
```

AST · строки 1208–1210

```
1209 Возвращает _CanCast(GetTypeid(), typeid(T))
```

<a id="sym-764924"></a>

## VtValue::CanCastToTypeOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1215 · function

```
bool VtValue::CanCastToTypeOf(VtValue const & other) const
```

AST · строки 1215–1217

```
1216 Возвращает _CanCast(GetTypeid(), other.GetTypeid())
```

<a id="sym-764925"></a>

## VtValue::CanCastToTypeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1222 · function

```
bool VtValue::CanCastToTypeid(std::type_info const & type) const
```

AST · строки 1222–1224

```
1223 Возвращает _CanCast(GetTypeid(), type)
```

<a id="sym-764926"></a>

## VtValue::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1227 · function

```
bool VtValue::IsEmpty() const
```

AST · строки 1227–1227

```
1227 Возвращает _info.GetLiteral() == 0
```

<a id="sym-764927"></a>

## VtValue::Ref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1232 · prototype

```
VT_API VtValueRef VtValue::Ref() const
```

Комментарий исходника

```
Return a VtValueRef that refers to the current object held by this
VtValue.  The returned VtValueRef is invalidated and must not be used
after this VtValue is modified or destroyed.
```

<a id="sym-764928"></a>

## VtValue::Ref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1237 · prototype

```
VT_API VtValueRef VtValue::Ref()
```

Комментарий исходника

```
Return a VtValueRef that refers to the current object held by this
rvalue VtValue.  The returned VtValueRef is invalidated and must not be
used after this VtValue is modified or destroyed.
```

<a id="sym-764929"></a>

## VtValue::operator VtValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1240 · prototype

```
VT_API VtValue::operator VtValueRef() const
```

Комментарий исходника

```
Implicitly convert to VtValueRef.
```

<a id="sym-764930"></a>

## VtValue::operator VtValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1243 · prototype

```
VT_API VtValue::operator VtValueRef()
```

Комментарий исходника

```
Implicitly convert to an rvalue VtValueRef.
```

<a id="sym-764931"></a>

## VtValue::CanHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1246 · prototype

```
VT_API bool VtValue::CanHash() const
```

Комментарий исходника

```
Return true if the held object provides a hash implementation.
```

<a id="sym-764932"></a>

## VtValue::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1249 · prototype

```
VT_API size_t VtValue::GetHash() const
```

Комментарий исходника

```
Return a hash code for the held object by calling VtHashValue() on it.
```

<a id="sym-764933"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1251 · function

```
size_t hash_value(VtValue const & val)
```

Возвращает результат val.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1251–1253

```
1252 Возвращает val.GetHash()
```

<a id="sym-764934"></a>

## VtValue::CanComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1260 · prototype

```
VT_API bool VtValue::CanComposeOver() const
```

Комментарий исходника

```
Return true if this value holds a type that has been declared at compile
time to support composing over other types.  This is a fast check that
can be used to avoid calling `VtValueComposeOver(strong, weak)` if
`strong` does not support composing over.  Empty VtValue always can
compose over.
```

<a id="sym-764935"></a>

## VtValue::CanTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1267 · prototype

```
VT_API bool VtValue::CanTransform() const
```

Комментарий исходника

```
Return true if this value holds a type that has been declared to support
value transforms at compile time.  This is a fast check that can be used
to avoid calling the relatively slower `VtValueTryTransform(obj, xform)`
if `obj` does not support transforms at all.  Empty VtValue does not
support transforms.
```

<a id="sym-764936"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1271 · function

```
bool operator ==(VtValue const & lhs,T const & rhs)
```

AST · строки 1271–1274

```
1272 Операция — typedef typename Vt_ValueGetStored<T>::Type Stored;
1273 Возвращает lhs.IsHolding<Stored>() && lhs.UncheckedGet<Stored>() == rhs
```

<a id="sym-764937"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1276 · function

```
bool operator ==(T const & lhs,VtValue const & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1276–1278

```
1277 Возвращает rhs == lhs
```

<a id="sym-764938"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1282 · function

```
bool operator !=(VtValue const & lhs,T const & rhs)
```

AST · строки 1282–1284

```
1283 Возвращает !(lhs == rhs)
```

<a id="sym-764939"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1286 · function

```
bool operator !=(T const & lhs,VtValue const & rhs)
```

AST · строки 1286–1288

```
1287 Возвращает !(lhs == rhs)
```

<a id="sym-764940"></a>

## VtValue::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1291 · function

```
bool VtValue::operator ==(const VtValue & rhs) const
```

AST · строки 1291–1302

```
1292 Объявляет — bool empty = IsEmpty(), rhsEmpty = rhs.IsEmpty();
1293 Если (empty || rhsEmpty)
1295   Возвращает empty == rhsEmpty
1297 Если (_info.GetLiteral() == rhs._info.GetLiteral())
1299   Возвращает _info.Get()->Equal(_storage, rhs._storage)
1301 Возвращает _EqualityImpl(rhs)
```

<a id="sym-764941"></a>

## VtValue::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1303 · function

```
bool VtValue::operator !=(const VtValue & rhs) const
```

AST · строки 1303–1303

```
1303 Возвращает !(*this == rhs)
```

<a id="sym-764942"></a>

## VtValue::_GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1310 · prototype

```
VT_API const Vt_ShapeData * VtValue::_GetShapeData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764943"></a>

## VtValue::_GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1311 · prototype

```
VT_API size_t VtValue::_GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764944"></a>

## VtValue::_Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1314 · function

```
void VtValue::_Copy(VtValue const & src,VtValue & dst)
```

AST · строки 1314–1327

```
1315 Если (src.IsEmpty())
1316   Вызывает dst._Clear()
1317   Завершает вызов без значения
1320 Объявляет — _HoldAside tmp(&dst);
1321 Записывает в dst._info значение src._info
1322 Если (src._IsLocalAndTriviallyCopyable())
1323   Записывает в dst._storage значение src._storage
1324 Иначе
1325   Вызывает dst._info->CopyInit(src._storage, dst._storage)
```

<a id="sym-764945"></a>

## VtValue::_Move

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1329 · function

```
void VtValue::_Move(VtValue & src,VtValue & dst)
```

AST · строки 1329–1344

```
1330 Если (src.IsEmpty())
1331   Вызывает dst._Clear()
1332   Завершает вызов без значения
1335 Объявляет — _HoldAside tmp(&dst);
1336 Записывает в dst._info значение src._info
1337 Если (src._IsLocalAndTriviallyCopyable())
1338   Записывает в dst._storage значение src._storage
1339 Иначе
1340   Вызывает dst._info->Move(src._storage, dst._storage)
1343 Вызывает src._info.Set(nullptr, 0)
```

<a id="sym-764946"></a>

## VtValue::_TypeIs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1348 · function

```
bool VtValue::_TypeIs() const
```

AST · строки 1348–1358

```
1349 Если (VtIsKnownValueType_Workaround<T>::value)
1350   Возвращает _info->knownTypeIndex == VtGetKnownValueTypeIndex<T>() || ARCH_UNLIKELY(_IsProxy() && _TypeIsImpl(typeid(T)))
1353 Иначе
1354   Объявляет — std::type_info const &t = typeid(T);
1355   Возвращает TfSafeTypeCompare(_info->typeInfo, t) || ARCH_UNLIKELY(_IsProxy() && _TypeIsImpl(t))
```

<a id="sym-764947"></a>

## VtValue::_TypeIsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1360 · prototype

```
VT_API bool VtValue::_TypeIsImpl(std::type_info const & queriedType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764948"></a>

## VtValue::_EqualityImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1362 · prototype

```
VT_API bool VtValue::_EqualityImpl(VtValue const & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764949"></a>

## VtValue::_GetMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1366 · function

```
T & VtValue::_GetMutable()
```

AST · строки 1366–1376

```
1367 Операция — using TypeInfo = _TypeInfoFor<T>;
1368 Если (!VtIsValueProxy<T>::value)
1371   Если (ARCH_UNLIKELY(_IsProxy()))
1372     Записывает в *this значение _info->GetProxiedAsVtValue(_storage)
1375 Возвращает TypeInfo::GetMutableObj(_storage)
```

<a id="sym-764950"></a>

## VtValue::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1380 · function

```
T const & VtValue::_Get() const
```

AST · строки 1380–1390

```
1381 Операция — using TypeInfo = _TypeInfoFor<T>;
1382 Если (!VtIsValueProxy<T>::value)
1385   Если (ARCH_UNLIKELY(_IsProxy()))
1386     Возвращает *static_cast<T const *>(_GetProxiedObjPtr())
1389 Возвращает TypeInfo::GetObj(_storage)
```

<a id="sym-764951"></a>

## VtValue::_GetProxiedObjPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1392 · function

```
void const * VtValue::_GetProxiedObjPtr() const
```

Возвращает результат _info->GetProxiedObjPtr с аргументами _storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1394

```
1393 Возвращает _info->GetProxiedObjPtr(_storage)
```

<a id="sym-764952"></a>

## VtValue::_FailGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1399 · prototype

```
VT_API void const * VtValue::_FailGet(Vt_DefaultValueHolder (* factory)(),std::type_info const & queryType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-764953"></a>

## VtValue::_Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1402 · function

```
void VtValue::_Clear()
```

AST с фрагментами · строки 1402–1411

```
1404 Объявляет — ARCH_PRAGMA_PUSH // XXX: http://bug/DEV-16695 ARCH_PRAGMA_MAYBE_UNINITIALIZED if (_info.GetLiteral() && !_IsLocalAndTriviallyCopyable())
1408 Вызывает _info.Get()->Destroy(_storage)
1409 Объявляет — ARCH_PRAGMA_POP _info.Set(nullptr, 0);
```

<a id="sym-764954"></a>

## VtValue::_IsLocalAndTriviallyCopyable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1413 · function

```
bool VtValue::_IsLocalAndTriviallyCopyable() const
```

AST · строки 1413–1417

```
1414 Объявляет — unsigned int bits = _info.BitsAs<unsigned int>();
1415 Возвращает (bits & (_LocalFlag | _TrivialCopyFlag)) == (_LocalFlag | _TrivialCopyFlag)
```

<a id="sym-764955"></a>

## VtValue::_IsProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1419 · function

```
bool VtValue::_IsProxy() const
```

AST · строки 1419–1421

```
1420 Возвращает _info.BitsAs<unsigned int>() & _ProxyFlag
```

<a id="sym-764956"></a>

## VtValue::_RegisterCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1423 · prototype

```
VT_API void VtValue::_RegisterCast(std::type_info const & from,std::type_info const & to,VtValue (* castFn)(VtValue const &))
```

Реализация для этой записи пока не установлена.

<a id="sym-764957"></a>

## VtValue::_PerformCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1430 · prototype

```
VT_API VtValue VtValue::_PerformCast(std::type_info const & to,VtValue const & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-764958"></a>

## VtValue::_CanCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1435 · prototype

```
VT_API bool VtValue::_CanCast(std::type_info const & from,std::type_info const & to)
```

Реализация для этой записи пока не установлена.

<a id="sym-764959"></a>

## VtValue::_SimpleCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1439 · function

```
VtValue VtValue::_SimpleCast(VtValue const & val)
```

AST · строки 1439–1441

```
1440 Возвращает VtValue(To(val.UncheckedGet<From>()))
```

<a id="sym-764960"></a>

## VtValue::_GetPythonObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1450 · prototype

```
VT_API TfPyObjWrapper VtValue::_GetPythonObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-764961"></a>

## Vt_ValueShapeDataAccess::_GetShapeData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1459 · function

```
const Vt_ShapeData * Vt_ValueShapeDataAccess::_GetShapeData(const VtValue & value)
```

Возвращает результат value._GetShapeData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1459–1461

```
1460 Возвращает value._GetShapeData()
```

<a id="sym-764962"></a>

## Vt_ValueShapeDataAccess::_GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1463 · function

```
size_t Vt_ValueShapeDataAccess::_GetNumElements(const VtValue & value)
```

Возвращает результат value._GetNumElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1463–1465

```
1464 Возвращает value._GetNumElements()
```

<a id="sym-764963"></a>

## VtValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1475 · function

```
const VtValue & VtValue::Get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1475–1477

```
1476 Возвращает *this
```

<a id="sym-764964"></a>

## VtValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1481 · function

```
VtValue VtValue::Get()
```

Возвращает результат std::move с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1481–1483

```
1482 Возвращает std::move(*this)
```

<a id="sym-764965"></a>

## VtValue::UncheckedGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1487 · function

```
const VtValue & VtValue::UncheckedGet() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1487–1489

```
1488 Возвращает *this
```

<a id="sym-764966"></a>

## VtValue::UncheckedGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1493 · function

```
VtValue VtValue::UncheckedGet()
```

Возвращает результат std::move с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1493–1495

```
1494 Возвращает std::move(*this)
```

<a id="sym-764967"></a>

## VtValue::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1499 · function

```
bool VtValue::IsHolding() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 1499–1501

```
1500 Возвращает true
```

<a id="sym-764968"></a>

## VtValue::IsHolding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1506 · function

```
bool VtValue::IsHolding() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 1506–1508

```
1507 Возвращает false
```

<a id="sym-764969"></a>

## VtValue::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1528 · function

```
PXR_NAMESPACE_CLOSE_SCOPE PXR_NAMESPACE_OPEN_SCOPE VtValue & VtValue::operator =(T const & obj)
```

AST · строки 1528–1541

```
1530 Если (_TypeInfoFor<T>::IsLocal && _TypeInfoFor<T>::HasTrivialCopy)
1532   Вызывает _Clear()
1533   Вызывает _Init<T>::Init(this, obj)
1534   Возвращает *this
1536 Иначе
1537   Объявляет — _HoldAside tmp(this);
1538   Вызывает _Init<T>::Init(this, obj)
1539   Возвращает *this
```

<a id="sym-764970"></a>

## VtValue::_TypeInfo::GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1548 · function

```
VtValueRef VtValue::_TypeInfo::GetValueRef(_Storage const & storage,bool rvalue) const
```

Возвращает результат _getValueRef с аргументами storage, rvalue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1548–1551

```
1550 Возвращает _getValueRef(storage, rvalue)
```

<a id="sym-764971"></a>

## VtValue::_TypedProxyHelper::GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1555 · function

```
VtValueRef VtValue::_TypedProxyHelper::GetValueRef(T const & obj)
```

Возвращает результат VtGetProxiedObject с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1555–1558

```
1557 Возвращает VtGetProxiedObject(obj)
```

<a id="sym-764972"></a>

## VtValue::_ErasedProxyHelper::GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1562 · function

```
VtValueRef VtValue::_ErasedProxyHelper::GetValueRef(T const & obj)
```

Границы Ctags · строки 1562–1565

```
1564 Возвращает *VtGetErasedProxiedVtValue(obj)
```

<a id="sym-764973"></a>

## VtValue::_TypeInfoImpl::_GetValueRef

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/value.h, строка 1570 · function

```
VtValueRef VtValue::_TypeInfoImpl::_GetValueRef(_Storage const & storage,bool rvalue)
```

AST · строки 1570–1581

```
1572 Если (!IsProxy)
1576   Если (rvalue)
1577     Возвращает std::move(GetMutableObj(const_cast<_Storage &>(storage)))
1580 Возвращает ProxyHelper::GetValueRef(GetObj(storage))
```

<a id="sym-764974"></a>

## Vt_DefaultValueHolder::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 38 · function

```
Vt_DefaultValueHolder Vt_DefaultValueHolder::Create()
```

AST · строки 38–40

```
39 Возвращает Vt_DefaultValueHolder(TfAnyUniquePtr::New<T>(), typeid(T))
```

<a id="sym-764975"></a>

## Vt_DefaultValueHolder::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 45 · function

```
Vt_DefaultValueHolder Vt_DefaultValueHolder::Create(T const & val)
```

AST · строки 45–47

```
46 Возвращает Vt_DefaultValueHolder(TfAnyUniquePtr::New(val), typeid(T))
```

<a id="sym-764976"></a>

## Vt_DefaultValueHolder::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 50 · function

```
std::type_info const & Vt_DefaultValueHolder::GetType() const
```

Границы Ctags · строки 50–52

```
51 Возвращает *_type
```

<a id="sym-764977"></a>

## Vt_DefaultValueHolder::GetPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 56 · function

```
void const * Vt_DefaultValueHolder::GetPointer() const
```

Возвращает результат _ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает _ptr.Get()
```

<a id="sym-764978"></a>

## Vt_DefaultValueHolder::Vt_DefaultValueHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 61 · function

```
Vt_DefaultValueHolder::Vt_DefaultValueHolder(TfAnyUniquePtr && ptr,std::type_info const & type)
```

AST · строки 61–62

```
62 Инициализирует — : _ptr(std::move(ptr)), _type(&type)
62 Пустое тело функции.
```

<a id="sym-764979"></a>

## Vt_FindOrCreateDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 69 · prototype

```
void const * Vt_FindOrCreateDefaultValue(std::type_info const & type,Vt_DefaultValueHolder (* factory)())
```

Реализация для этой записи пока не установлена.

<a id="sym-764980"></a>

## VT_VALUE_SET_STORED_TYPE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 76 · prototype

```
VT_VALUE_SET_STORED_TYPE(char const *,std::string)
```

[Одноимённые определения макроса](macros.md#macro-2027)

<a id="sym-764981"></a>

## VT_VALUE_SET_STORED_TYPE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 77 · prototype

```
VT_VALUE_SET_STORED_TYPE(char *,std::string)
```

[Одноимённые определения макроса](macros.md#macro-2027)

<a id="sym-764982"></a>

## VT_VALUE_SET_STORED_TYPE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 85 · prototype

```
VT_VALUE_SET_STORED_TYPE(pxr_boost::python::object,TfPyObjWrapper)
```

[Одноимённые определения макроса](macros.md#macro-2027)

<a id="sym-764983"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 101 · prototype

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

[Разбор связанной реализации](symbols-0765.md#sym-764984)

<a id="sym-764984"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueCommon.h, строка 106 · function

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

AST · строки 106–108

```
107 Возвращает Vt_DefaultValueHolder::Create<T>()
```

<a id="sym-764985"></a>

## VtValueCanComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 28 · function

```
PXR_NAMESPACE_OPEN_SCOPE bool VtValueCanComposeOver(VtValueRef val)
```

Возвращает результат val.CanComposeOver без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает val.CanComposeOver()
```

<a id="sym-764986"></a>

## VtValueTypeCanComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 35 · prototype

```
VT_API bool VtValueTypeCanComposeOver(std::type_info const & strongType)
```

Реализация для этой записи пока не установлена.

<a id="sym-764987"></a>

## VtValueCanComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 44 · prototype

```
VT_API bool VtValueCanComposeOver(VtValueRef stronger,VtValueRef weaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-764988"></a>

## VtValueTryComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 49 · prototype

```
VT_API std::optional<VtValue> VtValueTryComposeOver(VtValueRef stronger,VtValueRef weaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-764989"></a>

## VtValueComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 57 · prototype

```
VT_API VtValue VtValueComposeOver(VtValueRef stronger,VtValueRef weaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-764990"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 70 · function

```
bool operator ==(VtBackgroundType,VtBackgroundType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–72

```
71 Возвращает true
```

<a id="sym-764991"></a>

## Vt_RegisterComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 76 · prototype

```
VT_API void Vt_RegisterComposeOver(std::type_info const & strongType,std::type_info const & weakType,void (* voidFn)(),VtValue (* over)(VtValueRef,VtValueRef,void (*)()))
```

Реализация для этой записи пока не установлена.

<a id="sym-764992"></a>

## VtRegisterComposeOver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 86 · function

```
void VtRegisterComposeOver(Ret (* fn)(Strong const &,Weak const &))
```

AST · строки 86–111

```
88 Операция — static_assert(!VtIsKnownValueType<Strong>() || VtIsArrayEdit<Strong>::value, "Unexpected compose-over registration for one of the " "known value types");
92 Операция — static_assert(VtValueTypeCanCompose<Strong>::value, "Use VT_VALUE_TYPE_CAN_COMPOSE or specialize " "VtValueTypeCanCompose<> before registering compose-over " "functionality");
97 Операция — using TypedFn = Ret (*)(Strong const &, Weak const &);
98 Операция — using VoidFn = void (*)();
100 Объявляет — VoidFn voidFn = reinterpret_cast<VoidFn>(fn);
101 Вызывает Vt_RegisterComposeOver( typeid(Strong), typeid(Weak), voidFn, [](VtValueRef strong, VtValueRef weak, void (*vFn)()) { TypedFn tFn = reinterpret_cast<TypedFn>(vFn); TF_DEV_AXIOM(strong.IsHolding<Strong>()); TF_DEV_AXIOM(weak.IsHolding<Weak>()); return VtValue { tFn(strong.UncheckedGet<Strong>(), weak.UncheckedGet<Weak>()) }; })
```

<a id="sym-764993"></a>

## VtRegisterComposeOver::__anon41e87a060102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueComposeOver.h, строка 103 · function

```
VtRegisterComposeOver::__anon41e87a060102(VtValueRef strong, VtValueRef weak, void (*vFn)())
```

Лямбда AST · строки 103–110

```
103 Захват лямбды — []
104 Объявляет — TypedFn tFn = reinterpret_cast<TypedFn>(vFn);
105 Вызывает TF_DEV_AXIOM(strong.IsHolding<Strong>())
106 Вызывает TF_DEV_AXIOM(weak.IsHolding<Weak>())
107 Возвращает VtValue { tFn(strong.UncheckedGet<Strong>(), weak.UncheckedGet<Weak>()) }
```

<a id="sym-764994"></a>

## Vt_ValueFromPythonRegistry::HasConversions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 32 · function

```
bool Vt_ValueFromPythonRegistry::HasConversions()
```

AST · строки 32–35

```
33 Возвращает !_GetInstance()._lvalueExtractors.empty() && !_GetInstance()._rvalueExtractors.empty()
```

<a id="sym-764995"></a>

## Vt_ValueFromPythonRegistry::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 37 · prototype

```
VT_API VtValue Vt_ValueFromPythonRegistry::Invoke(PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-764996"></a>

## Vt_ValueFromPythonRegistry::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 40 · function

```
void Vt_ValueFromPythonRegistry::Register(bool registerRvalue)
```

AST · строки 40–48

```
41 Если (!TfPyIsInitialized())
42   Вызывает TF_FATAL_ERROR("Tried to register a VtValue from python conversion " "but python is not initialized!")
45 Вызывает _GetInstance()._RegisterLValue(_Extractor::MakeLValue<T>())
46 Если (registerRvalue)
47   Вызывает _GetInstance()._RegisterRValue(_Extractor::MakeRValue<T>())
```

<a id="sym-764997"></a>

## Vt_ValueFromPythonRegistry::Vt_ValueFromPythonRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 50 · prototype

```
Vt_ValueFromPythonRegistry::Vt_ValueFromPythonRegistry(Vt_ValueFromPythonRegistry const &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-764998"></a>

## Vt_ValueFromPythonRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 51 · prototype

```
Vt_ValueFromPythonRegistry & Vt_ValueFromPythonRegistry::operator =(Vt_ValueFromPythonRegistry const &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-764999"></a>

## Vt_ValueFromPythonRegistry::Vt_ValueFromPythonRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 54 · prototype

```
Vt_ValueFromPythonRegistry::Vt_ValueFromPythonRegistry(Vt_ValueFromPythonRegistry &&)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-765000"></a>

## Vt_ValueFromPythonRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/vt/valueFromPython.h, строка 55 · prototype

```
Vt_ValueFromPythonRegistry & Vt_ValueFromPythonRegistry::operator =(Vt_ValueFromPythonRegistry &&)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

